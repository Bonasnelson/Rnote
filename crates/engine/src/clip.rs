//! A web page as a note. No network here: the caller downloads the page.

use std::collections::HashMap;

use dom_smoothie::{Readability, dom_query::Document};
use htmd::HtmlToMarkdown;
use url::Url;

use crate::{contract::EngineError, names::check_name};

const MOST_VALUE: usize = 500;
/// The parser takes time by the square of the depth; real pages stay far below.
const MOST_DEPTH: usize = 512;
/// The converters recurse, and an overflowed stack ends the whole app.
const STACK: usize = 32 << 20;

pub struct Clip {
    pub title: String,
    pub text: String,
    /// The web addresses of the pictures the note still points to.
    pub pictures: Vec<String>,
}

/// `address` is where `html` came from, `captured` today's date, and `local` the
/// pictures already kept in the folder, by their web address.
pub fn note(
    html: &str,
    address: &str,
    whole_page: bool,
    captured: &str,
    local: &HashMap<String, String>,
) -> Result<Clip, EngineError> {
    if too_deep(html) {
        return Err(refused("This page is too deeply nested to read."));
    }
    let unreadable = || refused("The page could not be read.");
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(STACK)
            .spawn_scoped(scope, || {
                convert(html, address, whole_page, captured, local)
            })
            .map_err(|_| unreadable())?
            .join()
            .map_err(|_| unreadable())?
    })
}

/// The HTML of an email as Markdown. `local` holds the pictures sent with it,
/// by their `cid:` address. None if it cannot be read.
pub(crate) fn from_mail(html: &str, local: &HashMap<String, String>) -> Option<String> {
    if too_deep(html) {
        return None;
    }
    // Relative addresses lead nowhere in an email, so they are dropped.
    let base = Url::parse("about:blank").ok()?;
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(STACK)
            .spawn_scoped(scope, || markdown(html, &base, local, &mut Vec::new()))
            .ok()?
            .join()
            .ok()?
            .ok()
    })
}

/// A front matter line, or nothing if there is no value.
pub(crate) fn property(key: &str, value: &str) -> String {
    let value = one_line(value);
    if value.is_empty() {
        return value;
    }
    // Single quotes: YAML and `properties` both read any one line back.
    format!("{key}: '{}'\n", value.replace('\'', "''"))
}

fn convert(
    html: &str,
    address: &str,
    whole_page: bool,
    captured: &str,
    local: &HashMap<String, String>,
) -> Result<Clip, EngineError> {
    let base = Url::parse(address).map_err(|_| refused("This is not a web address."))?;
    let mut reader = Readability::new(html, Some(base.as_str()), None)
        .map_err(|_| refused("This is not a web address."))?;
    // Read before `parse`, which takes the page apart.
    let about = reader.get_article_metadata(reader.parse_json_ld());
    let mut title = about.title;
    let mut body = String::new();
    let mut pictures = Vec::new();
    if !whole_page && let Ok(article) = reader.parse() {
        body = markdown(&article.content, &base, local, &mut pictures)?;
        title = article.title;
    }
    if body.is_empty() {
        pictures.clear();
        body = markdown(html, &base, local, &mut pictures)?;
    }
    if body.is_empty() {
        return Err(refused("There is nothing to clip on this page."));
    }

    let mut text = String::from("---\n");
    for (key, value) in [
        ("source", Some(base.as_str())),
        ("author", about.byline.as_deref()),
        ("published", about.published_time.as_deref()),
        ("captured", Some(captured)),
    ] {
        text += &property(key, value.unwrap_or_default());
    }
    text += &format!("---\n\n{body}\n");

    let mut title = one_line(&title);
    if title.is_empty() {
        title = base.host_str().unwrap_or("Web page").to_owned();
    }
    Ok(Clip {
        title,
        text,
        pictures,
    })
}

/// A free-to-try file name for a clipped page; `number` counts the tries.
pub fn file_name(title: &str, number: u32) -> String {
    let safe: String = title
        .chars()
        // The last four would break a `[[link]]` to the note.
        .map(|c| {
            if "<>:\"/\\|?*[]#^".contains(c) {
                ' '
            } else {
                c
            }
        })
        .collect();
    let short: String = one_line(&safe).chars().take(100).collect();
    let mut name = short.trim_matches(['.', ' ']);
    if check_name(name).is_err() {
        name = "Web page";
    }
    match number {
        1 => format!("{name}.md"),
        _ => format!("{name} {number}.md"),
    }
}

/// The date on this computer, as `2026-12-24`.
pub fn today() -> String {
    // SAFETY: takes no input and fills a plain struct.
    let now = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    format!("{:04}-{:02}-{:02}", now.wYear, now.wMonth, now.wDay)
}

/// Links and pictures become full web addresses; any other target is dropped.
fn markdown(
    html: &str,
    base: &Url,
    local: &HashMap<String, String>,
    pictures: &mut Vec<String>,
) -> Result<String, EngineError> {
    let page = Document::from(html);
    let base = page
        .select("base[href]")
        .attr("href")
        .and_then(|href| base.join(&href).ok())
        .unwrap_or_else(|| base.clone());
    for link in page.select("a[href]").nodes() {
        let target = link.attr("href").and_then(|href| base.join(&href).ok());
        match target.filter(|url| matches!(url.scheme(), "http" | "https" | "mailto")) {
            Some(url) => link.set_attr("href", url.as_str()),
            None => link.remove_attr("href"),
        }
    }
    for picture in page.select("img").nodes() {
        // A page that loads pictures late keeps the address in `data-src`.
        let address = ["src", "data-src"].iter().find_map(|name| {
            let url = base.join(&picture.attr(name)?).ok()?;
            matches!(url.scheme(), "http" | "https" | "cid").then_some(url)
        });
        match address {
            Some(url) => match local.get(url.as_str()) {
                Some(kept) => picture.set_attr("src", kept),
                // A picture that was not sent along cannot be shown.
                None if url.scheme() == "cid" => picture.remove_from_parent(),
                None => {
                    picture.set_attr("src", url.as_str());
                    if !pictures.iter().any(|other| other == url.as_str()) {
                        pictures.push(url.into());
                    }
                }
            },
            None => picture.remove_from_parent(),
        }
    }
    HtmlToMarkdown::builder()
        .skip_tags(vec![
            "head", "script", "style", "noscript", "template", "iframe", "svg",
        ])
        .build()
        .convert(page.html().as_ref())
        .map(|text| text.trim().to_owned())
        .map_err(|_| refused("The page could not be read."))
}

/// Whether more than `MOST_DEPTH` elements are open at once. Reads the tags
/// only, so it errs on the side of counting too many.
fn too_deep(html: &str) -> bool {
    // Never open for long: they have no end tag, or the next one closes them.
    const FLAT: [&str; 26] = [
        "area", "base", "br", "col", "embed", "hr", "img", "input", "keygen", "link", "meta",
        "source", "track", "wbr", "param", "p", "li", "dt", "dd", "option", "tr", "td", "th",
        "tbody", "thead", "tfoot",
    ];
    let lower = html.to_ascii_lowercase();
    let mut rest = lower.as_str();
    let mut open: Vec<&str> = Vec::new();
    while let Some(at) = rest.find('<') {
        rest = &rest[at + 1..];
        if let Some(comment) = rest.strip_prefix("!--") {
            rest = comment.find("-->").map_or("", |end| &comment[end + 3..]);
            continue;
        }
        let closing = rest.starts_with('/');
        let tag = &rest[usize::from(closing)..];
        if !tag.starts_with(|c: char| c.is_ascii_alphabetic()) {
            continue;
        }
        let end = tag
            .find(|c: char| c.is_ascii_whitespace() || c == '/' || c == '>')
            .unwrap_or(tag.len());
        let name = &tag[..end];
        // A `>` inside quotes does not end the tag.
        let mut quote = None;
        let close = tag[end..].find(|c: char| {
            match quote {
                Some(q) if c == q => quote = None,
                Some(_) => {}
                None if c == '"' || c == '\'' => quote = Some(c),
                None => return c == '>',
            }
            false
        });
        rest = close.map_or("", |close| &tag[end + close + 1..]);
        if closing {
            if let Some(found) = open.iter().rposition(|other| *other == name) {
                open.truncate(found);
            }
        } else if matches!(name, "script" | "style" | "textarea" | "title") {
            // Nothing inside these is a tag.
            rest = rest
                .find(&format!("</{name}"))
                .map_or("", |end| &rest[end..]);
        } else if !FLAT.contains(&name) {
            open.push(name);
            if open.len() > MOST_DEPTH {
                return true;
            }
        }
    }
    false
}

fn one_line(value: &str) -> String {
    let words: Vec<&str> = value
        .split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|word| !word.is_empty())
        .collect();
    words.join(" ").chars().take(MOST_VALUE).collect()
}

fn refused(message: &str) -> EngineError {
    EngineError::Other {
        message: message.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::properties;

    const ADDRESS: &str = "https://example.org/blog/post.html";

    fn try_note(html: &str, whole_page: bool) -> Result<Clip, EngineError> {
        note(html, ADDRESS, whole_page, "2026-12-24", &HashMap::new())
    }

    fn clip(html: &str, whole_page: bool) -> Clip {
        try_note(html, whole_page).unwrap()
    }

    fn property(text: &str, key: &str) -> Option<String> {
        properties::read(text)
            .into_iter()
            .find(|(found, _)| found == key)
            .and_then(|(_, value)| value)
    }

    fn article() -> String {
        let paragraph = "<p>The heron stands in the shallow water and waits, \
            patient and still, until a fish comes close enough to take.</p>";
        format!(
            r#"<html><head><title>Watching herons</title>
            <meta name="author" content="Ada Field">
            <meta property="article:published_time" content="2026-03-05">
            </head><body>
            <nav><ul><li><a href="/">Home</a></li><li><a href="/shop">Shop now</a></li></ul></nav>
            <div class="ad-banner">Buy our binoculars today</div>
            <article><h1>Watching herons</h1>{}
            <p>Read <a href="../birds/heron.html">the field guide</a>.</p>
            <img src="/pictures/heron.jpg" alt="A heron"></article>
            <aside class="sidebar">Subscribe to our newsletter</aside>
            <footer>Copyright notice and cookie settings</footer></body></html>"#,
            paragraph.repeat(8)
        )
    }

    #[test]
    fn an_article_comes_without_menus_and_ads() {
        let clip = clip(&article(), false);
        assert_eq!(clip.title, "Watching herons");
        assert!(clip.text.contains("The heron stands in the shallow water"));
        for noise in ["Shop now", "binoculars", "newsletter", "cookie"] {
            assert!(!clip.text.contains(noise), "{noise}: {}", clip.text);
        }
    }

    #[test]
    fn says_where_the_note_came_from() {
        let text = clip(&article(), false).text;
        assert_eq!(property(&text, "source").as_deref(), Some(ADDRESS));
        assert_eq!(property(&text, "author").as_deref(), Some("Ada Field"));
        assert_eq!(property(&text, "published").as_deref(), Some("2026-03-05"));
        assert_eq!(property(&text, "captured").as_deref(), Some("2026-12-24"));
    }

    #[test]
    fn links_and_pictures_keep_working_away_from_the_page() {
        for whole_page in [false, true] {
            let text = clip(&article(), whole_page).text;
            assert!(
                text.contains("(https://example.org/birds/heron.html)"),
                "{text}"
            );
            assert!(
                text.contains("(https://example.org/pictures/heron.jpg)"),
                "{text}"
            );
        }
    }

    #[test]
    fn lists_the_pictures_and_points_to_the_ones_kept() {
        let web = "https://example.org/pictures/heron.jpg";
        assert_eq!(clip(&article(), false).pictures, [web]);
        let local = HashMap::from([(web.to_owned(), "attachments/heron.jpg".to_owned())]);
        let kept = note(&article(), ADDRESS, false, "2026-12-24", &local).unwrap();
        assert!(
            kept.text.contains("](attachments/heron.jpg)"),
            "{}",
            kept.text
        );
        assert!(kept.pictures.is_empty());
    }

    #[test]
    fn a_title_becomes_a_safe_file_name() {
        assert_eq!(file_name("Herons: a [guide] #1?", 1), "Herons a guide 1.md");
        assert_eq!(file_name("..\\..\\up", 2), "up 2.md");
        for empty in ["", "...", "CON", "///"] {
            assert_eq!(file_name(empty, 1), "Web page.md", "{empty}");
        }
        assert!(file_name(&"a".repeat(400), 1).len() <= 103);
        assert_eq!(today().len(), 10);
    }

    #[test]
    fn whole_page_keeps_the_menus() {
        let text = clip(&article(), true).text;
        assert!(text.contains("Shop now") && text.contains("cookie settings"));
    }

    #[test]
    fn a_page_with_no_article_comes_whole() {
        let html = r#"<html><head><title>Links</title></head><body>
            <ul><li><a href="/a">Alpha</a></li><li><a href="/b">Beta</a></li></ul></body></html>"#;
        let text = clip(html, false).text;
        assert!(text.contains("Alpha") && text.contains("Beta"), "{text}");
    }

    #[test]
    fn unknown_values_are_left_out() {
        let text = clip("<p>Just a line.</p>", false).text;
        assert_eq!(property(&text, "author"), None);
        assert_eq!(property(&text, "published"), None);
        assert!(
            !text.contains("author") && !text.contains("published"),
            "{text}"
        );
    }

    #[test]
    fn scripts_and_written_html_never_reach_the_note() {
        let html = r#"<html><head><style>body { color: red }</style></head><body>
            <script>steal()</script><noscript>turn on scripts</noscript>
            <p onclick="steal()">Type &lt;script&gt;steal()&lt;/script&gt; here.</p>
            <a href="javascript:steal()">press me</a>
            <a href=" JaVaScRiPt:steal()">or me</a>
            <img src="data:image/png;base64,AAAA" alt="inline">
            <iframe src="https://example.org/frame">framed</iframe></body></html>"#;
        for whole_page in [false, true] {
            let text = clip(html, whole_page).text;
            assert!(!text.to_lowercase().contains("javascript:"), "{text}");
            assert!(
                !text.contains("color: red") && !text.contains("onclick"),
                "{text}"
            );
            assert!(!text.contains("data:image"), "{text}");
            // A written tag stays only as escaped text.
            assert_eq!(
                text.matches("<script").count(),
                text.matches("\\<script").count(),
                "{text}"
            );
        }
    }

    #[test]
    fn a_title_or_author_cannot_break_the_front_matter() {
        let html = "<html><head><title>x</title>\
            <meta name=\"author\" content=\"O'Neil &quot;Q&quot;&#10;---&#10;tags: [owned]\">\
            </head><body><p>Body.</p></body></html>";
        let text = clip(html, true).text;
        assert_eq!(
            property(&text, "author").as_deref(),
            Some("O'Neil \"Q\" --- tags: [owned]")
        );
        assert_eq!(property(&text, "tags"), None);
        assert_eq!(property(&text, "captured").as_deref(), Some("2026-12-24"));
    }

    #[test]
    fn an_empty_page_is_no_note() {
        let html = "<html><body><script>build()</script></body></html>";
        assert!(try_note(html, false).is_err());
    }

    #[test]
    fn a_page_nested_too_deeply_is_refused_quickly() {
        let nested = |tag: &str, deep: usize| {
            let close = format!("</{tag}>");
            format!(
                "{}deep{}",
                format!("<{tag}>").repeat(deep),
                close.repeat(deep)
            )
        };
        for whole_page in [false, true] {
            assert!(try_note(&nested("div", 100_000), whole_page).is_err());
            assert!(
                clip(&nested("div", MOST_DEPTH - 8), whole_page)
                    .text
                    .contains("deep")
            );
        }
        // End tags that close nothing, or sit in a quote or comment, do not count.
        for trick in ["<div></span>", "<div title='</div>'>", "<div><!--</div>-->"] {
            assert!(too_deep(&trick.repeat(MOST_DEPTH + 1)), "{trick}");
        }
        assert!(!too_deep(&"<p>a<br><img src=x></p><li>b".repeat(2000)));
        assert!(!too_deep(&"<script>w('<div>')</script>".repeat(2000)));
    }
}
