//! A note as HTML that is safe to show: nothing written in it runs or loads.

mod reuse;
pub(crate) use reuse::Wanted;

use pulldown_cmark::{CowStr, Event, LinkType, Options, Parser, Tag, TagEnd, html};
use pulldown_latex::{
    Parser as Latex, RenderConfig, Storage,
    config::DisplayMode,
    event::{Content, Event as Part},
    push_mathml,
};

use crate::{
    clip,
    contract::{LinkStatus, Resolved},
    links,
    media::Kind,
    sheet,
};

/// `text` has `\n` line ends. `resolve` says where a wiki link leads (none to
/// leave it as text), and
/// `picture` gives the data address of a picture in the notes folder, and
/// `media` the address of a PDF, video or audio file there.
pub(crate) fn render(
    text: &str,
    resolve: impl Fn(&str) -> Option<Resolved>,
    mut picture: impl FnMut(&str) -> Option<String>,
    media: impl Fn(&str) -> Option<(Kind, String)>,
    read: impl Fn(Wanted) -> Option<String>,
) -> String {
    let body = &text[links::body_start(text)..];
    let events = footnotes_last(events(body, &resolve, &mut picture, &media, &read));
    // The list is only looked for when something may cite it.
    let library = body
        .contains("[@")
        .then(|| read(Wanted::References))
        .flatten();
    let events = match &library {
        Some(library) => reuse::cite(events, library),
        None => events,
    };
    let mut page = String::new();
    html::push_html(&mut page, events.into_iter());
    page
}

/// The most other notes one page draws inside itself.
const MOST_BORROWED: usize = 20;

fn events<'a>(
    body: &'a str,
    resolve: &dyn Fn(&str) -> Option<Resolved>,
    picture: &mut dyn FnMut(&str) -> Option<String>,
    media: &dyn Fn(&str) -> Option<(Kind, String)>,
    read: &dyn Fn(Wanted) -> Option<String>,
) -> Vec<Event<'a>> {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_WIKILINKS
        | Options::ENABLE_MATH
        | Options::ENABLE_FOOTNOTES;
    let mut events = Vec::new();
    // The open table: its rows of cells, the heading first. A cell is what is
    // written in it and where its drawn events are.
    let mut table: Vec<Vec<(&str, usize, usize)>> = Vec::new();
    // For each open link or image: the text that closes it (`None` for the
    // parser's own end of a link), where its label starts, and the address to
    // show if the label is empty.
    let mut open: Vec<(Option<&str>, usize, Option<CowStr>)> = Vec::new();
    let mut borrowed = 0;
    // True inside the link that a borrowed section replaced.
    let mut replaced = false;
    for (event, range) in Parser::new_ext(body, options).into_offset_iter() {
        if replaced {
            replaced = !matches!(event, Event::End(TagEnd::Image));
            continue;
        }
        let event = match event {
            Event::Start(Tag::TableHead | Tag::TableRow) => {
                table.push(Vec::new());
                event
            }
            Event::Start(Tag::TableCell) => {
                if let Some(row) = table.last_mut() {
                    let written = body[range].trim_matches(['|', ' ', '\t']);
                    row.push((written, events.len() + 1, 0));
                }
                event
            }
            Event::End(TagEnd::TableCell) => {
                if let Some(cell) = table.last_mut().and_then(|row| row.last_mut()) {
                    cell.2 = events.len();
                }
                event
            }
            Event::End(TagEnd::Table) => {
                work_out(&mut events, &std::mem::take(&mut table));
                event
            }
            // A diagram the app drew, written into the text of an export. As an
            // image it runs and loads nothing.
            Event::Start(Tag::Image { ref dest_url, .. })
                if dest_url.starts_with("data:image/svg+xml;base64,") =>
            {
                open.push((None, events.len() + 1, None));
                event
            }
            // Written HTML is shown, not obeyed.
            Event::Html(text) | Event::InlineHtml(text) => Event::Text(text),
            Event::Start(Tag::HtmlBlock) => Event::Html("<pre>".into()),
            Event::End(TagEnd::HtmlBlock) => Event::Html("</pre>\n".into()),
            Event::InlineMath(source) => maths(&source, DisplayMode::Inline),
            Event::DisplayMath(source) => maths(&source, DisplayMode::Block),
            Event::Start(Tag::Image {
                link_type,
                ref dest_url,
                ..
            }) if !is_web(dest_url)
                && let Some(data) = picture(unescaped(dest_url)) =>
            {
                open.push((None, events.len() + 1, None));
                Event::Start(Tag::Image {
                    link_type: match link_type {
                        LinkType::WikiLink { .. } => LinkType::Inline,
                        other => other,
                    },
                    dest_url: data.into(),
                    title: "".into(),
                    id: "".into(),
                })
            }
            Event::Start(Tag::Image { ref dest_url, .. })
                if !is_web(dest_url)
                    && let Some((kind, address)) = media(unescaped(dest_url)) =>
            {
                // The label stays as a caption below.
                events.push(Event::Html(player(kind, &address).into()));
                open.push((Some(""), events.len(), None));
                continue;
            }
            // `![[Note#Heading]]`: that part of the note, drawn here. What it
            // borrows itself is not followed, so nothing can go round.
            Event::Start(Tag::Image {
                link_type: LinkType::WikiLink { .. },
                ref dest_url,
                ..
            }) if borrowed < MOST_BORROWED
                && let Some(part) = borrow(unescaped(dest_url), read) =>
            {
                borrowed += 1;
                replaced = true;
                events.push(Event::Html("<div class=\"embed\">\n".into()));
                let inner = self::events(&part, resolve, picture, media, &|_| None);
                events.extend(inner.into_iter().map(|event| match event {
                    // Its boxes are not this note's to tick.
                    Event::TaskListMarker(done) => {
                        Event::Text(if done { "\u{2611} " } else { "\u{2610} " }.into())
                    }
                    event => event.into_static(),
                }));
                events.push(Event::Html("</div>\n".into()));
                continue;
            }
            Event::Start(
                Tag::Link {
                    link_type,
                    ref dest_url,
                    ..
                }
                | Tag::Image {
                    link_type,
                    ref dest_url,
                    ..
                },
            ) => {
                let image = matches!(event, Event::Start(Tag::Image { .. }));
                // A link cannot hold another.
                let inside = open.iter().any(|(close, ..)| *close != Some(""));
                let (start, close, fallback) = if matches!(link_type, LinkType::WikiLink { .. }) {
                    match resolve(unescaped(dest_url)) {
                        Some(to) => (wiki(&to), Some("</a>"), None),
                        None => (String::new(), Some(""), None),
                    }
                } else if !image {
                    if link_type == LinkType::Email || is_web(dest_url) || is_mail(dest_url) {
                        open.push((None, events.len(), None));
                        events.push(event);
                        continue;
                    }
                    (String::new(), Some(""), None)
                } else if is_web(dest_url) && !inside {
                    let start = format!("<a href=\"{}\">", escaped(dest_url));
                    (start, Some("</a>"), Some(dest_url.clone()))
                } else {
                    (String::new(), Some(""), Some(dest_url.clone()))
                };
                events.push(Event::Html(start.into()));
                open.push((close, events.len(), fallback));
                continue;
            }
            Event::End(end @ (TagEnd::Link | TagEnd::Image)) => {
                let Some((close, label, fallback)) = open.pop() else {
                    continue;
                };
                if let Some(close) = close {
                    if let Some(address) = fallback.filter(|_| events.len() == label) {
                        events.push(Event::Text(address));
                    }
                    Event::Html(close.into())
                } else {
                    Event::End(end)
                }
            }
            event => event,
        };
        events.push(event);
    }
    events
}

/// The text `target`, a note or `Note#Heading`, asks to have drawn.
fn borrow(target: &str, read: &dyn Fn(Wanted) -> Option<String>) -> Option<String> {
    let (name, heading) = match target.split_once('#') {
        Some((name, heading)) => (name, Some(heading)),
        None => (target, None),
    };
    let note = read(Wanted::Note(name))?;
    reuse::section(&note, heading).map(str::to_owned)
}

/// Puts values where a finished table's formulas were.
fn work_out(events: &mut Vec<Event>, table: &[Vec<(&str, usize, usize)>]) {
    let Some((head, rows)) = table.split_first() else {
        return;
    };
    let written = |row: &[(&str, usize, usize)]| -> Vec<String> {
        row.iter().map(|cell| cell.0.to_owned()).collect()
    };
    let rows_written: Vec<_> = rows.iter().map(|row| written(row)).collect();
    // From the last cell back, so that the places before it stay right.
    for (row, column, value) in sheet::work(&written(head), &rows_written, &clip::today())
        .into_iter()
        .rev()
    {
        let (_, from, to) = rows[row][column];
        events.splice(from..to, [Event::Text(value.into())]);
    }
}

/// Footnote texts, wherever they are written, moved to the end in the order
/// they are cited.
fn footnotes_last(events: Vec<Event>) -> Vec<Event> {
    let mut page = Vec::with_capacity(events.len());
    let mut notes: Vec<(CowStr, Vec<Event>)> = Vec::new();
    let mut cited: Vec<CowStr> = Vec::new();
    let mut inside = false;
    for event in events {
        match &event {
            Event::Start(Tag::FootnoteDefinition(label)) => {
                notes.push((label.clone(), Vec::new()));
                inside = true;
            }
            Event::FootnoteReference(label) if !inside => cited.push(label.clone()),
            _ => {}
        }
        let end = matches!(event, Event::End(TagEnd::FootnoteDefinition));
        match notes.last_mut() {
            Some(note) if inside => note.1.push(event),
            _ => page.push(event),
        }
        inside &= !end;
    }
    if notes.is_empty() {
        return page;
    }
    // Uncited ones stay, after the others.
    notes.sort_by_key(|(label, _)| {
        let place = cited.iter().position(|one| one == label);
        place.unwrap_or(usize::MAX)
    });
    page.push(Event::Html(
        "<section class=\"footnotes\">\n<hr />\n".into(),
    ));
    page.extend(notes.into_iter().flat_map(|note| note.1));
    page.push(Event::Html("</section>\n".into()));
    page
}

/// A formula as MathML, or the written text if it cannot be drawn.
fn maths(source: &str, mode: DisplayMode) -> Event<'static> {
    let fence = if mode == DisplayMode::Block {
        "$$"
    } else {
        "$"
    };
    // The length keeps a hostile formula from using up the stack or the time.
    let drawn = (source.len() <= 4_000)
        .then(|| {
            std::panic::catch_unwind(|| mathml(source, mode))
                .ok()
                .flatten()
        })
        .flatten();
    match drawn {
        Some(drawn) => Event::InlineHtml(drawn.into()),
        None => Event::Code(format!("{fence}{source}{fence}").into()),
    }
}

fn mathml(source: &str, display_mode: DisplayMode) -> Option<String> {
    let storage = Storage::new();
    let parts: Vec<Part> = Latex::new(source, &storage)
        .collect::<Result<_, _>>()
        .ok()?;
    // The library writes operator names as they are, so only plain ones pass.
    let plain = |name: &str| {
        name.chars()
            .all(|c| c.is_alphanumeric() || " -*.'".contains(c))
    };
    if parts
        .iter()
        .any(|part| matches!(part, Part::Content(Content::Function(name)) if !plain(name)))
    {
        return None;
    }
    let mut drawn = String::new();
    let config = RenderConfig {
        display_mode,
        ..RenderConfig::default()
    };
    let parts = parts.into_iter().map(Ok::<_, std::convert::Infallible>);
    push_mathml(&mut drawn, parts, config).ok()?;
    Some(drawn)
}

/// What shows or plays a file in the preview.
fn player(kind: Kind, address: &str) -> String {
    let address = escaped(address);
    match kind {
        Kind::Video => format!("<video controls preload=\"metadata\" src=\"{address}\"></video>"),
        Kind::Audio => format!("<audio controls preload=\"metadata\" src=\"{address}\"></audio>"),
        Kind::Pdf => format!("<iframe class=\"pdf\" title=\"PDF\" src=\"{address}\"></iframe>"),
    }
}

/// A target as meant. In a table the alias bar is written `\|`, which leaves
/// the backslash behind.
pub(crate) fn unescaped(target: &str) -> &str {
    target.strip_suffix('\\').unwrap_or(target).trim()
}

/// A whole HTML page around `body` that runs nothing and loads nothing.
pub(crate) fn document(title: &str, body: &str) -> String {
    format!(
        "<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n\
         <meta http-equiv=\"Content-Security-Policy\" \
         content=\"default-src 'none'; img-src data:; style-src 'unsafe-inline'\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{}</title>\n<style>\n{STYLE}</style>\n</head>\n<body>\n{body}</body>\n</html>\n",
        escaped(title)
    )
}

const STYLE: &str = ":root { color-scheme: light dark; }
body { max-width: 46em; margin: 2em auto; padding: 0 1em; font: 16px/1.6 'Segoe UI', system-ui, sans-serif; overflow-wrap: break-word; }
img { max-width: 100%; }
pre { overflow-x: auto; padding: 0.75em; border: 1px solid #8886; }
table { border-collapse: collapse; }
th, td { border: 1px solid #8886; padding: 0.25em 0.6em; text-align: left; }
blockquote { margin-left: 0; padding-left: 1.5em; opacity: 0.8; }
.embed { border-inline-start: 1px solid #8886; padding-inline-start: 1em; }
.footnotes { font-size: 0.9em; }
.embed { border: 1px solid #8884; border-radius: 6px; padding: 0 1em; }
.references { font-size: 0.9em; }
.footnote-definition { display: flex; gap: 0.6em; }
.footnote-definition p { margin: 0.2em 0; }
";

fn is_web(address: &str) -> bool {
    let address = address.to_ascii_lowercase();
    address.starts_with("http://") || address.starts_with("https://")
}

fn is_mail(address: &str) -> bool {
    address.to_ascii_lowercase().starts_with("mailto:")
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The opening tag of a wiki link. It goes nowhere by itself: the preview reads
/// what it says.
fn wiki(to: &Resolved) -> String {
    let status = match to.status {
        LinkStatus::Found => "found",
        LinkStatus::Missing => "missing",
        LinkStatus::Attachment => "attachment",
    };
    let heading = to.heading.as_ref().map_or(String::new(), |heading| {
        format!(" data-heading=\"{}\"", escaped(heading))
    });
    format!(
        "<a class=\"wiki\" href=\"#\" data-target=\"{}\" data-status=\"{status}\" data-path=\"{}\"{heading}>",
        escaped(&to.target),
        escaped(&to.path),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::links::Names;

    fn page(text: &str) -> String {
        let names = Names::new(["Plan.md", "work/Plan.md"]);
        render(
            text,
            |target| Some(names.resolve("work/x.md", target)),
            |address| (address == "x.png").then(|| "data:image/png;base64,AA==".to_owned()),
            |address| {
                let kind = crate::media::kind(address)?.0;
                (!address.starts_with("gone")).then(|| (kind, format!("http://files/{address}&")))
            },
            |_| None,
        )
    }

    /// A page that may take from one other note and one reference list.
    fn borrowing(text: &str, note: &str, references: &str) -> String {
        render(
            text,
            |_| None,
            |_| None,
            |_| None,
            |wanted| match wanted {
                Wanted::Note("Other") => Some(note.to_owned()),
                Wanted::Note(_) => None,
                Wanted::References => Some(references.to_owned()),
            },
        )
    }

    const OTHER: &str = "---\nt: 1\n---\n# Intro\n\nfirst\n\n## Part ##\n\n- [x] done\n\n```\n# not a heading\n```\n\n# After\n\nlast\n";

    #[test]
    fn a_section_of_another_note_is_drawn_in_place() {
        let part = borrowing("top\n\n![[Other#part]]\n\nend", OTHER, "");
        holds(
            &part,
            &[
                "<div class=\"embed\">",
                "<h2>Part</h2>",
                "\u{2611} done",
                "# not a heading",
                "end",
            ],
        );
        assert!(
            !part.contains("first") && !part.contains("After") && !part.contains("checkbox"),
            "{part}"
        );
        let whole = borrowing("![[Other]]", OTHER, "");
        holds(&whole, &["<h1>Intro</h1>", "last"]);
        assert!(!whole.contains("t: 1"), "{whole}");
    }

    #[test]
    fn a_section_that_is_missing_or_embeds_again_stays_small() {
        for text in ["![[Other#Nothing]]", "![[Gone]]", "`![[Other]]`"] {
            assert!(!borrowing(text, OTHER, "").contains("embed\""), "{text}");
        }
        let again = borrowing("![[Other]]", "![[Other]] ![[Other]]", "");
        assert_eq!(again.matches("class=\"embed\"").count(), 1, "{again}");
        let many = borrowing(&"![[Other]]\n\n".repeat(60), "x", "");
        assert_eq!(many.matches("class=\"embed\"").count(), 20);
    }

    const LIBRARY: &str = "@book{knuth, author = {Knuth, D. and Plass, M.}, title = {Breaking {Lines} <b>}, year = 1981, publisher = \"Wiley\"}\n\n@article{doe:2020,\n  title = {Second},\n  journal = {J. of Tests},\n  year = {2020}\n}\n";

    #[test]
    fn citations_are_numbered_and_listed_in_the_order_met() {
        let cited = borrowing(
            "B [@doe:2020] then A [@knuth; @doe:2020], not [@nobody] or `[@knuth]`.",
            "",
            LIBRARY,
        );
        holds(
            &cited,
            &[
                "B <a class=\"cite\" href=\"#ref-doe:2020\">[1]</a>",
                "<a class=\"cite\" href=\"#ref-knuth\">[2]</a><a class=\"cite\" href=\"#ref-doe:2020\">[1]</a>",
                "[@nobody]",
                "<code>[@knuth]</code>",
                "<li id=\"ref-doe:2020\">(2020). Second. J. of Tests.</li>",
                "<li id=\"ref-knuth\">Knuth, D. and Plass, M. (1981). Breaking Lines &lt;b&gt;. Wiley.</li>",
            ],
        );
        assert!(
            cited.find("ref-doe:2020\">(") < cited.find("ref-knuth\">Knuth"),
            "{cited}"
        );
        assert_eq!(borrowing("[@knuth]", "", ""), "<p>[@knuth]</p>\n");
    }

    #[test]
    fn a_pdf_video_or_sound_file_is_played_or_shown() {
        holds(
            &page("![](a.mp4) ![[b.mp3]] ![the plan](c.pdf)"),
            &[
                "<video controls preload=\"metadata\" src=\"http://files/a.mp4&amp;\"></video>",
                "<audio controls preload=\"metadata\" src=\"http://files/b.mp3&amp;\"></audio>",
                "<iframe class=\"pdf\" title=\"PDF\" src=\"http://files/c.pdf&amp;\"></iframe>the plan",
            ],
        );
        let missing = page("![](gone.mp4) ![](https://example.org/a.mp4)");
        assert!(!missing.contains("<video"), "{missing}");
    }

    #[test]
    fn maths_is_drawn() {
        holds(
            &page("so $x^2$ and\n\n$$\\frac{1}{2}$$"),
            &["<msup>", "<mfrac>", "display=\"block\""],
        );
        assert_eq!(page("costs $5 and $10"), "<p>costs $5 and $10</p>\n");
    }

    #[test]
    fn maths_that_is_broken_or_hostile_is_only_text() {
        assert_eq!(page("$\\nothing$"), "<p><code>$\\nothing$</code></p>\n");
        for source in [
            "$\\operatorname{<img src=x onerror=alert(1)>}$",
            "$\\operatorname{<mi onclick=alert(1)>}$",
            "$\\operatorname{<!--}$",
            "$\\text{</math><img src=x onerror=alert(1)>}$",
            "$\\textbf{<script>alert(1)</script>}$",
            "$\\color{\"><img src=x>}{y}$",
            "$\\begin{array}{<img>}x\\end{array}$",
            "$\\nothing<script>alert(1)</script>$",
            "$\\def\\a{\\a\\a}\\a$",
            &format!("${}x{}$", "{".repeat(100_000), "}".repeat(100_000)),
            &format!("${}x$", "\\sqrt".repeat(1_900)),
        ] {
            let shown = page(source);
            for never in ["<img", "<script", "<!--", "<mi onclick", "<merror"] {
                assert!(!shown.contains(never), "{never} is in {shown}");
            }
        }
    }

    #[test]
    fn footnotes_are_gathered_at_the_end_in_the_order_they_are_cited() {
        let shown = page("[^b]: Second.\n[^a]: First.\n\nText[^a] and more[^b].\n\nAfter.");
        let at = |part: &str| {
            shown
                .find(part)
                .unwrap_or_else(|| panic!("{part} in {shown}"))
        };
        assert!(at("After.") < at("<section class=\"footnotes\">"));
        assert!(at("First.") < at("Second."));
        holds(
            &shown,
            &["<sup class=\"footnote-reference\"><a href=\"#a\">1</a>"],
        );
        assert!(!page("No notes.").contains("footnotes"));
        assert!(!page("x[^\"><img src=y>]\n\n[^\"><img src=y>]: z").contains("<img"));
    }

    #[test]
    fn a_formula_in_a_table_shows_its_value_and_the_text_stays_if_it_cannot() {
        let shown = page(
            "| Item | Price | Qty | Cost |\n|---|---|---|---|\n| a | 2.5 | 4 | ={Price}*{Qty}*1 |\n\
             | b | 3 | 2 | ={price}*{qty} |\n| Total | =sum(Price) | =max(Qty) | =sum(Cost) |\n\
             | bad | ={Nope}*2 | =sum(Gone) | =1+ |",
        );
        holds(
            &shown,
            &[
                "<td>10</td>",
                "<td>6</td>",
                "<td>5.5</td>",
                "<td>4</td>",
                "<td>16</td>",
                "<td>={Nope}*2</td>",
                "<td>=sum(Gone)</td>",
                "<td>=1+</td>",
            ],
        );
        // Outside a table it is only text.
        assert_eq!(page("=1+1"), "<p>=1+1</p>\n");
    }

    #[test]
    fn a_drawn_picture_written_in_the_text_is_kept() {
        let shown = page("![flow](data:image/svg+xml;base64,PHN2Zy8+)");
        holds(
            &shown,
            &["<img src=\"data:image/svg+xml;base64,PHN2Zy8+\" alt=\"flow\""],
        );
        assert!(!page("![x](data:text/html;base64,PHA+)").contains("<img"));
    }

    fn holds(page: &str, parts: &[&str]) {
        for part in parts {
            assert!(page.contains(part), "{part} is not in {page}");
        }
    }

    #[test]
    fn markdown_blocks_are_drawn() {
        let text =
            "# Title\n\n- [x] done\n\n| a |\n|---|\n| b |\n\n```rust\nif a < b {}\n```\n\n~~old~~";
        holds(
            &page(text),
            &[
                "<h1>Title</h1>",
                "<input disabled=\"\" type=\"checkbox\" checked=\"\"/>",
                "<th>a</th>",
                "<td>b</td>",
                "<code class=\"language-rust\">if a &lt; b {}",
                "<del>old</del>",
            ],
        );
    }

    #[test]
    fn a_wiki_link_says_where_it_leads() {
        assert_eq!(
            page("[[plan]] [[Plan|the plan]] [[New#Part]] [[a.png]]"),
            concat!(
                "<p><a class=\"wiki\" href=\"#\" data-target=\"plan\" data-status=\"found\" ",
                "data-path=\"work/Plan.md\">plan</a> ",
                "<a class=\"wiki\" href=\"#\" data-target=\"Plan\" data-status=\"found\" ",
                "data-path=\"work/Plan.md\">the plan</a> ",
                "<a class=\"wiki\" href=\"#\" data-target=\"New#Part\" data-status=\"missing\" ",
                "data-path=\"work/New.md\" data-heading=\"Part\">New#Part</a> ",
                "<a class=\"wiki\" href=\"#\" data-target=\"a.png\" data-status=\"attachment\" ",
                "data-path=\"a.png\">a.png</a></p>\n"
            )
        );
    }

    #[test]
    fn a_table_alias_and_code_are_read_as_the_editor_reads_them() {
        holds(
            &page("| x |\n|---|\n| [[Plan\\|the plan]] |"),
            &["data-target=\"Plan\" ", ">the plan</a></td>"],
        );
        assert_eq!(page("`[[Plan]]`"), "<p><code>[[Plan]]</code></p>\n");
    }

    #[test]
    fn front_matter_is_left_out() {
        assert_eq!(page("---\ntags: [a]\n---\nBody"), "<p>Body</p>\n");
    }

    #[test]
    fn hostile_text_is_only_text() {
        let page = page(concat!(
            "<script>alert(1)</script>\n\n",
            "x <img src=y onerror=alert(1)> [go](javascript:alert(1)) [d](DATA:text/html,x) ",
            "<javascript:alert(2)> [e](&#106;avascript:alert(3)) [f](file:///c:/x) ",
            "[[a\"><i>]]"
        ));
        holds(
            &page,
            &[
                "<pre>&lt;script&gt;alert(1)&lt;/script&gt;",
                "&lt;img src=y onerror=alert(1)&gt;",
                " go ",
                "data-target=\"a&quot;&gt;&lt;i&gt;\"",
            ],
        );
        for never in [
            "<script", "<img", "<i>", "href=\"j", "href=\"d", "href=\"D", "href=\"f",
        ] {
            assert!(!page.contains(never), "{never} is in {page}");
        }
    }

    #[test]
    fn web_and_mail_links_are_kept() {
        holds(
            &page("[w](HTTPS://example.com/a?b=1&c=2) <a@example.com> [m](mailto:b@example.com)"),
            &[
                "<a href=\"HTTPS://example.com/a?b=1&amp;c=2\">w</a>",
                "<a href=\"mailto:a@example.com\">a@example.com</a>",
                "<a href=\"mailto:b@example.com\">m</a>",
            ],
        );
    }

    #[test]
    fn a_picture_of_the_folder_is_put_inside() {
        assert_eq!(
            page("![a cat](x.png) ![[x.png]] ![[gone.png]] ![](gone.png)"),
            concat!(
                "<p><img src=\"data:image/png;base64,AA==\" alt=\"a cat\" /> ",
                "<img src=\"data:image/png;base64,AA==\" alt=\"x.png\" /> ",
                "<a class=\"wiki\" href=\"#\" data-target=\"gone.png\" data-status=\"attachment\" ",
                "data-path=\"gone.png\">gone.png</a> gone.png</p>\n"
            )
        );
    }

    #[test]
    fn a_remote_image_is_a_link_and_loads_nothing() {
        let page = page(concat!(
            "![cat](https://example.com/c.png) ![](https://example.com/d.png) ![](pic.png) ",
            "[![b](https://example.com/b.png)](https://example.com)"
        ));
        assert_eq!(
            page,
            concat!(
                "<p><a href=\"https://example.com/c.png\">cat</a> ",
                "<a href=\"https://example.com/d.png\">https://example.com/d.png</a> ",
                "pic.png ",
                "<a href=\"https://example.com\">b</a></p>\n"
            )
        );
    }
}
