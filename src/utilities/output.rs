use anyhow::{Context, Result};
use serde::Serialize;
use std::{
    fs::OpenOptions,
    io::Write,
    sync::{Arc, Mutex},
};

#[derive(Debug, Serialize, Clone)]
pub struct Finding {
    pub url: String,
    pub status: u16,
    pub size: usize,
    pub words: usize,
    pub lines: usize,
    pub time_ms: u128,
    pub input: String,
    pub headers: Vec<String>,
}

pub fn write_finding(finding: &Finding, path: &Option<String>, json: bool) -> Result<()> {
    let line = if json {
        serde_json::to_string(finding)?
    } else {
        format!(
            "{},{},{},{},{},{},{}",
            csv(&finding.url),
            finding.status,
            finding.size,
            finding.words,
            finding.lines,
            finding.time_ms,
            csv(&finding.input),
        )
    };

    println!("{line}");

    if let Some(path) = path {
        append_line(path, &line)?;
    }

    Ok(())
}

pub fn append_finding(finding: &Finding, path: &str) -> Result<()> {
    let line = format!(
        "{},{},{},{},{},{},{}",
        csv(&finding.url),
        finding.status,
        finding.size,
        finding.words,
        finding.lines,
        finding.time_ms,
        csv(&finding.input),
    );

    append_line(path, &line)
}

fn append_line(path: &str, line: &str) -> Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .with_context(|| format!("opening output {path}"))?;

    writeln!(file, "{line}")?;
    Ok(())
}

fn csv(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}

pub type SharedOutput = Arc<Mutex<()>>;
