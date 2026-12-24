//! The tags of a note: the `tags` entry in its front matter.

use std::collections::HashSet;

use crate::links;

/// The names, each once whatever its case. `None`: the entry is written in a
/// form that is not understood, so nothing is taken from it.
pub(crate) fn read(text: &str) -> Option<Vec<String>> {
    let front: Vec<&str> = text[..links::body_start(text)].lines().collect();
    if front.is_empty() {
        return Some(Vec::new());
    }
    let lines = &front[1..front.len() - 1];
    let mut entries = lines
        .iter()
        .enumerate()
        .filter_map(|(at, line)| Some((at, value_of(line)?)));
    let Some((at, value)) = entries.next() else {
        return Some(Vec::new());
    };
    if entries.next().is_some() {
        return None;
    }
    let mut rest = &lines[at + 1..];
    let written: Vec<&str> = if value.is_empty() {
        let mut items = Vec::new();
        let mut indent = None;
        while let Some((spaces, item)) = rest.first().and_then(|line| item(line)) {
            if *indent.get_or_insert(spaces) != spaces {
                break;
            }
            items.push(item);
            rest = &rest[1..];
        }
        items
    } else if let Some(inner) = value.strip_prefix('[') {
        let inner = inner.strip_suffix(']')?.trim();
        if inner.is_empty() {
            Vec::new()
        } else {
            inner.split(',').collect()
        }
    } else if value == "~" || value == "null" {
        Vec::new()
    } else {
        vec![value]
    };
    // Whatever the entry still goes on with has not been understood.
    let next = rest.iter().find(|line| {
        let line = line.trim();
        !line.is_empty() && !line.starts_with('#')
    });
    if next.is_some_and(|line| line.starts_with([' ', '\t', '-'])) {
        return None;
    }
    let names = written.into_iter().map(name).collect::<Option<Vec<_>>>()?;
    let mut seen = HashSet::new();
    Some(
        (names.into_iter())
            .filter(|name| seen.insert(name.to_lowercase()))
            .map(str::to_owned)
            .collect(),
    )
}

/// What follows the key, if `line` is the `tags` entry itself.
fn value_of(line: &str) -> Option<&str> {
    let (key, value) = line.split_at_checked(5)?;
    let apart = value.is_empty() || value.starts_with([' ', '\t']);
    (key.eq_ignore_ascii_case("tags:") && apart).then(|| value.trim())
}

/// The indent and the value of a `- value` line.
fn item(line: &str) -> Option<(usize, &str)> {
    let body = line.trim_start();
    let value = body.strip_prefix("- ")?.trim();
    Some((line.len() - body.len(), value))
}

/// One value as a tag name: quotes and a leading `#` inside them dropped.
fn name(written: &str) -> Option<&str> {
    let written = written.trim();
    let quoted = (['"', '\''].into_iter())
        .find_map(|quote| written.strip_prefix(quote)?.strip_suffix(quote));
    let name = match quoted {
        Some(inner) => inner.strip_prefix('#').unwrap_or(inner),
        None => written,
    };
    let allowed = |c: char| c.is_alphanumeric() || matches!(c, '-' | '_' | '/');
    let number = name.chars().all(char::is_numeric);
    (name.chars().all(allowed) && !number).then_some(name)
}

#[cfg(test)]
mod tests {
    use super::read;

    fn front(lines: &str) -> Option<Vec<String>> {
        read(&format!("---\n{lines}\n---\nBody\n"))
    }

    fn some(names: &[&str]) -> Option<Vec<String>> {
        Some(names.iter().map(|&name| name.to_owned()).collect())
    }

    #[test]
    fn reads_the_three_forms() {
        let both = some(&["work", "video"]);
        assert_eq!(front("tags: [work, video]"), both);
        assert_eq!(front("tags:\n  - work\n  - video"), both);
        assert_eq!(front("tags:\n- work\n- video\ntitle: x"), both);
        assert_eq!(
            front("# mine\ntitle: x\nTags: [work, video]\n\n# end"),
            both
        );
        assert_eq!(front("tags: work"), some(&["work"]));
        assert_eq!(front(r##"tags: ["#work", 'video']"##), both);
        assert_eq!(
            front("tags: [été, a-b_c/d, 2024-plan]"),
            some(&["été", "a-b_c/d", "2024-plan"])
        );
    }

    #[test]
    fn a_name_is_taken_once_whatever_its_case() {
        assert_eq!(front("tags: [Work, work, WORK]"), some(&["Work"]));
    }

    #[test]
    fn finds_none_where_there_are_none() {
        for lines in ["title: x", "tags:", "tags: []", "tags: null", "tags: ~"] {
            assert_eq!(front(lines), some(&[]), "{lines}");
        }
        for text in [
            "",
            "tags: [a]\n",
            "---\ntags: [a]\n",
            "Text\n---\ntags: [a]\n---\n",
            "---\ntitle: x\n---\ntags: [a]\n",
        ] {
            assert_eq!(read(text), some(&[]), "{text:?}");
        }
    }

    #[test]
    fn takes_nothing_from_a_form_it_does_not_understand() {
        for lines in [
            "tags: [",
            "tags: [a,\n  b]",
            "tags: [a,]",
            "tags: a, b",
            "tags: a b",
            "tags: *all",
            "tags: &all [a]",
            "tags: [a] # why",
            "tags: >\n  a",
            "tags: a\n  b",
            "tags:\n  a: 1",
            "tags:\n  - a\n\n  - b",
            "tags:\n  # why\n  - a",
            "tags:\n  - a\n    - b",
            "tags:\n  - a\n- b",
            "tags:\n  - #a",
            "tags:\n  -",
            "tags: [my tag]",
            "tags: [2024]",
            "tags: [a]\ntags: [b]",
        ] {
            assert_eq!(front(lines), None, "{lines}");
        }
    }
}
