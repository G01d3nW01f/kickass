mod utilities;

use anyhow::Result;
use clap::{CommandFactory, Parser};
use std::ffi::OsString;
use std::fmt::Display;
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
    ];

    std::env::args_os()
        .enumerate()
        .map(|(index, arg)| {
            if index > 0 {
                if let Some(value) = arg.to_str() {
                    if MULTI_CHAR_ALIASES.contains(&value) {
                        return OsString::from(format!("-{value}"));
                    }
                }
            }

            arg
        })
        .collect()
}

fn print_optional<T: Display>(label: &str, value: &Option<T>) {
    if let Some(value) = value {
        println!("  {:<18} {}", label, value);
    }
}

fn print_list(label: &str, values: &[String]) {
    if !values.is_empty() {
        println!("  {}:", label);

        for value in values {
            println!("    {}", value);
        }
    }
}

fn print_config(args: &Args) {
    println!(":: Configuration");

    // Target
    println!("\n:: Target");
    print_optional("URL", &args.url);
    println!("  {:<18} {}", "Method", args.method);

    // Input
    println!("\n:: Input");
    print_list("Wordlists", &args.wordlists);
    print_optional("Extensions", &args.extensions);
    println!("  {:<18} {}", "Input Number", args.input_num);

    print_optional("Input Command", &args.input_cmd);
    print_optional("Input Shell", &args.input_shell);

    // HTTP settings
    println!("\n:: HTTP Settings");
    print_list("Headers", &args.headers);
    print_optional("Cookie", &args.cookie);
    print_optional("Data", &args.data);
    print_optional("Proxy", &args.proxy);
    print_optional("Timeout", &args.timeout);
    print_optional("Rate", &args.rate);

    println!("  {:<18} {}", "HTTP/2", args.http2);
    println!("  {:<18} {}", "Follow Redirects", args.redirects);
    println!("  {:<18} {}", "Ignore Body", args.ignore_body);
    println!("  {:<18} {}", "Raw Request", args.raw);

    // Performance
    println!("\n:: Performance");
    println!("  {:<18} {}", "Threads", args.threads);
    print_optional("Delay", &args.delay);
    println!("  {:<18} {}", "Max Time", args.maxtime);
    println!("  {:<18} {}", "Max Results", args.max_results);

    // Matchers and filters
    println!("\n:: Matchers");
    print_optional("Match Code", &args.match_code);
    print_optional("Match Size", &args.match_size);
    print_optional("Match Words", &args.match_words);
    print_optional("Match Lines", &args.match_lines);
    print_optional("Match Regex", &args.match_regex);
    print_optional("Match Time", &args.match_time);
    println!("  {:<18} {}", "Match Mode", args.mmode);

    println!("\n:: Filters");
    print_optional("Filter Code", &args.filter_code);
    print_optional("Filter Size", &args.filter_size);
    print_optional("Filter Words", &args.filter_words);
    print_optional("Filter Lines", &args.filter_lines);
    print_optional("Filter Regex", &args.filter_regex);
    print_optional("Filter Time", &args.filter_time);
    println!("  {:<18} {}", "Filter Mode", args.fmode);

    // Output
    println!("\n:: Output");
    print_optional("Output File", &args.output);
    println!("  {:<18} {}", "Output Format", args.output_format);
    println!("  {:<18} {}", "JSON", args.json);
    println!("  {:<18} {}", "Verbose", args.verbose);
    println!("  {:<18} {}", "Silent", args.silent);
    println!("  {:<18} {}", "Color", args.color);

    // Other settings
    println!("\n:: Other");
    print_optional("Encoders", &args.encoders);
    print_optional("SNI", &args.sni);
    print_optional("Client Cert", &args.client_cert);
    print_optional("Client Key", &args.client_key);
    print_optional("Config File", &args.config);

    println!("  {:<18} {}", "Recursion", args.recursion);
    println!("  {:<18} {}", "Recursion Depth", args.recursion_depth);
    println!("  {:<18} {}", "Recursion Strategy", args.recursion_strategy);
    println!("  {:<18} {}", "Ignore Comments", args.ignore_comments);

    println!("\n============================================================");
    println!(":: Starting Fuzzing");
    println!("============================================================\n");
}

#[tokio::main]
async fn main() -> Result<()> {
    // Always display banner
    print_banner();

    let raw_args: Vec<OsString> = std::env::args_os().collect();

    // No arguments: display help
    if raw_args.len() <= 1 {
        let mut command = Args::command();
        command.print_help()?;
        println!();
        return Ok(());
    }

    // Parse arguments
    let args = Args::parse_from(normalize_args());

    // Version
    if args.version {
        println!("kickass {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    // URL is required
    if args.url.is_none() {
        let mut command = Args::command();
        command.print_help()?;
        println!();
        return Ok(());
    }

    // Display configuration before fuzzing
    print_config(&args);

    // Start fuzzing
    run(args).await
}
