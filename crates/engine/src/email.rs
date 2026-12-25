//! An email saved as an `.eml` file, turned into a note. What was sent with it
//! becomes files among the attachments.

use std::{collections::HashMap, fs, path::Path};

use mail_parser::{Mailbox, MessageParser, MessagePart, PartKind};

use crate::{clip, contract::EngineError, folder::Folder, media};

/// An email larger than this is not read.
const MOST_MAIL: u64 = 50 << 20;
const MOST_FILES: usize = 100;

/// The note an email becomes.
#[derive(Debug)]
pub struct Mail {
    pub title: String,
    pub text: String,
}

/// Reads the email at `source` and keeps its attachments in the folder at
/// `root`. `captured` is today's date.
pub fn import(root: &Path, source: &Path, captured: &str) -> Result<Mail, EngineError> {
    let eml = source
        .extension()
        .is_some_and(|end| end.eq_ignore_ascii_case("eml"));
    if !eml {
        return Err(refused("Only .eml email files can be imported."));
    }
    if fs::metadata(source).map_err(crate::folder::io_error)?.len() > MOST_MAIL {
        return Err(refused("An email can be at most 50 MB."));
    }
    let raw = fs::read(source).map_err(crate::folder::io_error)?;
    let message = MessageParser::new()
        .parse(&raw)
        .ok_or_else(|| refused("This is not an email file."))?;
    let from = message.from().map(people);
    let to = message.to().map(people);
    let date = message.date().map(|date| date.to_rfc3339());
    let subject = message.subject().map(str::to_owned);
    if from.is_none() && to.is_none() && date.is_none() && subject.is_none() {
        return Err(refused("This is not an email file."));
    }

    let folder = Folder::open(root)?;
    let mut inside = HashMap::new();
    let mut files = Vec::new();
    for part in message.attachments().take(MOST_FILES) {
        let (name, path) = keep(&folder, &part)?;
        if let Some(id) = part.content_id() {
            inside.insert(format!("cid:{id}"), path.clone());
        }
        files.push((name, path));
    }

    let html: String = message
        .html_body()
        .filter(|part| matches!(part.kind(), PartKind::Html))
        .filter_map(|part| part.text())
        .collect();
    let body = clip::from_mail(&html, &inside)
        .filter(|body| !body.is_empty())
        .unwrap_or_else(|| {
            let text: String = message.text_bodies().collect();
            text.replace("\r\n", "\n").trim().to_owned()
        });

    let mut text = String::from("---\n");
    for (key, value) in [
        ("from", from.as_deref()),
        ("to", to.as_deref()),
        ("date", date.as_deref()),
        ("captured", Some(captured)),
    ] {
        text += &clip::property(key, value.unwrap_or_default());
    }
    text += &format!("---\n\n{body}\n");
    // A picture shown in the body needs no second mention.
    files.retain(|(_, path)| !body.contains(&format!("]({path})")));
    if !files.is_empty() {
        text += "\n## Attachments\n\n";
        for (name, path) in files {
            text += &format!("- [{name}]({path})\n");
        }
    }
    Ok(Mail {
        title: subject.unwrap_or_else(|| "Email".to_owned()),
        text,
    })
}

fn refused(message: &str) -> EngineError {
    EngineError::Other {
        message: message.to_owned(),
    }
}

/// `Name <address>`, separated by commas.
fn people(list: mail_parser::AddressList) -> String {
    let one = |person: Mailbox| match (person.name(), person.address()) {
        (Some(name), Some(address)) => format!("{name} <{address}>"),
        (name, address) => address.or(name).unwrap_or_default().to_owned(),
    };
    list.mailboxes().map(one).collect::<Vec<_>>().join(", ")
}

/// Writes one attachment. Returns the name it shows under and its path.
fn keep(folder: &Folder, part: &MessagePart) -> Result<(String, String), EngineError> {
    // The sender chose the name. None of these may reach the disk or a link:
    // a colon would even write a hidden stream of another file.
    let name = part
        .attachment_name()
        .unwrap_or("attachment")
        .trim_start_matches(['.', '/', '\\'])
        .replace(['<', '>', ':', '"', '/', '\\', '|', '?', '*'], "-");
    let path = media::keep_new(folder, Path::new(&name), &mut &part.decoded()[..])?;
    // Windows then asks before it runs such a file. A drive without streams
    // cannot take the mark, which is no reason to fail.
    let mark = format!("{}:Zone.Identifier", folder.file_path(&path)?.display());
    let _ = fs::write(mark, "[ZoneTransfer]\r\nZoneId=3\r\n");
    let shown = path.trim_start_matches("attachments/").to_owned();
    Ok((shown, path))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_dir::TestDir;
    use std::fs;

    const MAIL: &str = concat!(
        "From: \"Ada O'Neil\" <ada@example.org>\r\n",
        "To: bo@example.org, Cy <cy@example.org>\r\n",
        "Subject: =?utf-8?q?Caf=C3=A9_plans?=\r\n",
        "Date: Tue, 22 Dec 2026 09:30:00 +0100\r\n",
        "MIME-Version: 1.0\r\n",
        "Content-Type: multipart/mixed; boundary=out\r\n\r\n",
        "--out\r\n",
        "Content-Type: multipart/related; boundary=in\r\n\r\n",
        "--in\r\n",
        "Content-Type: text/html; charset=utf-8\r\n\r\n",
        "<h1>Hello</h1><script>steal()</script><p onclick=\"x()\">See ",
        "<a href=\"javascript:x()\">this</a> and <a href=\"https://example.org/a\">that</a>.</p>",
        "<img src=\"cid:dot@mail\" alt=\"a dot\"><img src=\"https://example.org/t.gif\">\r\n",
        "--in\r\n",
        "Content-Type: image/png\r\n",
        "Content-ID: <dot@mail>\r\n",
        "Content-Disposition: inline; filename=dot.png\r\n",
        "Content-Transfer-Encoding: base64\r\n\r\n",
        "iVBORw0KGgo=\r\n",
        "--in--\r\n",
        "--out\r\n",
        "Content-Type: text/plain\r\n",
        "Content-Disposition: attachment; filename=\"../../run me.txt:hidden\"\r\n\r\n",
        "inside\r\n",
        "--out--\r\n",
    );

    fn imported(name: &str, mail: &str) -> (TestDir, Result<Mail, EngineError>) {
        let dir = TestDir::new(&format!("email-{name}"));
        dir.write("in/one.eml", mail);
        let mail = import(&dir.0, &dir.0.join("in/one.eml"), "2026-12-24");
        (dir, mail)
    }

    #[test]
    fn an_email_becomes_a_note_with_its_files() {
        let (dir, mail) = imported("full", MAIL);
        let mail = mail.unwrap();
        assert_eq!(mail.title, "Café plans");
        let head = concat!(
            "---\n",
            "from: 'Ada O''Neil <ada@example.org>'\n",
            "to: 'bo@example.org, Cy <cy@example.org>'\n",
            "date: '2026-12-22T09:30:00+01:00'\n",
            "captured: '2026-12-24'\n",
            "---\n\n",
        );
        assert!(mail.text.starts_with(head), "{}", mail.text);
        for part in [
            "# Hello",
            "[that](https://example.org/a)",
            "![a dot](attachments/dot.png)",
            "![](https://example.org/t.gif)",
            "## Attachments\n\n- [run-me.txt-hidden](attachments/run-me.txt-hidden)\n",
        ] {
            assert!(mail.text.contains(part), "{part} is not in {}", mail.text);
        }
        for never in ["steal", "onclick", "javascript", "cid:", "[dot.png]"] {
            assert!(!mail.text.contains(never), "{never} is in {}", mail.text);
        }
        let kept = dir.0.join("attachments/run-me.txt-hidden");
        assert_eq!(fs::read_to_string(&kept).unwrap(), "inside");
        // Windows is told that the file came from outside.
        let mark = fs::read_to_string(format!("{}:Zone.Identifier", kept.display())).unwrap();
        assert!(mark.contains("ZoneId=3"), "{mark}");
    }

    #[test]
    fn a_plain_email_keeps_its_text() {
        let (_dir, mail) = imported("plain", "Subject: Hi\r\n\r\nLine one\r\nLine two\r\n");
        let mail = mail.unwrap();
        assert_eq!(mail.title, "Hi");
        assert_eq!(
            mail.text,
            "---\ncaptured: '2026-12-24'\n---\n\nLine one\nLine two\n"
        );
    }

    #[test]
    fn a_file_that_is_no_email_is_refused() {
        let (dir, mail) = imported("none", "just some words\n");
        assert!(matches!(mail, Err(EngineError::Other { .. })), "{mail:?}");
        dir.write("in/two.txt", "Subject: Hi\r\n\r\nx");
        let other = import(&dir.0, &dir.0.join("in/two.txt"), "2026-12-24");
        assert!(matches!(other, Err(EngineError::Other { .. })), "{other:?}");
    }
}
