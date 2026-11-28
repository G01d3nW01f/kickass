use anyhow::{Context, Result};
use std::{fs::File, io::{BufRead, BufReader}};

pub fn load(path: &str, ignore_comments: bool) -> Result<Vec<String>> {
    let file = File::open(path).with_context(|| format!("opening wordlist {path}"))?;
    let mut out = Vec::new();
    for line in BufReader::new(file).lines() {
        let line = line?;
        let value = line.trim_end_matches('\r').to_string();
        if value.is_empty() || (ignore_comments && value.trim_start().starts_with('#')) { continue; }
        out.push(value);
    }
    Ok(out)
}
