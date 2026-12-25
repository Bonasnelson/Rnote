//! Pictures: what kind a file's bytes are, and reading those a page shows.

use std::{
    fs, io,
    time::{SystemTime, UNIX_EPOCH},
};

use base64::{Engine as _, engine::general_purpose::STANDARD};

use crate::{
    contract::EngineError,
    folder::{Folder, io_error, is_online_only},
    write,
};

/// The most bytes of one picture, and of all the pictures of one page.
const MOST_ONE: u64 = 10 * 1024 * 1024;
const MOST_ALL: u64 = 30 * 1024 * 1024;
/// A larger pasted picture would be kept but never shown on a page.
const MOST_PASTED: usize = MOST_ONE as usize;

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
        // A drawing is shown as a picture, where its scripts could not run.
        let svg = file
            .extension()
            .is_some_and(|end| end.eq_ignore_ascii_case("svg"));
        let mime = kind(&bytes)
            .map(|(mime, _)| mime)
            .or(svg.then_some("image/svg+xml"))?;
        self.left = self.left.checked_sub(bytes.len() as u64)?;
        Some(format!("data:{mime};base64,{}", STANDARD.encode(bytes)))
    }
}

/// Keeps a pasted picture, given as base64, among the attachments. Returns its
/// path in the folder.
pub(crate) fn save(folder: &Folder, data: &str) -> Result<String, EngineError> {
    let refused = |message: &str| EngineError::Other {
        message: message.to_owned(),
    };
    let too_large = "A pasted picture can be at most 10 MB.";
    // Judged before decoding: base64 is a third longer than what it holds.
    if data.len() > MOST_PASTED / 3 * 4 + 4 {
        return Err(refused(too_large));
    }
    let bytes = STANDARD
        .decode(data)
        .map_err(|_| refused("The pasted picture could not be read."))?;
    if bytes.len() > MOST_PASTED {
        return Err(refused(too_large));
    }
    let (_, extension) =
        kind(&bytes).ok_or_else(|| refused("Only PNG, JPEG, GIF and WebP can be pasted."))?;
    keep(folder, &bytes, "pasted", extension)
}

/// Writes `bytes` among the attachments under a name made from the time.
pub(crate) fn keep(
    folder: &Folder,
    bytes: &[u8],
    prefix: &str,
    extension: &str,
) -> Result<String, EngineError> {
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis());
    let mut number = 1;
    loop {
        let name = match number {
            1 => format!("attachments/{prefix}-{time}.{extension}"),
            _ => format!("attachments/{prefix}-{time}-{number}.{extension}"),
        };
        // Refuses a link leading outside the folder.
        let file = folder.file_path(&name)?;
        if let Some(parent) = file.parent() {
            fs::create_dir_all(parent).map_err(io_error)?;
        }
        match write::create(&file, bytes) {
            Ok(()) => return Ok(name),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => number += 1,
            Err(error) => return Err(io_error(error)),
        }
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
pub(crate) fn decoded(address: &str) -> Option<String> {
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
pub(crate) fn places(from: &str, address: &str) -> Vec<String> {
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
    fn a_saved_drawing_is_shown() {
        let (_dir, folder) = folder("drawing");
        let path = keep(&folder, b"<svg/>", "drawing", "svg").unwrap();
        let shown = Pictures::new(&folder, "a.md").data(&path);
        assert_eq!(shown.as_deref(), Some("data:image/svg+xml;base64,PHN2Zy8+"));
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
    fn a_pasted_picture_is_kept_without_writing_over_another() {
        let dir = TestDir::new("image-paste");
        let folder = Folder::open(&dir.0).unwrap();
        for refused in ["PHN2Zz48L3N2Zz4=", "aGVsbG8=", "!!!", ""] {
            assert!(save(&folder, refused).is_err(), "{refused}");
        }
        let mut large = PNG.to_vec();
        large.resize(10 * 1024 * 1024 + 1, 0);
        assert!(save(&folder, &STANDARD.encode(large)).is_err());
        assert!(!dir.0.join("attachments").exists());

        let first = save(&folder, "iVBORw0KGgo=").unwrap();
        let second = save(&folder, "iVBORw0KGgo=").unwrap();
        let third = save(&folder, "/9j/4A==").unwrap();
        assert!(first.starts_with("attachments/pasted-") && first.ends_with(".png"));
        assert!(third.ends_with(".jpg"), "{third}");
        assert_ne!(first, second);
        assert_eq!(fs::read(dir.0.join(&first)).unwrap(), PNG);
        assert_eq!(fs::read(dir.0.join(&second)).unwrap(), PNG);
        assert_eq!(fs::read_dir(dir.0.join("attachments")).unwrap().count(), 3);
    }

    #[test]
    fn a_paste_never_leaves_the_folder() {
        let dir = TestDir::new("image-paste-junction");
        let outside = TestDir::new("image-paste-junction-outside");
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(dir.0.join("attachments"))
            .arg(&outside.0)
            .output()
            .unwrap();
        assert!(made.status.success());
        let folder = Folder::open(&dir.0).unwrap();
        assert!(matches!(
            save(&folder, "iVBORw0KGgo="),
            Err(EngineError::OutsideFolder)
        ));
        assert_eq!(fs::read_dir(&outside.0).unwrap().count(), 0);
        fs::remove_dir(dir.0.join("attachments")).unwrap();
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
