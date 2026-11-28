use anyhow::{bail, Context, Result};
use futures::{stream, StreamExt};
use reqwest::{header::LOCATION, Client, Url};
use std::{
    collections::{HashSet, VecDeque},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};
use tokio::time::sleep;

use super::{
    client,
    definition::Args,
    general,
    input::{self, WordSource},
    matcher::{self, Calibration, Metrics},
    methods,
};

const MAX_COMBINATIONS: usize = 2_000_000;

static CALIBRATION_COUNTER: AtomicUsize = AtomicUsize::new(0);

async fn auto_calibrate(
    client: &Client,
    args: &Args,
    template: &str,
    sources: &[WordSource],
) -> Option<Calibration> {
    if !args.auto_calibration {
        return None;
    }

    if args.ignore_body {
        if !args.silent {
            eprintln!("[WARN] Auto calibration skipped: --ignore-body is enabled");
        }
        return None;
    }

    if !args.silent {
        eprintln!("[INFO] Running auto calibration...");
    }

    // 3回のランダムな入力で校正する
    let mut samples: Vec<(usize, usize, usize)> = Vec::new();

    for _ in 0..3 {
        let counter = CALIBRATION_COUNTER.fetch_add(1, Ordering::Relaxed);
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();

        let token = format!("kickass-cal-{timestamp:x}-{counter:x}");

        let pairs: Vec<(String, String)> = sources
            .iter()
            .map(|source| (source.keyword.clone(), token.clone()))
            .collect();

        let url = general::replace_keywords(template, &pairs);

        let (request, _) = match methods::request(client, args, &url, &pairs) {
            Ok(result) => result,
            Err(error) => {
                if !args.silent {
                    eprintln!("[WARN] Calibration request build failed: {error}");
                }
                continue;
            }
        };

        let response = match request.send().await {
            Ok(response) => response,
            Err(error) => {
                if !args.silent {
                    eprintln!("[WARN] Calibration request failed: {error}");
                }
                continue;
            }
        };

        let body = match response.text().await {
            Ok(body) => body,
            Err(error) => {
                if !args.silent {
                    eprintln!("[WARN] Calibration response read failed: {error}");
                }
                continue;
            }
        };

        samples.push((
            body.as_bytes().len(),
            general::word_count(&body),
            general::line_count(&body),
        ));
    }

    if samples.len() < 2 {
        if !args.silent {
            eprintln!("[WARN] Auto calibration failed: not enough successful responses");
        }
        return None;
    }

    let mut calibration = Calibration::default();

    // 全サンプルでSizeが一致する場合
    if samples.iter().all(|sample| sample.0 == samples[0].0) {
        calibration.sizes.insert(samples[0].0);

        if !args.silent {
            eprintln!(
                "[INFO] Calibration: filtering response size {}",
                samples[0].0
            );
        }
    }
    // Sizeが異なる場合はWordsを確認
    else if samples.iter().all(|sample| sample.1 == samples[0].1) {
        calibration.words.insert(samples[0].1);

        if !args.silent {
            eprintln!(
                "[INFO] Calibration: filtering response words {}",
                samples[0].1
            );
        }
    }
    // Wordsも異なる場合はLinesを確認
    else if samples.iter().all(|sample| sample.2 == samples[0].2) {
        calibration.lines.insert(samples[0].2);

        if !args.silent {
            eprintln!(
                "[INFO] Calibration: filtering response lines {}",
                samples[0].2
            );
        }
    } else if !args.silent {
        eprintln!("[WARN] Auto calibration could not identify a stable response pattern");
    }

    if calibration.sizes.is_empty() && calibration.words.is_empty() && calibration.lines.is_empty()
    {
        None
    } else {
        Some(calibration)
    }
}

fn combinations(sources: &[WordSource]) -> Vec<Vec<(String, String)>> {
    if sources.is_empty() {
        return vec![];
    }

    let mut rows: Vec<Vec<(String, String)>> = vec![vec![]];

    for src in sources {
        let mut next = Vec::new();

        for row in &rows {
            for value in &src.values {
                let mut new_row = row.clone();
                new_row.push((src.keyword.clone(), value.clone()));
                next.push(new_row);

                if next.len() >= MAX_COMBINATIONS {
                    break;
                }
            }

            if next.len() >= MAX_COMBINATIONS {
                break;
            }
        }

        rows = next;

        if rows.len() >= MAX_COMBINATIONS {
            break;
        }
    }

    rows
}

// 再帰先URLを作成する。
// default: Locationヘッダーの同一オリジン・末尾スラッシュを確認。
// greedy: マッチしたURLの配下に /FUZZ を追加。
fn recursion_target(
    strategy: &str,
    requested_url: &str,
    status: u16,
    location: Option<&str>,
    accepted: bool,
) -> Option<String> {
    if strategy.eq_ignore_ascii_case("greedy") {
        if !accepted {
            return None;
        }

        let mut url = Url::parse(requested_url).ok()?;
        let path = url.path().trim_end_matches('/');
        url.set_path(&format!("{path}/FUZZ"));
        url.set_query(None);
        url.set_fragment(None);

        return Some(url.to_string());
    }

    // default strategy:
    // 3xxレスポンスで、同じオリジンの末尾スラッシュ付きURLへ
    // リダイレクトしている場合だけ再帰する。
    if !(300..400).contains(&status) {
        return None;
    }

    let location = location?;
    let original = Url::parse(requested_url).ok()?;
    let target = original.join(location).ok()?;

    // 別ホストへの再帰は行わない。
    if original.origin() != target.origin() {
        return None;
    }

    if !target.path().ends_with('/') {
        return None;
    }

    let mut target = target;
    target.set_query(None);
    target.set_fragment(None);

    Some(format!("{}FUZZ", target))
}

async fn scan_template(
    template: String,
    args: Args,
    sources: Vec<WordSource>,
    client: Client,
    _start: Instant,
    done: Arc<AtomicUsize>,
    found: Arc<AtomicUsize>,
    calibration: Option<Calibration>,
    total: &mut usize,
) -> Result<Vec<String>> {
    let jobs = combinations(&sources);

    *total += jobs.len();

    let rate_delay = args
        .rate
        .filter(|&r| r > 0)
        .map(|r| Duration::from_secs_f64(1.0 / r as f64));

    let fixed_delay = args.delay.filter(|&d| d > 0.0).map(Duration::from_secs_f64);

    let results = stream::iter(jobs.into_iter().map(|pairs| {
        let client = client.clone();
        let args = args.clone();
        let template = template.clone();
        let done = done.clone();
        let found = found.clone();
        let calibration = calibration.clone();

        async move {
            if let Some(delay) = fixed_delay {
                sleep(delay).await;
            }

            if let Some(delay) = rate_delay {
                sleep(delay).await;
            }

            let url = general::replace_keywords(&template, &pairs);

            let request = match methods::request(&client, &args, &url, &pairs) {
                Ok((request, _)) => request,
                Err(e) => {
                    eprintln!("Request error: {e}");
                    done.fetch_add(1, Ordering::Relaxed);
                    return None;
                }
            };

            let request_start = Instant::now();

            let response = match request.send().await {
                Ok(response) => response,
                Err(e) => {
                    if args.verbose {
                        eprintln!("Request failed: {url} ({e})");
                    }

                    done.fetch_add(1, Ordering::Relaxed);
                    return None;
                }
            };

            let status = response.status().as_u16();

            // 再帰スキャン用にLocationヘッダーを取得
            let location = response
                .headers()
                .get(LOCATION)
                .and_then(|value| value.to_str().ok())
                .map(str::to_string);

            let body = if args.ignore_body {
                String::new()
            } else {
                match response.text().await {
                    Ok(body) => body,
                    Err(e) => {
                        if args.verbose {
                            eprintln!("Failed to read response body: {e}");
                        }
                        String::new()
                    }
                }
            };

            let elapsed = request_start.elapsed().as_millis();

            let metrics = Metrics {
                status,
                size: body.len(),
                words: general::word_count(&body),
                lines: general::line_count(&body),
                millis: elapsed,
                body: &body,
            };

            let accepted =
                matcher::accepted_with_calibration(&args, &metrics, calibration.as_ref());

            done.fetch_add(1, Ordering::Relaxed);

            if !accepted {
                return None;
            }

            found.fetch_add(1, Ordering::Relaxed);

            let input = pairs
                .iter()
                .map(|(key, value)| format!("{key}={value}"))
                .collect::<Vec<_>>()
                .join(", ");

            let line = format!(
                "{:<3} {:>8} {:>6} {:>6} {:>8}  {}  [{}]",
                status,
                metrics.size,
                metrics.words,
                metrics.lines,
                format!("{elapsed}ms"),
                url,
                input,
            );

            if !args.silent && !args.json {
                println!("{line}");
            }

            // 再帰対象URLを判定
            if args.recursion {
                recursion_target(
                    &args.recursion_strategy,
                    &url,
                    status,
                    location.as_deref(),
                    accepted,
                )
            } else {
                None
            }
        }
    }))
    .buffer_unordered(args.threads.max(1))
    .collect::<Vec<_>>()
    .await;

    let recursion_targets = results.into_iter().flatten().collect();

    Ok(recursion_targets)
}

pub async fn run(args: Args) -> Result<()> {
    let template = args.url.as_deref().context("-u URL is required")?;

    if args.threads == 0 {
        bail!("-t must be greater than zero");
    }

    if !args.mmode.eq_ignore_ascii_case("and") && !args.mmode.eq_ignore_ascii_case("or") {
        bail!("-mmode must be and or or");
    }

    if !args.fmode.eq_ignore_ascii_case("and") && !args.fmode.eq_ignore_ascii_case("or") {
        bail!("-fmode must be and or or");
    }

    if args.recursion {
        if !template.ends_with("FUZZ") {
            bail!("recursion requires the URL to end with FUZZ");
        }

        if !args.recursion_strategy.eq_ignore_ascii_case("default")
            && !args.recursion_strategy.eq_ignore_ascii_case("greedy")
        {
            bail!("invalid recursion strategy: use default or greedy");
        }
    }

    let sources = input::load_sources(
        &args.wordlists,
        args.ignore_comments,
        args.extensions.as_deref(),
    )?;

    if args.recursion {
        if sources.len() != 1 || sources[0].keyword != "FUZZ" {
            bail!("recursion currently supports only one wordlist using the FUZZ keyword");
        }
    }

    let client = client::build(&args)?;

    let done = Arc::new(AtomicUsize::new(0));
    let found = Arc::new(AtomicUsize::new(0));

    let start = Instant::now();

    let calibration = auto_calibrate(&client, &args, template, &sources).await;

    if !args.silent && !args.json {
        println!(
            "{:<6} {:>6} {:>6} {:>6} {:>8}  {:<32} {}",
            "STATUS", "SIZE", "WORDS", "LINES", "TIME", "URL", "INPUT"
        );

        println!("{}", "-".repeat(110));
    }

    // BFS形式の再帰ジョブキュー
    let mut queue: VecDeque<(String, usize)> = VecDeque::new();
    let mut visited: HashSet<String> = HashSet::new();

    queue.push_back((template.to_string(), 0));
    visited.insert(template.to_string());

    let mut total = 0usize;

    while let Some((current_template, depth)) = queue.pop_front() {
        if args.maxtime > 0 && start.elapsed() >= Duration::from_secs(args.maxtime) {
            break;
        }

        if args.max_results > 0 && found.load(Ordering::Relaxed) >= args.max_results {
            break;
        }

        if !args.silent {
            if args.recursion {
                eprintln!("[INFO] Scanning: {} (depth: {})", current_template, depth);
            }
        }

        let candidates = scan_template(
            current_template,
            args.clone(),
            sources.clone(),
            client.clone(),
            start,
            done.clone(),
            found.clone(),
            calibration.clone(),
            &mut total,
        )
        .await?;

        if !args.recursion {
            continue;
        }

        for candidate in candidates {
            if visited.contains(&candidate) {
                continue;
            }

            let next_depth = depth + 1;

            if args.recursion_depth > 0 && next_depth > args.recursion_depth {
                if !args.silent {
                    eprintln!("[WARN] Recursion depth exceeded. Ignoring: {candidate}");
                }

                continue;
            }

            visited.insert(candidate.clone());

            if !args.silent {
                eprintln!("[INFO] Adding a new job to the queue: {candidate}");
            }

            queue.push_back((candidate, next_depth));
        }
    }

    if !args.silent {
        eprintln!(
            "kickass: {}/{} requests completed, {} matches, {:.2}s",
            done.load(Ordering::Relaxed),
            total,
            found.load(Ordering::Relaxed),
            start.elapsed().as_secs_f64(),
        );
    }

    Ok(())
}
