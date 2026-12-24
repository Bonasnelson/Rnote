//! The properties of a note: the flat `key: value` lines of its front matter.

use std::collections::HashMap;

use crate::links;

/// Each key as first written, with its value. `None`: written in a form that is
/// not understood, so nothing is taken from it. A key with no value is left out.
pub(crate) fn read(text: &str) -> Vec<(String, Option<String>)> {
    let front: Vec<&str> = text[..links::body_start(text)].lines().collect();
    if front.is_empty() {
        return Vec::new();
    }
    let lines = &front[1..front.len() - 1];
    let mut found: Vec<(String, Option<String>)> = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    for (at, line) in lines.iter().enumerate() {
        let Some((key, written)) = entry(line) else {
            continue;
        };
        // A value goes on when an indented or `-` line follows it.
        let goes_on = lines[at + 1..]
            .iter()
            .find(|line| {
                let line = line.trim();
                !line.is_empty() && !line.starts_with('#')
            })
            .is_some_and(|line| line.starts_with([' ', '\t', '-']));
        let value = match scalar(written) {
            _ if goes_on => None,
            Some(value) if value.is_empty() => continue,
            value => value,
        };
        match seen.get(&key.to_lowercase()) {
            // Which of the two is meant is not known.
            Some(&first) => found[first].1 = None,
            None => {
                seen.insert(key.to_lowercase(), found.len());
                found.push((key.to_owned(), value));
            }
        }
    }
    found
}

/// The key and what follows it, if `line` starts a top-level entry.
fn entry(line: &str) -> Option<(&str, &str)> {
    if line.starts_with([' ', '\t', '-', '#']) {
        return None;
    }
    let (colon, _) = line
        .match_indices(':')
        .find(|&(at, _)| matches!(line[at + 1..].chars().next(), None | Some(' ' | '\t')))?;
    let key = line[..colon].trim();
    (!key.is_empty()).then(|| (key, line[colon + 1..].trim()))
}

/// One value on one line, unquoted. Empty stands for no value.
fn scalar(written: &str) -> Option<String> {
    if matches!(written, "" | "~" | "null" | "Null" | "NULL") {
        return Some(String::new());
    }
    if let Some(rest) = written.strip_prefix('"') {
        let inner = rest.strip_suffix('"')?;
        return (!inner.contains(['"', '\\'])).then(|| inner.to_owned());
    }
    if let Some(rest) = written.strip_prefix('\'') {
        let inner = rest.strip_suffix('\'')?;
        return (!inner.replace("''", "").contains('\'')).then(|| inner.replace("''", "'"));
    }
    let marked = written.starts_with([
        '[', ']', '{', '}', ',', '|', '>', '&', '*', '!', '%', '@', '`', '#',
    ]);
    let unclear = written.starts_with("- ")
        || written.starts_with("? ")
        || written.ends_with(':')
        || [" #", "\t#", ": "]
            .iter()
            .any(|part| written.contains(part));
    (!marked && !unclear).then(|| written.to_owned())
}

#[cfg(test)]
mod tests {
    use super::read;

    fn front(lines: &str) -> Vec<(String, Option<String>)> {
        read(&format!("---\n{lines}\n---\nBody\n"))
    }

    fn one(key: &str, value: &str) -> Vec<(String, Option<String>)> {
        vec![(key.to_owned(), Some(value.to_owned()))]
    }

    #[test]
    fn reads_plain_and_quoted_values_on_one_line() {
        assert_eq!(front("type: book"), one("type", "book"));
        assert_eq!(
            front("start date:   2026-01-02  "),
            one("start date", "2026-01-02")
        );
        assert_eq!(front("# mine\n\nrating: -5"), one("rating", "-5"));
        assert_eq!(
            front("url: https://a.example/x#y"),
            one("url", "https://a.example/x#y")
        );
        assert_eq!(front("a: \"x: # y\""), one("a", "x: # y"));
        assert_eq!(front("a: 'it''s'"), one("a", "it's"));
        assert_eq!(front("Été: été"), one("Été", "été"));
    }

    #[test]
    fn an_empty_value_is_no_value() {
        for lines in [
            "a:", "a: ", "a: ~", "a: null", "a: Null", "a: \"\"", "a: ''",
        ] {
            assert_eq!(front(lines), [], "{lines}");
        }
    }

    #[test]
    fn takes_no_value_from_a_form_it_does_not_understand() {
        for lines in [
            "a: [x]",
            "a: {x: 1}",
            "a: |\n  x",
            "a: >\n  x",
            "a: &n x",
            "a: *n",
            "a: !t x",
            "a: x # why",
            "a: x: y",
            "a: x:",
            "a: - x",
            "a: #x",
            "a: x\n  y",
            "a:\n  - x",
            "a:\n- x",
            "a:\n  b: 1",
            "a:\n# why\n  - x",
            "a: \"x",
            "a: \"x\\\"y\"",
            "a: \"x\" # why",
            "a: 'x'y'",
            "a: x\na: y",
            "a: x\nA: x",
        ] {
            let found = front(lines);
            assert_eq!(found, [("a".to_owned(), None)], "{lines}");
        }
    }

    #[test]
    fn only_top_level_lines_of_front_matter_count() {
        let found = front("a:\n  b: 1\nc: 2\nnot a key\nd:e");
        assert_eq!(found, [("a".into(), None), ("c".into(), Some("2".into()))]);
        for text in [
            "",
            "type: book\n",
            "---\ntype: book\n",
            "Text\n---\ntype: book\n---\n",
        ] {
            assert_eq!(read(text), [], "{text:?}");
        }
    }
}
