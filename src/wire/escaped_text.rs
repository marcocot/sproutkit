pub(crate) fn escape(text: &str) -> String {
    // spruce turns a two-character `\n` into a line break first, and its awk
    // join drops one trailing newline.
    let with_breaks = text.replace("\\n", "\n");
    let body = with_breaks.strip_suffix('\n').unwrap_or(&with_breaks);
    let mut out = String::with_capacity(body.len());
    for ch in body.chars() {
        match ch {
            '\n' => out.push_str("\\n"),
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::escape;

    #[test]
    fn matches_spruce_json_escape() {
        assert_eq!(escape("ciao"), "ciao");
        assert_eq!(escape("a\\nb"), "a\\nb");
        assert_eq!(escape("a\nb"), "a\\nb");
        assert_eq!(escape("a\n"), "a");
        assert_eq!(escape("\na"), "\\na");
        assert_eq!(escape("say \"hi\""), "say \\\"hi\\\"");
        assert_eq!(escape("C:\\new"), "C:\\new");
        assert_eq!(escape("C:\\x"), "C:\\\\x");
        assert_eq!(escape("tab\there"), "tab\\there");
        assert_eq!(escape("perché"), "perché");
        assert_eq!(escape(""), "");
        assert_eq!(escape("a\r\nb"), "a\\r\\nb");
        assert_eq!(escape("a\n\n"), "a\\n");
        assert_eq!(escape("a\\\\nb"), "a\\\\\\nb");
        assert_eq!(escape("x\\\\n"), "x\\\\");
    }
}
