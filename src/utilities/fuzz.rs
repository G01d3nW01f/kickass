use anyhow::{bail, Context, Result};
use colored::Colorize;
use futures::{stream, StreamExt};
use std::{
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

                if next.len() > 2_000_000 {
                    break;
                }
            }

            if next.len() > 2_000_000 {
                break;
            }
        }

        rows = next;
    }

    rows
}

pub async fn run(args: Args) -> Result<()> {
    let template = args.url.as_deref().context("-u URL is required")?;

    if args.recursion {
        bail!("recursion is not implemented in this initial release");
    }

    if args.threads == 0 {
        bail!("-t must be greater than zero");
    }

    if !args.mmode.eq_ignore_ascii_case("and") && !args.mmode.eq_ignore_ascii_case("or") {
        bail!("-mmode must be and or or");
    }

    if !args.fmode.eq_ignore_ascii_case("and") && !args.fmode.eq_ignore_ascii_case("or") {
        bail!("-fmode must be and or or");
    }

    let sources = input::load_sources(
        &args.wordlists,
        args.ignore_comments,
        args.extensions.as_deref(),
    )?;

    let jobs = combinations(&sources);

    if jobs.len() >= 2_000_000 {
        eprintln!("warning: generated input set reached the 2,000,000 combination safety cap");
    }

    let client = client::build(&args)?;
    let total = jobs.len();

    let done = Arc::new(AtomicUsize::new(0));
    let found = Arc::new(AtomicUsize::new(0));

    let start = Instant::now();
    let max_time = args.maxtime;

    let rate_delay = args
        .rate
        .filter(|r| *r > 0)
        .map(|r| Duration::from_secs_f64(1.0 / r as f64));

    let fixed_delay = args.delay.map(Duration::from_secs_f64);

    let semaphore = Arc::new(tokio::sync::Semaphore::new(args.threads));

    let mut tasks = stream::iter(jobs.into_iter().map(|pairs| {
        let client = client.clone();
        let args = args.clone();
        let template = template.to_string();

        let done = done.clone();
        let found = found.clone();
        let semaphore = semaphore.clone();

        async move {
            let _permit = match semaphore.acquire_owned().await {
                Ok(permit) => permit,
                Err(_) => return,
            };

            if max_time > 0 && start.elapsed() >= Duration::from_secs(max_time) {
                return;
            }

            if let Some(delay) = fixed_delay {
                sleep(delay).await;
            }

            if let Some(delay) = rate_delay {
                sleep(delay).await;
            }

            // URL内のペイロードを置換
            let url = general::replace_keywords(&template, &pairs);

            // ペイロードとキーワードの対応を保存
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
                    return;
                }
            };

            let response = match req.send().await {
                Ok(response) => response,
                Err(error) => {
                    if !args.silent {
                        eprintln!("request error: {url}: {error}");
                    }

                    done.fetch_add(1, Ordering::Relaxed);
                    return;
                }
            };

            let status = response.status().as_u16();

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

            if matcher::accepted(&args, &metrics) {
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

            done.fetch_add(1, Ordering::Relaxed);
        }
    }))
    .buffer_unordered(args.threads.max(1));

    while tasks.next().await.is_some() {
        if args.max_results > 0 && found.load(Ordering::Relaxed) >= args.max_results {
            break;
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
