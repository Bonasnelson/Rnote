//! The links written in a note. A link is `[[name]]`, with an optional
//! `#heading` and `|alias`; `![[name]]` embeds.

use std::{collections::HashMap, ops::Range};

use pulldown_cmark::{Event, Options, Parser, Tag};

use crate::contract::{LinkStatus, MatchLine, Resolved};

#[derive(Debug)]
pub(crate) struct Link {
    /// As written, without the alias.
    pub target: String,
    /// Where the note's name is written in the text, without heading or alias.
    pub name: Range<usize>,
    pub at: MatchLine,
}

/// Every link in `text` (with `\n` line ends), in order. Code and front matter
/// hold none.
pub(crate) fn find(text: &str) -> Vec<Link> {
    let body = body_start(text);
    let code = code_ranges(&text[body..]);
    let mut links = Vec::new();
    let mut offset = 0;
    for (number, line) in (1..).zip(text.split('\n')) {
        let start = offset;
        offset += line.len() + 1;
        if start < body {
            continue;
        }
        let mut from = 0;
        while let Some(open) = line[from..].find("[[") {
            let open = from + open;
            let inner = &line[open + 2..];
            let length = inner.find(['[', ']']).unwrap_or(0);
            if length == 0 || !inner[length..].starts_with("]]") {
                from = open + 1;
                continue;
            }
            from = open + length + 4;
            let at = start - body + open;
            if code.iter().any(|range| range.contains(&at)) {
                continue;
            }
            let written = &inner[..length];
            // In a table the alias bar is written `\|`.
            let target = match written.split_once('|') {
                Some((target, _)) => target.strip_suffix('\\').unwrap_or(target),
                None => written,
            };
            let lead = start + open + 2 + target.len() - target.trim_start().len();
            let target = target.trim();
            if target.is_empty() {
                continue;
            }
            let name = lead..lead + split(target).0.trim_end().len();
            let (text, begin, end) = quote(line, open, from);
            links.push(Link {
                target: target.to_owned(),
                name,
                at: MatchLine {
                    line: number,
                    text,
                    start: begin,
                    end,
                },
            });
        }
    }
    links
}

/// Where the text after the front matter starts: a first line of `---`, closed
/// by another within 200 lines, as the editor reads it.
pub(crate) fn body_start(text: &str) -> usize {
    let mut lines = text.split_inclusive('\n');
    let Some("---\n") = lines.next() else {
        return 0;
    };
    let mut end = 4;
    for line in lines.take(199) {
        end += line.len();
        if line.trim_end_matches('\n') == "---" {
            return end;
        }
    }
    0
}

pub(crate) fn code_ranges(text: &str) -> Vec<Range<usize>> {
    Parser::new_ext(text, Options::ENABLE_TABLES)
        .into_offset_iter()
        .filter_map(|(event, range)| {
            matches!(event, Event::Code(_) | Event::Start(Tag::CodeBlock(_))).then_some(range)
        })
        .collect()
}

/// The line around `from..to`, and the columns of that stretch in it. A paragraph
/// is one line, so a long one is cut, or each of its links would copy all of it.
pub(crate) fn quote(line: &str, from: usize, to: usize) -> (String, u32, u32) {
    let (mut begin, mut end) = (0, line.len());
    if line.len() > 400 {
        begin = from.saturating_sub(150);
        while !line.is_char_boundary(begin) {
            begin -= 1;
        }
        end = (to + 150).min(line.len());
        while !line.is_char_boundary(end) {
            end += 1;
        }
    }
    let units = |to: usize| line[begin..to].encode_utf16().count() as u32;
    (line[begin..end].to_owned(), units(from), units(to))
}

/// A written name without the leading `/` and the `.md` it may carry.
pub(crate) fn bare(written: &str) -> &str {
    let name = written.trim();
    let name = name.strip_prefix('/').unwrap_or(name);
    match name.len().checked_sub(3) {
        Some(end)
            if name
                .get(end..)
                .is_some_and(|e| e.eq_ignore_ascii_case(".md")) =>
        {
            &name[..end]
        }
        _ => name,
    }
}

/// What every link to a note has in common: its name, without folder or case.
pub(crate) fn name_key(target: &str) -> String {
    let name = bare(split(target).0);
    name.rsplit('/').next().unwrap_or_default().to_lowercase()
}

/// The note a target names, and the heading in it. A block reference (`#^id`)
/// is followed to the note only.
pub(crate) fn split(target: &str) -> (&str, Option<&str>) {
    match target.split_once('#') {
        Some((name, heading)) => (
            name,
            Some(heading).filter(|h| !h.is_empty() && !h.starts_with('^')),
        ),
        None => (target, None),
    }
}

/// Every note of the folder, by the names a link can use.
pub(crate) struct Names {
    /// Path by lowercased path without ".md".
    paths: HashMap<String, String>,
    /// Paths by lowercased name.
    names: HashMap<String, Vec<String>>,
}

impl Names {
    pub fn new<'a>(notes: impl IntoIterator<Item = &'a str>) -> Self {
        let (mut paths, mut names) = (HashMap::new(), HashMap::<_, Vec<_>>::new());
        for path in notes {
            // Every note ends in ".md", in any case.
            let key = path[..path.len() - 3].to_lowercase();
            let name = key.rsplit('/').next().unwrap_or_default().to_owned();
            names.entry(name).or_default().push(path.to_owned());
            paths.insert(key, path.to_owned());
        }
        Self { paths, names }
    }

    pub fn has(&self, path: &str) -> bool {
        self.paths.contains_key(&bare(path).to_lowercase())
    }

    /// Where `target`, written in the note at `from`, leads. A bare name matches
    /// the linking note's folder first, then the shortest path, then the
    /// alphabet. A name with `/` is a path from the top folder.
    pub fn resolve(&self, from: &str, target: &str) -> Resolved {
        let (written, heading) = split(target);
        let led = |status, path: &str| Resolved {
            target: target.to_owned(),
            status,
            path: path.to_owned(),
            heading: heading.map(str::to_owned),
        };
        let written = written.trim();
        if written.is_empty() {
            return led(LinkStatus::Found, from);
        }
        let from_top = written.contains('/');
        let name = bare(written);
        let key = name.to_lowercase();
        let found = if from_top {
            self.paths.get(&key)
        } else {
            let here = folder_of(from).to_lowercase();
            self.names.get(&key).and_then(|notes| {
                notes.iter().min_by_key(|path| {
                    let path_key = path.to_lowercase();
                    let elsewhere = folder_of(&path_key) != here;
                    (elsewhere, path_key.chars().count(), path_key)
                })
            })
        };
        if let Some(path) = found {
            led(LinkStatus::Found, path)
        } else if is_other_file(name) {
            led(LinkStatus::Attachment, name)
        } else if from_top || folder_of(from).is_empty() {
            led(LinkStatus::Missing, &format!("{name}.md"))
        } else {
            led(
                LinkStatus::Missing,
                &format!("{}/{name}.md", folder_of(from)),
            )
        }
    }
}

fn folder_of(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

/// Whether a name ends in a file type, such as ".png". "Release 1.2" does not.
fn is_other_file(name: &str) -> bool {
    let file = name.rsplit('/').next().unwrap_or_default();
    file.rsplit_once('.').is_some_and(|(stem, kind)| {
        !stem.is_empty()
            && (1..=8).contains(&kind.len())
            && kind.bytes().all(|b| b.is_ascii_alphanumeric())
            && kind.bytes().any(|b| b.is_ascii_alphabetic())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(text: &str) -> Vec<(String, u32, u32, u32)> {
        find(text)
            .into_iter()
            .map(|l| (l.target, l.at.line, l.at.start, l.at.end))
            .collect()
    }

    fn link(target: &str, line: u32, start: u32, end: u32) -> (String, u32, u32, u32) {
        (target.to_owned(), line, start, end)
    }

    #[test]
    fn links_give_their_line_and_position() {
        assert_eq!(
            found("see [[Plan]] and [[Plan|the plan]]\n\n[[Plan#Risks]] [[Plan#^b1]] [[#Risks]]"),
            vec![
                link("Plan", 1, 4, 12),
                link("Plan", 1, 17, 34),
                link("Plan#Risks", 3, 0, 14),
                link("Plan#^b1", 3, 15, 27),
                link("#Risks", 3, 28, 38),
            ]
        );
        assert_eq!(find("a\n- [[b]] c")[0].at.text, "- [[b]] c");
    }

    #[test]
    fn positions_count_utf16_units() {
        assert_eq!(found("é 🎉 [[Ünï]]"), vec![link("Ünï", 1, 5, 12)]);
    }

    #[test]
    fn an_embed_is_a_link() {
        assert_eq!(found("![[pic.png]]"), vec![link("pic.png", 1, 1, 12)]);
    }

    #[test]
    fn a_link_in_a_table_drops_the_escaped_alias() {
        assert_eq!(
            found("| x |\n|---|\n| [[Plan\\|the plan]] |"),
            vec![link("Plan", 3, 2, 20)]
        );
    }

    #[test]
    fn code_holds_no_links() {
        assert_eq!(
            found("`[[a]]` [[b]]\n\n```\n[[c]]\n```\n\n    [[d]]\n\n[[e]]"),
            vec![link("b", 1, 8, 13), link("e", 9, 0, 5)]
        );
    }

    #[test]
    fn front_matter_holds_no_links() {
        assert_eq!(
            found("---\nrelated: \"[[a]]\"\n---\n[[b]]"),
            vec![link("b", 4, 0, 5)]
        );
        // Never closed: an ordinary rule, then text.
        assert_eq!(found("---\n[[a]]"), vec![link("a", 2, 0, 5)]);
    }

    #[test]
    fn brackets_that_name_nothing_are_not_links() {
        assert_eq!(
            found("[[]] [[ ]] [[|x]] [[a\nb]] [one] [[two] [[[c]]"),
            vec![link("c", 2, 18, 23)]
        );
    }

    #[test]
    fn a_very_long_line_is_quoted_around_the_link() {
        let line = format!("{}[[a]]{}", "x".repeat(1000), "é".repeat(1000));
        let at = &find(&line)[0].at;
        assert_eq!(
            at.text,
            format!("{}[[a]]{}", "x".repeat(150), "é".repeat(75))
        );
        assert_eq!((at.start, at.end), (150, 155));
    }

    #[test]
    fn a_target_splits_into_name_and_heading() {
        assert_eq!(split("Plan"), ("Plan", None));
        assert_eq!(split("Plan#Risks"), ("Plan", Some("Risks")));
        assert_eq!(split("Plan#^b1"), ("Plan", None));
        assert_eq!(split("#Risks"), ("", Some("Risks")));
        assert_eq!(split("Plan#"), ("Plan", None));
    }

    /// Status, path and heading of a link written in `from`.
    fn lead(from: &str, target: &str) -> (LinkStatus, String, Option<String>) {
        let names = Names::new([
            "Plan.md",
            "work/Plan.md",
            "work/deep/Plan.md",
            "b/Zed.md",
            "a/Zed.md",
            "longer/Yan.md",
            "z/Yan.md",
            "work/Ünï Note.MD",
            "node.js.md",
        ]);
        let found = names.resolve(from, target);
        assert_eq!(found.target, target);
        (found.status, found.path, found.heading)
    }

    fn to(path: &str) -> (LinkStatus, String, Option<String>) {
        (LinkStatus::Found, path.to_owned(), None)
    }

    fn missing(path: &str) -> (LinkStatus, String, Option<String>) {
        (LinkStatus::Missing, path.to_owned(), None)
    }

    #[test]
    fn a_bare_name_prefers_the_folder_then_the_shortest_then_the_alphabet() {
        assert_eq!(lead("work/x.md", "plan"), to("work/Plan.md"));
        assert_eq!(lead("x.md", "Plan"), to("Plan.md"));
        assert_eq!(lead("other/x.md", "Plan"), to("Plan.md"));
        assert_eq!(lead("x.md", "Yan"), to("z/Yan.md"));
        assert_eq!(lead("x.md", "Zed"), to("a/Zed.md"));
        assert_eq!(lead("b/x.md", "Zed"), to("b/Zed.md"));
    }

    #[test]
    fn case_accents_and_md_do_not_matter() {
        assert_eq!(lead("x.md", "ÜNÏ NOTE"), to("work/Ünï Note.MD"));
        assert_eq!(lead("x.md", "Plan.MD"), to("Plan.md"));
        assert_eq!(lead("x.md", "node.js"), to("node.js.md"));
    }

    #[test]
    fn a_folder_path_is_from_the_top_folder() {
        assert_eq!(lead("x.md", "Work/Deep/PLAN"), to("work/deep/Plan.md"));
        assert_eq!(lead("work/x.md", "/Plan"), to("Plan.md"));
        // `deep` is inside `work`, so from the top it is not there.
        assert_eq!(lead("work/x.md", "deep/Plan"), missing("deep/Plan.md"));
    }

    #[test]
    fn a_heading_is_kept_and_alone_means_this_note() {
        let at = |path: &str| (LinkStatus::Found, path.to_owned(), Some("Risks".to_owned()));
        assert_eq!(lead("x.md", "Plan#Risks"), at("Plan.md"));
        assert_eq!(lead("work/x.md", "#Risks"), at("work/x.md"));
    }

    #[test]
    fn a_missing_note_says_where_it_would_be_made() {
        assert_eq!(lead("work/x.md", "New"), missing("work/New.md"));
        assert_eq!(lead("x.md", "New.md"), missing("New.md"));
        assert_eq!(lead("work/x.md", "Other/New"), missing("Other/New.md"));
        assert_eq!(lead("work/x.md", "/New"), missing("New.md"));
        // A number after a dot is not a file type.
        assert_eq!(lead("x.md", "Release 1.2"), missing("Release 1.2.md"));
    }

    #[test]
    fn another_file_type_is_an_attachment() {
        for name in ["pic.png", "files/report.PDF", "song.mp3"] {
            assert_eq!(
                lead("work/x.md", name),
                (LinkStatus::Attachment, name.to_owned(), None)
            );
        }
    }
}
