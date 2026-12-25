//! Text borrowed from elsewhere: a section of another note drawn in place, and
//! citations of a reference list.

use crate::links;
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::collections::HashMap;

/// What a page asks for from outside its own text.
pub(crate) enum Wanted<'a> {
    /// The text of the note a link written `[[like this]]` leads to.
    Note(&'a str),
    /// The reference list of the folder.
    References,
}

/// The lines under the heading named `heading`, up to the next one that is not
/// below it; all of the note, without its front matter, when none is named.
pub(super) fn section<'a>(note: &'a str, heading: Option<&str>) -> Option<&'a str> {
    let body = &note[links::body_start(note)..];
    let Some(heading) = heading else {
        return Some(body);
    };
    let wanted = heading.trim().to_lowercase();
    let mut found: Option<(usize, HeadingLevel)> = None;
    let mut title: Option<(usize, HeadingLevel, String)> = None;
    for (event, range) in Parser::new_ext(body, Options::ENABLE_WIKILINKS).into_offset_iter() {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                if let Some((from, rank)) = found
                    && level <= rank
                {
                    return Some(&body[from..range.start]);
                }
                title = Some((range.start, level, String::new()));
            }
            Event::Text(text) | Event::Code(text) => {
                if let Some(title) = &mut title {
                    title.2.push_str(&text);
                }
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some((from, level, text)) = title.take()
                    && found.is_none()
                    && text.trim().to_lowercase() == wanted
                {
                    found = Some((from, level));
                }
            }
            _ => {}
        }
    }
    found.map(|(from, _)| &body[from..])
}

fn is_key(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '-' | ':' | '.')
}

/// A BibTeX value at the start of `rest`: in braces, in quotes or bare. Returns
/// it and what follows.
fn value(rest: &str) -> (&str, &str) {
    let quoted = rest.starts_with('"');
    let mut depth = 0usize;
    for (at, c) in rest.char_indices() {
        match c {
            '{' => depth += 1,
            '}' if depth == 0 => return (&rest[..at], &rest[at..]),
            '}' => {
                depth -= 1;
                if depth == 0 && rest.starts_with('{') {
                    return (&rest[1..at], &rest[at + 1..]);
                }
            }
            '"' if quoted && at > 0 && depth == 0 => return (&rest[1..at], &rest[at + 1..]),
            ',' if depth == 0 && !quoted => return (&rest[..at], &rest[at..]),
            _ => {}
        }
    }
    (rest, "")
}

/// Every entry of a BibTeX list by its key, written out as one line.
fn entries(library: &str) -> HashMap<&str, String> {
    let mut all = HashMap::new();
    for entry in library.split('@').skip(1) {
        let Some((kind, rest)) = entry.split_once('{') else {
            continue;
        };
        let Some((key, mut rest)) = rest.split_once(',') else {
            continue;
        };
        let key = key.trim();
        if !kind.trim().chars().all(char::is_alphabetic)
            || key.is_empty()
            || !key.chars().all(is_key)
        {
            continue;
        }
        let mut fields = HashMap::new();
        while let Some((name, after)) = rest.split_once('=') {
            let (found, after) = value(after.trim_start());
            let plain = found.replace(['{', '}'], "");
            fields.insert(
                name.trim_matches([',', ' ', '\t', '\r', '\n'])
                    .to_lowercase(),
                plain.split_whitespace().collect::<Vec<_>>().join(" "),
            );
            rest = after;
        }
        let first = |names: &[&str]| {
            names
                .iter()
                .find_map(|name| fields.get(*name))
                .map(String::as_str)
                .filter(|found| !found.is_empty())
        };
        let mut line = String::new();
        if let Some(authors) = first(&["author", "editor"]) {
            line.push_str(authors);
            line.push(' ');
        }
        if let Some(year) = first(&["year", "date"]) {
            line.push_str(&format!("({year}). "));
        }
        for part in [
            first(&["title"]),
            first(&["journal", "booktitle", "publisher", "howpublished", "url"]),
        ]
        .into_iter()
        .flatten()
        {
            line.push_str(part.trim_end_matches('.'));
            line.push_str(". ");
        }
        all.insert(key, line.trim_end().to_owned());
    }
    all
}

/// Turns `[@key]` and `[@one; @two]` into numbers that lead to a list at the end.
/// A group naming a key the library does not have stays as written.
pub(super) fn cite<'a>(events: Vec<Event<'a>>, library: &str) -> Vec<Event<'a>> {
    let all = entries(library);
    let mut page = Vec::with_capacity(events.len());
    let mut cited: Vec<&str> = Vec::new();
    // The parser gives brackets as pieces of their own: they are joined first.
    let mut run = String::new();
    let mut code = false;
    for event in events {
        match event {
            Event::Text(text) if !code => run.push_str(&text),
            event => {
                numbered(&std::mem::take(&mut run), &all, &mut cited, &mut page);
                match event {
                    Event::Start(Tag::CodeBlock(_)) => code = true,
                    Event::End(TagEnd::CodeBlock) => code = false,
                    _ => {}
                }
                page.push(event);
            }
        }
    }
    numbered(&run, &all, &mut cited, &mut page);
    if !cited.is_empty() {
        page.push(Event::Html(
            "<section class=\"references\">\n<h2>References</h2>\n<ol>\n".into(),
        ));
        for key in cited {
            // A key holds nothing that needs escaping.
            page.push(Event::Html(format!("<li id=\"ref-{key}\">").into()));
            page.push(Event::Text(all[key].clone().into()));
            page.push(Event::Html("</li>\n".into()));
        }
        page.push(Event::Html("</ol>\n</section>\n".into()));
    }
    page
}

fn numbered<'a, 'b>(
    text: &str,
    all: &HashMap<&'b str, String>,
    cited: &mut Vec<&'b str>,
    page: &mut Vec<Event<'a>>,
) {
    let mut kept = 0;
    for (start, _) in text.match_indices("[@") {
        let Some(length) = text[start..].find(']') else {
            break;
        };
        let keys: Option<Vec<&'b str>> = text[start + 1..start + length]
            .split(';')
            .map(|one| {
                let key = one.trim().strip_prefix('@')?;
                all.get_key_value(key).map(|found| *found.0)
            })
            .collect();
        let Some(keys) = keys.filter(|_| start >= kept) else {
            continue;
        };
        let mut links = String::new();
        for key in keys {
            let at = cited.iter().position(|one| *one == key).unwrap_or_else(|| {
                cited.push(key);
                cited.len() - 1
            });
            links.push_str(&format!(
                "<a class=\"cite\" href=\"#ref-{key}\">[{}]</a>",
                at + 1
            ));
        }
        if start > kept {
            page.push(Event::Text(text[kept..start].to_owned().into()));
        }
        page.push(Event::Html(links.into()));
        kept = start + length + 1;
    }
    if kept < text.len() {
        page.push(Event::Text(text[kept..].to_owned().into()));
    }
}
