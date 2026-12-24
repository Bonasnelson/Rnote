//! The first lines of a note as plain text, for its card.

/// How much of a file is read.
pub(crate) const HEAD: usize = 2048;
const LIMIT: usize = 160;

/// `head` is the start of a file. A character cut off at its end is dropped;
/// a file that is not UTF-8 text gives nothing.
pub(crate) fn excerpt(head: &[u8]) -> String {
    let text = match std::str::from_utf8(head) {
        Ok(text) => text,
        Err(error) if error.error_len().is_none() => {
            std::str::from_utf8(&head[..error.valid_up_to()]).unwrap_or_default()
        }
        Err(_) => return String::new(),
    };
    let mut lines: Vec<&str> = text.trim_start_matches('\u{feff}').lines().collect();
    if lines.first().is_some_and(|line| line.trim_end() == "---") {
        match lines
            .iter()
            .skip(1)
            .position(|line| matches!(line.trim_end(), "---" | "..."))
        {
            Some(end) => drop(lines.drain(..end + 2)),
            // Front matter longer than what was read.
            None if head.len() >= HEAD => lines.clear(),
            None => {}
        }
    }

    let mut out = String::new();
    let mut length = 0;
    for line in lines {
        let mut line = line.to_owned();
        for mark in ["**", "__", "~~", "`", "[[", "]]"] {
            line = line.replace(mark, "");
        }
        for word in unmarked(&line).split_whitespace() {
            let space = usize::from(!out.is_empty());
            let room = LIMIT.saturating_sub(length + space);
            if room == 0 {
                return out;
            }
            if space == 1 {
                out.push(' ');
            }
            let part: String = word.chars().take(room).collect();
            length += space + part.chars().count();
            out.push_str(&part);
        }
    }
    out
}

/// A line without the marks it starts with: heading, quote, list, task, rule.
fn unmarked(line: &str) -> &str {
    let mut rest = line.trim();
    if rest.starts_with("---") && rest.trim_start_matches('-').is_empty() {
        return "";
    }
    loop {
        let after = rest.split_once(' ').filter(|(mark, _)| {
            let digits = mark.trim_end_matches(['.', ')']);
            matches!(*mark, ">" | "-" | "*" | "+" | "[x]" | "[X]")
                || (!mark.is_empty() && mark.chars().all(|c| c == '#'))
                || (digits.len() + 1 == mark.len()
                    && !digits.is_empty()
                    && digits.chars().all(|c| c.is_ascii_digit()))
        });
        rest = match after {
            Some((_, after)) => after.trim_start(),
            None => match rest.strip_prefix("[ ]") {
                Some(after) => after.trim_start(),
                None => return rest,
            },
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(text: &str) -> String {
        excerpt(text.as_bytes())
    }

    #[test]
    fn drops_front_matter_and_line_marks() {
        let note = "\u{feff}---\ntags: a\n---\n# Title\r\n\r\n> quoted **bold**\n- [ ] do [[Other]]\n12. item\n---\n";
        assert_eq!(of(note), "Title quoted bold do Other item");
        assert_eq!(of("---\nnot closed"), "not closed");
        assert_eq!(of("#tag and 2.5 stay"), "#tag and 2.5 stay");
        assert_eq!(of(""), "");
    }

    #[test]
    fn stops_at_160_characters_and_gives_nothing_for_other_bytes() {
        assert_eq!(of(&"é".repeat(500)).chars().count(), 160);
        assert_eq!(of(&"ab ".repeat(100)).chars().count(), 160);
        assert_eq!(excerpt(b"a \xff\xfe b"), "");
        // Cut in the middle of the last character.
        assert_eq!(excerpt(&"hé".as_bytes()[..2]), "h");
        assert_eq!(of(&format!("---\n{}", "k: v\n".repeat(500))[..HEAD]), "");
    }
}
