//! PDF, video and audio among a notebook's files: which they are, and bringing
//! them in. The app serves them to the preview; nothing else is served.

use std::{
    fs::{self, File, OpenOptions},
    io,
    path::Path,
};

use crate::{
    contract::EngineError,
    folder::{Folder, io_error, is_online_only},
    image,
    names::check_name,
};
use base64::{Engine as _, engine::general_purpose::STANDARD};

/// Where the app serves these files from.
const SERVER: &str = "http://rnotes-file.localhost/";
/// The most bytes of a recording or a marked PDF sent by the interface.
const MOST_SENT: usize = 100 << 20;

/// What a preview can show besides pictures.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Pdf,
    Video,
    Audio,
}

/// The kind and content type, by the file's extension.
pub fn kind(path: &str) -> Option<(Kind, &'static str)> {
    let extension = path.rsplit_once('.')?.1.to_ascii_lowercase();
    Some(match extension.as_str() {
        "pdf" => (Kind::Pdf, "application/pdf"),
        "mp4" | "m4v" => (Kind::Video, "video/mp4"),
        "webm" => (Kind::Video, "video/webm"),
        "ogv" => (Kind::Video, "video/ogg"),
        "mov" => (Kind::Video, "video/quicktime"),
        "mp3" => (Kind::Audio, "audio/mpeg"),
        "m4a" => (Kind::Audio, "audio/mp4"),
        "wav" => (Kind::Audio, "audio/wav"),
        "ogg" | "opus" => (Kind::Audio, "audio/ogg"),
        "flac" => (Kind::Audio, "audio/flac"),
        "weba" => (Kind::Audio, "audio/webm"),
        _ => return None,
    })
}

/// The extension a recording is kept under, from its own first bytes.
pub(crate) fn recording(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x1a\x45\xdf\xa3") {
        Some("weba")
    } else if bytes.starts_with(b"OggS") {
        Some("ogg")
    } else if bytes.get(4..8) == Some(b"ftyp") {
        Some("m4a")
    } else {
        None
    }
}

/// The place of a file of the folder, unless it is only in the cloud: showing
/// a note does not download it.
fn present(folder: &Folder, path: &str) -> Option<std::path::PathBuf> {
    let file = folder.file_path(path).ok()?;
    let metadata = fs::metadata(&file).ok()?;
    (metadata.is_file() && !is_online_only(&metadata)).then_some(file)
}

/// The preview's address of the file the note at `from` calls `written`.
pub(crate) fn address(folder: &Folder, from: &str, written: &str) -> Option<(Kind, String)> {
    let written = image::decoded(written)?;
    let (kind, _) = kind(&written)?;
    let path = image::places(from, &written)
        .into_iter()
        .find(|place| present(folder, place).is_some())?;
    let mut address = SERVER.to_owned();
    for byte in path.bytes() {
        match byte {
            b'/' | b'-' | b'.' | b'_' | b'~' => address.push(byte.into()),
            byte if byte.is_ascii_alphanumeric() => address.push(byte.into()),
            byte => address.push_str(&format!("%{byte:02X}")),
        }
    }
    Some((kind, address))
}

/// The file behind the path part of a preview's address.
pub(crate) fn file(folder: &Folder, url_path: &str) -> Option<(std::path::PathBuf, &'static str)> {
    let path = image::decoded(url_path.trim_start_matches('/'))?;
    let (_, mime) = kind(&path)?;
    Some((present(folder, &path)?, mime))
}

/// Keeps a recording, given as base64. Returns its path in the folder.
pub(crate) fn save_recording(folder: &Folder, data: &str) -> Result<String, EngineError> {
    let bytes = sent(data, "recording")?;
    let extension = recording(&bytes).ok_or_else(|| refused("This is not a sound recording."))?;
    image::keep(folder, &bytes, "recording", extension)
}

fn refused(message: &str) -> EngineError {
    EngineError::Other {
        message: message.to_owned(),
    }
}

/// The bytes behind the base64 the interface sent.
fn sent(data: &str, what: &str) -> Result<Vec<u8>, EngineError> {
    let too_large = || refused(&format!("A {what} can be at most 100 MB."));
    // Judged before decoding: base64 is a third longer than what it holds.
    if data.len() > MOST_SENT / 3 * 4 + 4 {
        return Err(too_large());
    }
    let bytes = STANDARD
        .decode(data)
        .map_err(|_| refused(&format!("The {what} could not be read.")))?;
    if bytes.len() > MOST_SENT {
        return Err(too_large());
    }
    Ok(bytes)
}

/// Keeps a PDF with highlights and comments, given as base64, beside the file it
/// was made from, which stays as it was. Returns the copy's path in the folder.
pub(crate) fn save_annotated(
    folder: &Folder,
    original: &str,
    data: &str,
) -> Result<String, EngineError> {
    if !matches!(kind(original), Some((Kind::Pdf, _))) || present(folder, original).is_none() {
        return Err(refused("Only a PDF of this folder can be annotated."));
    }
    let bytes = sent(data, "PDF")?;
    if !bytes.starts_with(b"%PDF-") {
        return Err(refused("This is not a PDF."));
    }
    let (stem, extension) = safe_name(Path::new(original));
    let stem = stem.strip_suffix("-annotated").unwrap_or(&stem);
    let beside = original.rfind('/').map_or("", |end| &original[..=end]);
    keep_as(
        folder,
        beside,
        &format!("{stem}-annotated"),
        &extension,
        &mut bytes.as_slice(),
    )
}

/// Copies the file at `source` into the attachments of the folder at `root`.
/// Returns its path there, which a link can use as it stands.
pub fn attach(root: &Path, source: &Path) -> Result<String, EngineError> {
    let folder = Folder::open(root)?;
    let mut from = File::open(source).map_err(io_error)?;
    if !from.metadata().map_err(io_error)?.is_file() {
        return Err(EngineError::Other {
            message: "Only files can be attached.".into(),
        });
    }
    keep_new(&folder, source, &mut from)
}

/// Writes all of `from` among the attachments, under a free name made from the
/// name of `source`.
pub(crate) fn keep_new(
    folder: &Folder,
    source: &Path,
    from: &mut dyn io::Read,
) -> Result<String, EngineError> {
    let (stem, extension) = safe_name(source);
    keep_as(folder, "attachments/", &stem, &extension, from)
}

/// Writes all of `from` as a new file in `place`, numbering the name until it is
/// free. Nothing is overwritten.
fn keep_as(
    folder: &Folder,
    place: &str,
    stem: &str,
    extension: &str,
    from: &mut dyn io::Read,
) -> Result<String, EngineError> {
    for number in 1..1000 {
        let name = match number {
            1 => format!("{place}{stem}{extension}"),
            _ => format!("{place}{stem}-{number}{extension}"),
        };
        // Refuses a link leading outside the folder.
        let file = folder.file_path(&name)?;
        if let Some(parent) = file.parent() {
            fs::create_dir_all(parent).map_err(io_error)?;
        }
        match OpenOptions::new().write(true).create_new(true).open(&file) {
            Ok(mut to) => {
                if let Err(error) = io::copy(from, &mut to) {
                    drop(to);
                    // Half a file is worse than none.
                    let _ = fs::remove_file(&file);
                    return Err(io_error(error));
                }
                return Ok(name);
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(io_error(error)),
        }
    }
    Err(EngineError::AlreadyExists)
}

/// The file's name without what would need escaping in a Markdown or wiki link.
fn safe_name(source: &Path) -> (String, String) {
    let clean = |part: Option<&std::ffi::OsStr>| {
        let text = part.map_or(String::new(), |part| part.to_string_lossy().into_owned());
        text.split(|c: char| c.is_whitespace() || c.is_control() || "<>()[]#^%?|\"".contains(c))
            .filter(|piece| !piece.is_empty())
            .collect::<Vec<_>>()
            .join("-")
    };
    let mut stem: String = clean(source.file_stem()).chars().take(80).collect();
    stem = stem.trim_matches(['.', '-']).to_owned();
    if check_name(&stem).is_err() {
        stem = "file".into();
    }
    let extension = clean(source.extension()).to_ascii_lowercase();
    let extension = match extension.as_str() {
        "" => String::new(),
        _ => format!(".{extension}"),
    };
    (stem, extension)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_dir::TestDir;

    #[test]
    fn knows_what_a_preview_can_show() {
        assert_eq!(kind("a/b.PDF"), Some((Kind::Pdf, "application/pdf")));
        assert_eq!(kind("talk.mp4").map(|k| k.0), Some(Kind::Video));
        assert_eq!(kind("note.weba").map(|k| k.0), Some(Kind::Audio));
        for other in ["a.html", "a.svg", "a.md", "a.exe", "pdf"] {
            assert_eq!(kind(other), None, "{other}");
        }
        assert_eq!(recording(b"\x1a\x45\xdf\xa3rest"), Some("weba"));
        assert_eq!(recording(b"<html>"), None);
    }

    #[test]
    fn only_media_of_the_folder_has_an_address_and_is_served() {
        let dir = TestDir::new("served");
        dir.write("notes/work/a talk.mp4", "data");
        dir.write("notes/page.html", "<p>");
        dir.write("secret.pdf", "%PDF");
        let folder = Folder::open(&dir.0.join("notes")).unwrap();
        let (found, address) = address(&folder, "work/x.md", "a%20talk.mp4").unwrap();
        assert_eq!(found, Kind::Video);
        assert_eq!(address, "http://rnotes-file.localhost/work/a%20talk.mp4");
        let served = file(&folder, "/work/a%20talk.mp4").unwrap();
        assert_eq!(
            (fs::read(served.0).unwrap(), served.1),
            (b"data".to_vec(), "video/mp4")
        );
        for path in [
            "/../secret.pdf",
            "/%2e%2e/secret.pdf",
            "/page.html",
            "/gone.pdf",
            "/work",
        ] {
            assert!(file(&folder, path).is_none(), "{path}");
        }
        assert!(super::address(&folder, "x.md", "../secret.pdf").is_none());
    }

    #[test]
    fn a_recording_is_kept_only_when_it_is_sound() {
        let dir = TestDir::new("recorded");
        let folder = Folder::open(&dir.0).unwrap();
        let sound = STANDARD.encode(b"\x1a\x45\xdf\xa3sound");
        let path = save_recording(&folder, &sound).unwrap();
        assert!(path.starts_with("attachments/recording-") && path.ends_with(".weba"));
        assert!(save_recording(&folder, &STANDARD.encode(b"<html>")).is_err());
        assert!(save_recording(&folder, "not base64!").is_err());
    }

    #[test]
    fn an_annotated_pdf_is_a_new_file_beside_its_original() {
        let dir = TestDir::new("annotated");
        dir.write("work/a talk.pdf", "%PDF-1.7 original");
        dir.write("page.html", "<p>");
        let folder = Folder::open(&dir.0).unwrap();
        let marked = STANDARD.encode(b"%PDF-1.7 marked");
        let first = save_annotated(&folder, "work/a talk.pdf", &marked).unwrap();
        assert_eq!(first, "work/a-talk-annotated.pdf");
        let second = save_annotated(&folder, &first, &marked).unwrap();
        assert_eq!(second, "work/a-talk-annotated-2.pdf");
        assert_eq!(fs::read(dir.0.join(&first)).unwrap(), b"%PDF-1.7 marked");
        assert_eq!(
            fs::read(dir.0.join("work/a talk.pdf")).unwrap(),
            b"%PDF-1.7 original"
        );
        for original in ["gone.pdf", "page.html", "../secret.pdf"] {
            assert!(
                save_annotated(&folder, original, &marked).is_err(),
                "{original}"
            );
        }
        let other = STANDARD.encode(b"<html>");
        assert!(save_annotated(&folder, "work/a talk.pdf", &other).is_err());
    }

    #[test]
    fn an_attached_file_gets_a_link_safe_free_name() {
        let dir = TestDir::new("media");
        let notes = dir.0.join("notes");
        fs::create_dir_all(&notes).unwrap();
        let source = dir.0.join("My talk (final) #2.MP4");
        fs::write(&source, b"data").unwrap();
        let first = attach(&notes, &source).unwrap();
        let second = attach(&notes, &source).unwrap();
        assert_eq!(first, "attachments/My-talk-final-2.mp4");
        assert_eq!(second, "attachments/My-talk-final-2-2.mp4");
        assert_eq!(fs::read(notes.join(&second)).unwrap(), b"data");
        assert!(attach(&notes, &dir.0.join("gone.pdf")).is_err());
        assert!(attach(&notes, &dir.0).is_err());
        assert_eq!(fs::read_dir(notes.join("attachments")).unwrap().count(), 2);
    }
}
