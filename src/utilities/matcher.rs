use regex::Regex;
use std::collections::HashSet;

use super::definition::Args;

#[derive(Debug)]
pub struct Metrics<'a> {
    pub status: u16,
    pub size: usize,
    pub words: usize,
    pub lines: usize,
    pub millis: u128,
    pub body: &'a str,
}

#[derive(Debug, Default, Clone)]
pub struct Calibration {
    pub sizes: HashSet<usize>,
    pub words: HashSet<usize>,
    pub lines: HashSet<usize>,
}

fn numbers(spec: &Option<String>, value: usize) -> Option<bool> {
    let s = spec.as_ref()?;

    if s.trim().eq_ignore_ascii_case("all") {
        return Some(true);
    }

    Some(s.split(',').any(|part| {
        if let Some((a, b)) = part.split_once('-') {
            let lo = a.parse::<usize>().unwrap_or(0);
            let hi = b.parse::<usize>().unwrap_or(usize::MAX);
            (lo..=hi).contains(&value)
        } else {
            part.parse::<usize>().map(|n| n == value).unwrap_or(false)
        }
    }))
}

fn codes(spec: &Option<String>, value: u16) -> Option<bool> {
    let s = spec.as_ref()?;

    Some(s.split(',').any(|part| {
        if let Some((a, b)) = part.split_once('-') {
            let lo = a.parse::<u16>().unwrap_or(0);
            let hi = b.parse::<u16>().unwrap_or(u16::MAX);
            (lo..=hi).contains(&value)
        } else {
            part.parse::<u16>().map(|n| n == value).unwrap_or(false)
        }
    }))
}

fn regex_match(spec: &Option<String>, body: &str) -> Option<bool> {
    let s = spec.as_ref()?;
    Some(Regex::new(s).map(|r| r.is_match(body)).unwrap_or(false))
}

fn time_match(spec: &Option<String>, value: u128) -> Option<bool> {
    let s = spec.as_ref()?;

    let (op, n) = if let Some(x) = s.strip_prefix('>') {
        (">", x)
    } else if let Some(x) = s.strip_prefix('<') {
        ("<", x)
    } else {
        ("=", s.as_str())
    };

    let n = n.parse::<u128>().unwrap_or(u128::MAX);

    Some(match op {
        ">" => value > n,
        "<" => value < n,
        _ => value == n,
    })
}

fn combine(values: Vec<bool>, mode: &str) -> bool {
    if values.is_empty() {
        true
    } else if mode.eq_ignore_ascii_case("and") {
        values.into_iter().all(|x| x)
    } else {
        values.into_iter().any(|x| x)
    }
}

pub fn accepted(a: &Args, m: &Metrics<'_>) -> bool {
    accepted_with_calibration(a, m, None)
}

pub fn accepted_with_calibration(
    a: &Args,
    m: &Metrics<'_>,
    calibration: Option<&Calibration>,
) -> bool {
    let mut matchers = Vec::new();

    if a.match_code.is_some() {
        matchers.push(codes(&a.match_code, m.status).unwrap_or(false));
    }
    if a.match_size.is_some() {
        matchers.push(numbers(&a.match_size, m.size).unwrap_or(false));
    }
    if a.match_words.is_some() {
        matchers.push(numbers(&a.match_words, m.words).unwrap_or(false));
    }
    if a.match_lines.is_some() {
        matchers.push(numbers(&a.match_lines, m.lines).unwrap_or(false));
    }
    if a.match_regex.is_some() {
        matchers.push(regex_match(&a.match_regex, m.body).unwrap_or(false));
    }
    if a.match_time.is_some() {
        matchers.push(time_match(&a.match_time, m.millis).unwrap_or(false));
    }

    let matched = if matchers.is_empty() {
        (200..300).contains(&m.status)
            || matches!(m.status, 301 | 302 | 307 | 401 | 403 | 405 | 500)
    } else {
        combine(matchers, &a.mmode)
    };

    let mut filters = Vec::new();

    if a.filter_code.is_some() {
        filters.push(codes(&a.filter_code, m.status).unwrap_or(false));
    }
    if a.filter_size.is_some() {
        filters.push(numbers(&a.filter_size, m.size).unwrap_or(false));
    }
    if a.filter_words.is_some() {
        filters.push(numbers(&a.filter_words, m.words).unwrap_or(false));
    }
    if a.filter_lines.is_some() {
        filters.push(numbers(&a.filter_lines, m.lines).unwrap_or(false));
    }
    if a.filter_regex.is_some() {
        filters.push(regex_match(&a.filter_regex, m.body).unwrap_or(false));
    }
    if a.filter_time.is_some() {
        filters.push(time_match(&a.filter_time, m.millis).unwrap_or(false));
    }

    let user_filtered = if filters.is_empty() {
        false
    } else {
        combine(filters, &a.fmode)
    };

    // 自動校正による除外
    let auto_filtered = calibration.is_some_and(|cal| {
        cal.sizes.contains(&m.size) || cal.words.contains(&m.words) || cal.lines.contains(&m.lines)
    });

    matched && !user_filtered && !auto_filtered
}
