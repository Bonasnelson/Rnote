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

/// `value` as it can be written after a key so that `read` gives it back.
pub(crate) fn written(value: &str) -> Option<String> {
    if value.contains(['\n', '\r']) {
        return None;
    }
    let plain = value == value.trim() && !value.starts_with(['"', '\'']);
    Some(if plain && scalar(value).as_deref() == Some(value) {
        value.to_owned()
    } else if !value.contains(['"', '\\']) {
        format!("\"{value}\"")
    } else {
        format!("'{}'", value.replace('\'', "''"))
    })
}

/// `text` with the property `name` set, or removed for no value. Only that line
/// changes. A value that is not understood is left as it is, and said so.
pub(crate) fn set(text: &str, name: &str, value: Option<&str>) -> Result<String, String> {
    let line = match value.filter(|value| !value.is_empty()) {
        Some(value) => {
            let value = written(value).ok_or("a value is one line")?;
            Some(format!("{name}: {value}\n"))
        }
        None => None,
    };
    let body = links::body_start(text);
    if body == 0 {
        return Ok(match line {
            Some(line) => format!("---\n{line}---\n{text}"),
            None => text.to_owned(),
        });
    }
    let wanted = name.to_lowercase();
    let lines: Vec<&str> = text[..body].split_inclusive('\n').collect();
    let found: Vec<(usize, &str)> = (1..lines.len() - 1)
        .filter_map(|at| {
            let (key, _) = entry(lines[at].trim_end_matches('\n'))?;
            (key.to_lowercase() == wanted).then_some((at, key))
        })
        .collect();
    let (replaced, line) = match found[..] {
        [] => match line {
            Some(line) => (lines.len() - 1..lines.len() - 1, line),
            None => return Ok(text.to_owned()),
        },
        [(at, key)] => {
            // What `read` does not understand may go on over further lines.
            let understood = read(&text[..body])
                .iter()
                .any(|(key, value)| key.to_lowercase() == wanted && value.is_some());
            let empty = entry(lines[at].trim_end_matches('\n'))
                .and_then(|(_, rest)| scalar(rest))
                .is_some_and(|value| value.is_empty());
            let goes_on = lines[at + 1..lines.len() - 1]
                .iter()
                .find(|line| !line.trim().is_empty() && !line.trim().starts_with('#'))
                .is_some_and(|line| line.starts_with([' ', '\t', '-']));
            if goes_on || !(understood || empty) {
                return Err(format!(
                    "{name} is written in a way that is not changed here"
                ));
            }
            // The key stays as it was spelled.
            let line = line.map(|line| format!("{key}{}", &line[name.len()..]));
            (at..at + 1, line.unwrap_or_default())
        }
        _ => return Err(format!("{name} is written twice")),
    };
    let before: usize = lines[..replaced.start].iter().map(|line| line.len()).sum();
    let after: usize = lines[..replaced.end].iter().map(|line| line.len()).sum();
    Ok(format!("{}{line}{}", &text[..before], &text[after..]))
}

/// The key and what follows it, if `line` starts a top-level entry.
pub(crate) fn entry(line: &str) -> Option<(&str, &str)> {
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
    use super::{read, set, written};

    #[test]
    fn a_written_value_is_read_back() {
        for value in [
            "done",
            "3.5",
            "null",
            "~",
            "a: b",
            "a #b",
            "[[A]], [[B]]",
            " padded ",
            "it's",
            "say \"x\"",
            "a\\b",
            "- item",
            "\"quoted\"",
            "'q'",
            "https://a.example/x?y=1",
        ] {
            let text = format!("---\nkey: {}\n---\n", written(value).unwrap());
            assert_eq!(
                read(&text),
                [("key".to_owned(), Some(value.to_owned()))],
                "{text}"
            );
        }
        assert_eq!(written("two\nlines"), None);
    }

    #[test]
    fn setting_changes_one_line_only() {
        let text = "---\ntitle: A\nStatus:   to do\nlist:\n  - x\n---\nstatus: body\n";
        assert_eq!(
            set(text, "status", Some("done")).unwrap(),
            "---\ntitle: A\nStatus: done\nlist:\n  - x\n---\nstatus: body\n"
        );
        assert_eq!(
            set(text, "status", None).unwrap(),
            "---\ntitle: A\nlist:\n  - x\n---\nstatus: body\n"
        );
        assert_eq!(
            set(text, "due", Some("2026-12-24")).unwrap(),
            "---\ntitle: A\nStatus:   to do\nlist:\n  - x\ndue: 2026-12-24\n---\nstatus: body\n"
        );
        assert_eq!(
            set("Body\n", "due", Some("x")).unwrap(),
            "---\ndue: x\n---\nBody\n"
        );
        assert_eq!(set("Body\n", "due", None).unwrap(), "Body\n");
        // An empty value is filled in.
        assert_eq!(
            set("---\ndue:\n---\n", "due", Some("x")).unwrap(),
            "---\ndue: x\n---\n"
        );
    }

    #[test]
    fn what_is_not_understood_is_not_overwritten() {
        for front in [
            "list:\n  - x",
            "list: [a]",
            "list: a\nlist: b",
            "list: >\n  x",
        ] {
            let text = format!("---\n{front}\n---\n");
            assert!(set(&text, "list", Some("y")).is_err(), "{front}");
            assert!(set(&text, "list", None).is_err(), "{front}");
        }
    }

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
