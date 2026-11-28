use anyhow::{bail, Context, Result};
use colored::Colorize;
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
    matcher::{self, Metrics},
    methods,
    output::{self, Finding},
};

const MAX_COMBINATIONS: usize = 2_000_000;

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
    if strategy == "greedy" {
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
    start: Instant,
    done: Arc<AtomicUsize>,
    found: Arc<AtomicUsize>,
    total: &mut usize,
) -> Result<Vec<String>> {
    let jobs = combinations(&sources);
    *total += jobs.len();

    let rate_delay = args
        .rate
        .filter(|r| *r > 0)
        .map(|r| Duration::from_secs_f64(1.0 / r as f64));

    let fixed_delay = args.delay.map(Duration::from_secs_f64);

    let mut tasks = stream::iter(jobs.into_iter().map(|pairs| {
        let client = client.clone();
        let args = args.clone();
        let template = template.clone();
        let done = done.clone();
        let found = found.clone();

        async move {
            // 全体の実行時間制限
            if args.maxtime > 0 && start.elapsed() >= Duration::from_secs(args.maxtime) {
                return None;
            }

            // 最大結果数に達していたら新しいリクエストを開始しない
            if args.max_results > 0 && found.load(Ordering::Relaxed) >= args.max_results {
                return None;
            }

            if let Some(delay) = fixed_delay {
                sleep(delay).await;
            }

            if let Some(delay) = rate_delay {
                sleep(delay).await;
            }

            let url = general::replace_keywords(&template, &pairs);

            let input = pairs
                .iter()
                .map(|(keyword, value)| format!("{keyword}={value}"))
                .collect::<Vec<_>>()
                .join(", ");

            let payload = pairs
                .iter()
                .map(|(_, value)| value.clone())
                .collect::<Vec<_>>()
                .join(",");

            let began = Instant::now();

            let (req, resolved_headers) = match methods::request(&client, &args, &url, &pairs) {
                Ok(result) => result,
                Err(error) => {
                    if !args.silent {
                        eprintln!("request build error: {error}");
                    }

                    done.fetch_add(1, Ordering::Relaxed);
                    return None;
                }
            };

            let response = match req.send().await {
                Ok(response) => response,
                Err(error) => {
                    if !args.silent {
                        eprintln!("request error: {url}: {error}");
                    }

                    done.fetch_add(1, Ordering::Relaxed);
                    return None;
                }
            };

            let status = response.status().as_u16();

            // bodyを読み取る前にLocationを保存する
            let location = response
                .headers()
                .get(LOCATION)
                .and_then(|value| value.to_str().ok())
                .map(str::to_string);

            let body = if args.ignore_body {
                String::new()
            } else {
                response.text().await.unwrap_or_default()
            };

            let elapsed = began.elapsed().as_millis();

            let metrics = Metrics {
                status,
                size: body.as_bytes().len(),
                words: general::word_count(&body),
                lines: general::line_count(&body),
                millis: elapsed,
                body: &body,
            };

            let accepted = matcher::accepted(&args, &metrics);

            let mut recurse_candidate = None;

            if accepted {
                let headers = resolved_headers
                    .iter()
                    .map(|(name, value)| format!("{name}: {value}"))
                    .collect::<Vec<_>>();

                let finding = Finding {
                    url: url.clone(),
                    status,
                    size: metrics.size,
                    words: metrics.words,
                    lines: metrics.lines,
                    time_ms: elapsed,
                    input: input.clone(),
                    headers: headers.clone(),
                };

                if args.json {
                    let _ = output::write_finding(&finding, &args.output, true);
                } else if !args.silent {
                    let line = format!(
                        "[Status: {}, Size: {}, Words: {}, Lines: {}, Duration: {}ms]",
                        status, metrics.size, metrics.words, metrics.lines, elapsed,
                    );

                    if args.color {
                        println!("{}", line.green());
                    } else {
                        println!("{line}");
                    }

                    println!("  URL     : {url}");
                    println!("  Payload : {payload}");
                    println!("  Input   : {input}");

                    if !headers.is_empty() {
                        println!("  Headers :");

                        for header in &headers {
                            println!("    {header}");
                        }
                    }

                    println!();

                    if let Some(path) = &args.output {
                        let _ = output::append_finding(&finding, path);
                    }
                }

                found.fetch_add(1, Ordering::Relaxed);
            }

            // 再帰対象を決定
            if args.recursion {
                recurse_candidate = recursion_target(
                    &args.recursion_strategy,
                    &url,
                    status,
                    location.as_deref(),
                    accepted,
                );
            }

            done.fetch_add(1, Ordering::Relaxed);

            recurse_candidate
        }
    }))
    .buffer_unordered(args.threads.max(1));

    let mut candidates = Vec::new();

    while let Some(candidate) = tasks.next().await {
        if let Some(candidate) = candidate {
            candidates.push(candidate);
        }

        if args.max_results > 0 && found.load(Ordering::Relaxed) >= args.max_results {
            break;
        }

        if args.maxtime > 0 && start.elapsed() >= Duration::from_secs(args.maxtime) {
            break;
        }
    }

    Ok(candidates)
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
