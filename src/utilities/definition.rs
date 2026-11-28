use clap::Parser;

#[derive(Debug, Clone, Parser)]
#[command(
    name = "kickass",
    version,
    about = "Lightweight asynchronous HTTP fuzzer"
)]
pub struct Args {
    #[arg(short = 'u', long)]
    pub url: Option<String>,

    #[arg(short = 'w', long = "wordlist", value_name = "FILE[:KEYWORD]", action = clap::ArgAction::Append)]
    pub wordlists: Vec<String>,

    #[arg(short = 'H', long = "header", action = clap::ArgAction::Append)]
    pub headers: Vec<String>,

    #[arg(short = 'X', long = "method", default_value = "GET")]
    pub method: String,

    #[arg(short = 'b', long = "cookie")]
    pub cookie: Option<String>,

    #[arg(short = 'd', long = "data")]
    pub data: Option<String>,

    #[arg(short = 'x', long = "proxy")]
    pub proxy: Option<String>,

    #[arg(long = "http2")]
    pub http2: bool,

    #[arg(long = "ignore-body")]
    pub ignore_body: bool,

    #[arg(short = 'r', long = "follow-redirects")]
    pub redirects: bool,

    #[arg(long = "raw")]
    pub raw: bool,

    #[arg(long)]
    pub timeout: Option<u64>,

    #[arg(long)]
    pub rate: Option<u64>,

    #[arg(short = 't', long = "threads", default_value_t = 40)]
    pub threads: usize,

    #[arg(short = 'p', long = "delay")]
    pub delay: Option<f64>,

    #[arg(long = "match-code", alias = "mc")]
    pub match_code: Option<String>,

    #[arg(long = "filter-code", alias = "fc")]
    pub filter_code: Option<String>,

    #[arg(long = "match-size", alias = "ms")]
    pub match_size: Option<String>,

    #[arg(long = "filter-size", alias = "fs")]
    pub filter_size: Option<String>,

    #[arg(long = "match-words", alias = "mw")]
    pub match_words: Option<String>,

    #[arg(long = "filter-words", alias = "fw")]
    pub filter_words: Option<String>,

    #[arg(long = "match-lines", alias = "ml")]
    pub match_lines: Option<String>,

    #[arg(long = "filter-lines", alias = "fl")]
    pub filter_lines: Option<String>,

    #[arg(long = "match-regex", alias = "mr")]
    pub match_regex: Option<String>,

    #[arg(long = "filter-regex", alias = "fr")]
    pub filter_regex: Option<String>,

    #[arg(long = "match-time", alias = "mt")]
    pub match_time: Option<String>,

    #[arg(long = "filter-time", alias = "ft")]
    pub filter_time: Option<String>,

    #[arg(long, default_value = "or")]
    pub mmode: String,

    #[arg(long, default_value = "or")]
    pub fmode: String,

    #[arg(short = 'e', long = "extensions")]
    pub extensions: Option<String>,

    #[arg(long = "encoders", alias = "enc")]
    pub encoders: Option<String>,

    #[arg(long = "ignore-comments")]
    pub ignore_comments: bool,

    #[arg(long = "input-num", default_value_t = 100)]
    pub input_num: usize,

    #[arg(long = "input-cmd")]
    pub input_cmd: Option<String>,

    #[arg(long = "input-shell")]
    pub input_shell: Option<String>,

    #[arg(long = "output-format", default_value = "json")]
    pub output_format: String,

    #[arg(short = 'o', long = "output")]
    pub output: Option<String>,

    #[arg(short = 'v', long = "verbose")]
    pub verbose: bool,

    #[arg(short = 's', long = "silent")]
    pub silent: bool,

    #[arg(short = 'c', long = "color")]
    pub color: bool,

    #[arg(long = "json")]
    pub json: bool,

    #[arg(long = "maxtime", default_value_t = 0)]
    pub maxtime: u64,

    #[arg(long = "max-results", default_value_t = 0)]
    pub max_results: usize,

    #[arg(long = "recursion")]
    pub recursion: bool,

    #[arg(long = "recursion-depth", default_value_t = 0)]
    pub recursion_depth: usize,

    #[arg(long = "recursion-strategy", default_value = "default")]
    pub recursion_strategy: String,

    #[arg(long = "sni")]
    pub sni: Option<String>,

    #[arg(long = "client-cert")]
    pub client_cert: Option<String>,

    #[arg(long = "client-key")]
    pub client_key: Option<String>,

    #[arg(long = "config")]
    pub config: Option<String>,

    #[arg(long = "version")]
    pub version: bool,

    #[arg(short = 'k', long = "insecure")]
    pub insecure: bool,

    #[arg(long = "auto-calibration")]
    pub auto_calibration: bool,
}
