/// Splits `text` into lines of at most `columns` characters, breaking between
/// words and cutting words that are longer than a line.
///
/// A two-character `\n` breaks the line, as it does in a message. Blank lines
/// are kept, except at the end.
pub(crate) fn wrapped_lines(text: &str, columns: usize) -> Vec<String> {
    let columns = columns.max(1);
    let mut lines = Vec::new();
    for paragraph in text.replace("\\n", "\n").split('\n') {
        let mut line = String::new();
        let mut words = paragraph.split_whitespace().peekable();
        if words.peek().is_none() {
            lines.push(String::new());
            continue;
        }
        for word in words {
            let mut word: Vec<char> = word.chars().collect();
            while word.len() > columns {
                if !line.is_empty() {
                    lines.push(std::mem::take(&mut line));
                }
                lines.push(word.drain(..columns).collect());
            }
            if word.is_empty() {
                continue;
            }
            let length = line.chars().count();
            if length > 0 && length + 1 + word.len() > columns {
                lines.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.extend(word);
        }
        if !line.is_empty() {
            lines.push(line);
        }
    }
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::wrapped_lines;

    #[test]
    fn breaks_between_words() {
        assert_eq!(
            wrapped_lines("the quick brown fox jumps", 10),
            ["the quick", "brown fox", "jumps"]
        );
    }

    #[test]
    fn a_word_that_fills_the_line_exactly_fits() {
        assert_eq!(wrapped_lines("abcde fghij", 5), ["abcde", "fghij"]);
    }

    #[test]
    fn cuts_long_words() {
        assert_eq!(
            wrapped_lines("go abcdefghijk end", 4),
            ["go", "abcd", "efgh", "ijk", "end"]
        );
    }

    #[test]
    fn keeps_paragraphs_and_blank_lines() {
        assert_eq!(
            wrapped_lines("one\n\ntwo\\nthree\n\n", 20),
            ["one", "", "two", "three"]
        );
    }

    #[test]
    fn collapses_spaces_and_counts_characters_not_bytes() {
        assert_eq!(
            wrapped_lines("caf\u{e9}   na\u{ef}ve\tok", 10),
            ["caf\u{e9} na\u{ef}ve", "ok"]
        );
    }

    #[test]
    fn empty_text_has_no_lines() {
        assert_eq!(wrapped_lines("", 10), Vec::<String>::new());
        assert_eq!(wrapped_lines("  \n ", 10), Vec::<String>::new());
    }

    #[test]
    fn zero_columns_means_one() {
        assert_eq!(wrapped_lines("ab", 0), ["a", "b"]);
    }
}
