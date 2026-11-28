use anyhow::{bail, Result};
use super::wordfile_load;

#[derive(Debug, Clone)]
pub struct WordSource { pub keyword: String, pub values: Vec<String> }

pub fn load_sources(specs: &[String], ignore_comments: bool, extensions: Option<&str>) -> Result<Vec<WordSource>> {
    if specs.is_empty() { bail!("at least one -w WORDLIST[:KEYWORD] is required"); }
    let mut all = Vec::new();
    for spec in specs {
        let (path, keyword) = match spec.rsplit_once(':') {
            Some((p, k)) if !p.is_empty() && !k.is_empty() && !p.contains("://") => (p, k),
            _ => (spec.as_str(), "FUZZ"),
        };
        let mut values = wordfile_load::load(path, ignore_comments)?;
        if let Some(exts) = extensions {
            let suffixes: Vec<_> = exts.split(',').filter(|x| !x.is_empty()).collect();
            values = values.into_iter().flat_map(|v| {
                let mut x = vec![v.clone()];
                x.extend(suffixes.iter().map(|e| format!("{v}.{e}")));
                x
            }).collect();
        }
        all.push(WordSource { keyword: keyword.to_string(), values });
    }
    Ok(all)
}
