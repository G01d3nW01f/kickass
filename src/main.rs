mod utilities;

use anyhow::Result;
use clap::{CommandFactory, Parser};
use std::ffi::OsString;
use utilities::{definition::Args, fuzz::run};

fn print_banner() {
    println!(
        r#"
██╗  ██╗██╗ ██████╗██╗  ██╗ █████╗ ███████╗███████╗
██║ ██╔╝██║██╔════╝██║ ██╔╝██╔══██╗██╔════╝██╔════╝
█████╔╝ ██║██║     █████╔╝ ███████║███████╗███████╗
██╔═██╗ ██║██║     ██╔═██╗ ██╔══██║╚════██║╚════██║
██║  ██╗██║╚██████╗██║  ██╗██║  ██║███████║███████║
╚═╝  ╚═╝╚═╝ ╚═════╝╚═╝  ╚═╝╚═╝  ╚═╝╚══════╝╚══════╝
        "#
    );
}

fn normalize_args() -> Vec<OsString> {
    const MULTI_CHAR_ALIASES: &[&str] = &[
        "-mc", "-fc", "-ms", "-fs", "-mw", "-fw", "-ml", "-fl", "-mr", "-fr", "-mt", "-ft", "-enc",
        "-ac",
    ];

    std::env::args_os()
        .map(|arg| {
            let value = arg.to_string_lossy();

            if value == "-ac" {
                OsString::from("--auto-calibration")
            } else if value == "-enc" {
                OsString::from("--encoders")
            } else if MULTI_CHAR_ALIASES.contains(&value.as_ref()) {
                OsString::from(format!("--{}", &value[1..]))
            } else {
                arg
            }
        })
        .collect()
}

fn print_config(args: &Args) {
    if args.silent || args.json {
        return;
    }

    println!("________________________________________________\n");

    // Target
    println!(" [+] Method           : {}", args.method);

    if let Some(url) = &args.url {
        println!(" [+] URL              : {url}");
    }

    // Wordlists
    for wordlist in &args.wordlists {
        let (path, keyword) = match wordlist.rsplit_once(':') {
            Some((path, keyword))
                if !path.is_empty() && !keyword.is_empty() && !path.contains("://") =>
            {
                (path, keyword)
            }
            _ => (wordlist.as_str(), "FUZZ"),
        };

        println!(" [+] Wordlist         : {keyword}: {path}");
    }

    // Extensions
    if let Some(extensions) = &args.extensions {
        println!(" [+] Extensions       : {extensions}");
    }

    // Headers
    for header in &args.headers {
        println!(" [+] Header           : {header}");
    }

    if let Some(cookie) = &args.cookie {
        println!(" [+] Cookie           : {cookie}");
    }

    if let Some(data) = &args.data {
        println!(" [+] Data             : {data}");
    }

    // HTTP settings
    println!(" [+] Follow redirects : {}", args.redirects);
    println!(" [+] Calibration      : {}", args.auto_calibration);

    if let Some(proxy) = &args.proxy {
        println!(" [+] Proxy            : {proxy}");
    }

    println!(" [+] HTTP/2           : {}", args.http2);
    println!(" [+] Ignore body      : {}", args.ignore_body);
    println!(" [+] Insecure TLS     : {}", args.insecure);

    if let Some(timeout) = args.timeout {
        println!(" [+] Timeout          : {timeout}");
    } else {
        println!(" [+] Timeout          : default");
    }

    // Performance
    println!(" [+] Threads          : {}", args.threads);

    if let Some(rate) = args.rate {
        println!(" [+] Rate             : {rate}");
    }

    if let Some(delay) = args.delay {
        println!(" [+] Delay            : {delay}");
    }

    if args.maxtime > 0 {
        println!(" [+] Max time         : {}", args.maxtime);
    }

    if args.max_results > 0 {
        println!(" [+] Max results      : {}", args.max_results);
    }

    // Matchers
    let has_matcher = args.match_code.is_some()
        || args.match_size.is_some()
        || args.match_words.is_some()
        || args.match_lines.is_some()
        || args.match_regex.is_some()
        || args.match_time.is_some();

    if has_matcher {
        println!(" [+] Matcher          : custom");

        if let Some(value) = &args.match_code {
            println!(" [+] Match status     : {value}");
        }
        if let Some(value) = &args.match_size {
            println!(" [+] Match size       : {value}");
        }
        if let Some(value) = &args.match_words {
            println!(" [+] Match words      : {value}");
        }
        if let Some(value) = &args.match_lines {
            println!(" [+] Match lines      : {value}");
        }
        if let Some(value) = &args.match_regex {
            println!(" [+] Match regex      : {value}");
        }
        if let Some(value) = &args.match_time {
            println!(" [+] Match time       : {value}");
        }
    } else {
        println!(" [+] Matcher          : default");
    }

    // Filters
    let has_filter = args.filter_code.is_some()
        || args.filter_size.is_some()
        || args.filter_words.is_some()
        || args.filter_lines.is_some()
        || args.filter_regex.is_some()
        || args.filter_time.is_some();

    if has_filter {
        println!(" [+] Filter           : custom");

        if let Some(value) = &args.filter_code {
            println!(" [+] Filter status    : {value}");
        }
        if let Some(value) = &args.filter_size {
            println!(" [+] Filter size      : {value}");
        }
        if let Some(value) = &args.filter_words {
            println!(" [+] Filter words     : {value}");
        }
        if let Some(value) = &args.filter_lines {
            println!(" [+] Filter lines     : {value}");
        }
        if let Some(value) = &args.filter_regex {
            println!(" [+] Filter regex     : {value}");
        }
        if let Some(value) = &args.filter_time {
            println!(" [+] Filter time      : {value}");
        }
    } else {
        println!(" [+] Filter           : none");
    }

    // Recursion
    println!(" [+] Recursion        : {}", args.recursion);

    if args.recursion {
        println!(" [+] Recursion depth  : {}", args.recursion_depth);
        println!(" [+] Recursion strategy: {}", args.recursion_strategy);
    }

    // Output
    println!(" [+] Output format    : {}", args.output_format);

    if let Some(output) = &args.output {
        println!(" [+] Output file      : {output}");
    }

    if args.verbose {
        println!(" [+] Verbose          : true");
    }

    println!("________________________________________________\n");
}

#[tokio::main]
async fn main() -> Result<()> {
    print_banner();

    let raw_args: Vec<OsString> = std::env::args_os().collect();

    if raw_args.len() <= 1 {
        let mut command = Args::command();
        command.print_help()?;
        println!();
        return Ok(());
    }

    let args = Args::parse_from(normalize_args());

    if args.version {
        println!("kickass {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    if args.url.is_none() {
        let mut command = Args::command();
        command.print_help()?;
        println!();
        return Ok(());
    }

    print_config(&args);

    run(args).await
}
