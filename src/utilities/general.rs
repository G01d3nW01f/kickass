pub fn replace_keywords(template: &str, pairs: &[(String,String)]) -> String {
    let mut out = template.to_string();
    for (key, value) in pairs { out = out.replace(key, value); }
    out
}
pub fn word_count(s: &str) -> usize { s.split_whitespace().count() }
pub fn line_count(s: &str) -> usize { if s.is_empty() { 0 } else { s.lines().count() } }
