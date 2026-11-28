#[cfg(test)]
mod tests {
    use crate::utilities::general;
    #[test]
    fn replaces_multiple_keywords() {
        let got = general::replace_keywords("/PARAM/VAL", &[("PARAM".into(),"api".into()),("VAL".into(),"v1".into())]);
        assert_eq!(got, "/api/v1");
    }
    #[test]
    fn counts_words_and_lines() {
        assert_eq!(general::word_count("one two\nthree"), 3);
        assert_eq!(general::line_count("one\ntwo\n"), 2);
    }
}
