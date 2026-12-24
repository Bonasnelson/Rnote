//! The first lines of a note as plain text, for its card.

/// How much of a file is read.
pub(crate) const HEAD: usize = 2048;
const LIMIT: usize = 160;

/// `head` is the start of the file of the note called `name`. A character cut off at its end is dropped;
/// a file that is not UTF-8 text gives nothing.
pub(crate) fn excerpt(head: &[u8], name: &str) -> String {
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
    // The card shows the name above, so a title that repeats it is left out.
    let title = lines.iter().position(|line| !line.trim().is_empty());
    if let Some(at) = title
        && lines[at].starts_with('#')
        && unmarked(lines[at]).to_lowercase() == name.to_lowercase()
    {
        lines.remove(at);
    }
    for line in lines {
        if line.trim_start().starts_with('|') {
            continue;
        }
        let mut line = line.to_owned();
        for mark in ["**", "__", "~~", "`", "[[", "]]"] {
            line = line.replace(mark, "");
        }
        for word in unemphasised(unmarked(&line)).split_whitespace() {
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

/// A line without the `*` and `_` around its emphasised words. One inside a
/// word, or with no partner on the line, is text.
fn unemphasised(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut marks = vec![false; chars.len()];
    // Where the `*` and the `_` that wait for a partner are.
    let mut open = [Vec::new(), Vec::new()];
    for (at, &mark) in chars.iter().enumerate() {
        let open = match mark {
            '*' => &mut open[0],
            '_' => &mut open[1],
            _ => continue,
        };
        let before = at.checked_sub(1).map(|at| chars[at]);
        let after = chars.get(at + 1).copied();
        // A run of marks is judged by what stands on its two sides.
        let left = chars[..at].iter().rev().find(|&&c| c != mark);
        let right = chars[at + 1..].iter().find(|&&c| c != mark);
        let closes = before.is_some()
            && left.is_some_and(|c| !c.is_whitespace())
            && !right.is_some_and(|c| c.is_alphanumeric());
        let opens = after.is_some()
            && right.is_some_and(|c| !c.is_whitespace())
            && !left.is_some_and(|c| c.is_alphanumeric());
        match open.last() {
            Some(&start) if closes => {
                open.pop();
                marks[start] = true;
                marks[at] = true;
            }
            _ if opens => open.push(at),
            _ => {}
        }
    }
    let kept = chars.into_iter().zip(marks).filter(|(_, mark)| !mark);
    kept.map(|(c, _)| c).collect()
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
        excerpt(text.as_bytes(), "note")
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
        assert_eq!(excerpt(b"a \xff\xfe b", "note"), "");
        // Cut in the middle of the last character.
        assert_eq!(excerpt(&"hé".as_bytes()[..2], "note"), "h");
        assert_eq!(of(&format!("---\n{}", "k: v\n".repeat(500))[..HEAD]), "");
    }

    #[test]
    fn leaves_out_the_title_that_the_card_already_shows() {
        assert_eq!(of("---\na: b\n---\n\n# NOTE\ntext"), "text");
        assert_eq!(of("## Other\n# Note"), "Other Note");
        assert_eq!(of("text\n# Note"), "text Note");
        assert_eq!(of("Note\ntext"), "Note text");
    }

    #[test]
    fn drops_emphasis_marks_and_table_rows() {
        assert_eq!(
            of("*one* and _two words_, (*three*)"),
            "one and two words, (three)"
        );
        assert_eq!(of("***all***\n* item *x*"), "all item x");
        assert_eq!(
            of("snake_case_name 2 * 3 * 4 *.md _private"),
            "snake_case_name 2 * 3 * 4 *.md _private"
        );
        assert_eq!(
            of("before\n| a | b |\n|---|---|\n  | c |\nafter"),
            "before after"
        );
    }
}
