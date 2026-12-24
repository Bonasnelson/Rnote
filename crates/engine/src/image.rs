//! Pictures: what kind a file's bytes are, and reading those a page shows.

use std::fs;

use base64::{Engine as _, engine::general_purpose::STANDARD};

use crate::folder::{Folder, is_online_only};

/// The most bytes of one picture, and of all the pictures of one page.
const MOST_ONE: u64 = 10 * 1024 * 1024;
const MOST_ALL: u64 = 30 * 1024 * 1024;

/// The pictures of one page, read from the notes folder as they are met.
pub(crate) struct Pictures<'a> {
    folder: &'a Folder,
    /// The note that is being shown.
    from: &'a str,
    left: u64,
}

impl<'a> Pictures<'a> {
    pub fn new(folder: &'a Folder, from: &'a str) -> Self {
        Self {
            folder,
            from,
            left: MOST_ALL,
        }
    }

    /// The picture a note calls `address`, as a data address. None if it is not
    /// a picture inside the folder, or is over a limit.
    pub fn data(&mut self, address: &str) -> Option<String> {
        let address = decoded(address)?;
        let file = places(self.from, &address)
            .into_iter()
            .filter_map(|place| self.folder.file_path(&place).ok())
            .find(|file| file.is_file())?;
        // A file kept only in the cloud is not fetched for a preview.
        let metadata = fs::metadata(&file).ok()?;
        if is_online_only(&metadata) || metadata.len() > MOST_ONE.min(self.left) {
            return None;
        }
        let bytes = fs::read(&file).ok()?;
        let (mime, _) = kind(&bytes)?;
        self.left = self.left.checked_sub(bytes.len() as u64)?;
        Some(format!("data:{mime};base64,{}", STANDARD.encode(bytes)))
    }
}

/// The type and usual extension of a picture, from its own first bytes.
pub(crate) fn kind(bytes: &[u8]) -> Option<(&'static str, &'static str)> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(("image/png", "png"))
    } else if bytes.starts_with(b"\xff\xd8\xff") {
        Some(("image/jpeg", "jpg"))
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some(("image/gif", "gif"))
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        Some(("image/webp", "webp"))
    } else {
        None
    }
}

/// `%20` and the like as the characters they stand for.
fn decoded(address: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(address.len());
    let mut rest = address.as_bytes();
    while let [byte, after @ ..] = rest {
        let escape = after
            .get(..2)
            .filter(|_| *byte == b'%')
            .and_then(|hex| std::str::from_utf8(hex).ok())
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match escape {
            Some(value) => {
                bytes.push(value);
                rest = &after[2..];
            }
            None => {
                bytes.push(*byte);
                rest = after;
            }
        }
    }
    String::from_utf8(bytes).ok()
}

/// Where in the folder `address`, written in the note at `from`, may be: from
/// the note's folder, from the top, then among the attachments.
fn places(from: &str, address: &str) -> Vec<String> {
    let folder = from.rsplit_once('/').map_or("", |(folder, _)| folder);
    let (folder, address) = match address.strip_prefix('/') {
        Some(from_top) => ("", from_top),
        None => (folder, address),
    };
    [
        joined(folder, address),
        joined("", address),
        joined("attachments", address),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// `address` below `folder`, with `.` and `..` worked out. None if it climbs
/// above the top.
fn joined(folder: &str, address: &str) -> Option<String> {
    let mut parts: Vec<&str> = folder.split('/').filter(|p| !p.is_empty()).collect();
    for part in address.split('/') {
        match part {
            "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_dir::TestDir;
    use std::fs;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";
    const PNG_DATA: &str = "data:image/png;base64,iVBORw0KGgo=";

    fn folder(name: &str) -> (TestDir, Folder) {
        let dir = TestDir::new(&format!("image-{name}"));
        for (path, bytes) in [
            ("work/near.png", PNG),
            ("work/my pic.png", PNG),
            ("top.jpg", b"\xff\xd8\xff\xe0".as_slice()),
            ("attachments/pasted.gif", b"GIF89a"),
            ("work/web.webp", b"RIFF\0\0\0\0WEBP"),
            ("work/fake.png", b"<svg></svg>"),
            (".secret/x.png", PNG),
        ] {
            dir.write(path, "");
            fs::write(dir.0.join(path), bytes).unwrap();
        }
        let folder = Folder::open(&dir.0).unwrap();
        (dir, folder)
    }

    #[test]
    fn a_picture_is_found_beside_the_note_from_the_top_or_among_the_attachments() {
        let (_dir, folder) = folder("found");
        let mut pictures = Pictures::new(&folder, "work/a.md");
        for (address, data) in [
            ("near.png", PNG_DATA),
            ("./near.png", PNG_DATA),
            ("my%20pic.png", PNG_DATA),
            ("my pic.png", PNG_DATA),
            ("/work/near.png", PNG_DATA),
            ("work/near.png", PNG_DATA),
            ("../top.jpg", "data:image/jpeg;base64,/9j/4A=="),
            ("top.jpg", "data:image/jpeg;base64,/9j/4A=="),
            ("pasted.gif", "data:image/gif;base64,R0lGODlh"),
            ("web.webp", "data:image/webp;base64,UklGRgAAAABXRUJQ"),
        ] {
            assert_eq!(pictures.data(address).as_deref(), Some(data), "{address}");
        }
    }

    #[test]
    fn only_a_picture_inside_the_folder_is_read() {
        let (dir, folder) = folder("refused");
        let outside = TestDir::new("image-refused-outside");
        fs::write(outside.0.join("x.png"), PNG).unwrap();
        let above = format!(
            "../../{}/x.png",
            outside.0.file_name().unwrap().to_str().unwrap()
        );
        let big = dir.0.join("work/big.png");
        fs::write(&big, PNG).unwrap();
        let big = fs::OpenOptions::new().write(true).open(big).unwrap();
        big.set_len(10 * 1024 * 1024 + 1).unwrap();

        let mut pictures = Pictures::new(&folder, "work/a.md");
        let full = outside.0.join("x.png");
        for address in [
            above.as_str(),
            full.to_str().unwrap(),
            "fake.png",
            "big.png",
            "missing.png",
            "/.secret/x.png",
            "%2e%2e/%2e%2e/x.png",
            "..\\..\\x.png",
            "",
        ] {
            assert_eq!(pictures.data(address), None, "{address}");
        }
    }

    #[test]
    fn the_pictures_of_one_page_share_a_limit() {
        let (_dir, folder) = folder("limit");
        let mut pictures = Pictures::new(&folder, "work/a.md");
        pictures.left = 15;
        assert!(pictures.data("near.png").is_some());
        assert_eq!(pictures.data("near.png"), None);
    }
}
