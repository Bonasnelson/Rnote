//! Reading and saving one note: encodings, line endings and its content version.

use crate::{
    contract::{EngineError, Note, NoteVersion, ReadOnlyReason, Saved},
    folder::{Folder, io_error},
    names::check_name,
    write,
};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

pub(crate) fn version(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[derive(Clone, Copy)]
enum Encoding {
    Utf8,
    Utf8Bom,
    Utf16Le,
    Utf16Be,
}

/// `None` if the bytes are not in an encoding that can be written back unchanged.
fn decode(bytes: &[u8]) -> Option<(Encoding, String)> {
    let utf16 = |rest: &[u8], unit: fn([u8; 2]) -> u16| {
        let (pairs, odd) = rest.as_chunks::<2>();
        let units: Vec<u16> = pairs.iter().map(|pair| unit(*pair)).collect();
        String::from_utf16(&units).ok().filter(|_| odd.is_empty())
    };
    let utf8 = |rest| std::str::from_utf8(rest).ok().map(str::to_owned);
    let (encoding, text) = match bytes {
        [0xFF, 0xFE, rest @ ..] => (Encoding::Utf16Le, utf16(rest, u16::from_le_bytes)?),
        [0xFE, 0xFF, rest @ ..] => (Encoding::Utf16Be, utf16(rest, u16::from_be_bytes)?),
        [0xEF, 0xBB, 0xBF, rest @ ..] => (Encoding::Utf8Bom, utf8(rest)?),
        _ => (Encoding::Utf8, utf8(bytes)?),
    };
    // A NUL means UTF-32, UTF-16 without a mark, or not text at all.
    (!text.contains('\0')).then_some((encoding, text))
}

fn encode(encoding: Encoding, text: &str) -> Vec<u8> {
    let utf16 = |mark: [u8; 2], unit: fn(u16) -> [u8; 2]| {
        mark.into_iter()
            .chain(text.encode_utf16().flat_map(unit))
            .collect()
    };
    match encoding {
        Encoding::Utf8 => text.into(),
        Encoding::Utf8Bom => [b"\xEF\xBB\xBF", text.as_bytes()].concat(),
        Encoding::Utf16Le => utf16([0xFF, 0xFE], u16::to_le_bytes),
        Encoding::Utf16Be => utf16([0xFE, 0xFF], u16::to_be_bytes),
    }
}

/// The lines, and the ending after each line but the last.
fn split_lines(mut text: &str) -> (Vec<&str>, Vec<&str>) {
    let (mut lines, mut endings) = (Vec::new(), Vec::new());
    while let Some(at) = text.find(['\r', '\n']) {
        let length = if text[at..].starts_with("\r\n") { 2 } else { 1 };
        lines.push(&text[..at]);
        endings.push(&text[at..at + length]);
        text = &text[at + length..];
    }
    lines.push(text);
    (lines, endings)
}

/// Text as the interface sees it, with `\n` line ends.
fn normalized(text: &str) -> String {
    split_lines(text).0.join("\n")
}

/// `new` with the line endings of `old`: lines before and after the edited
/// stretch keep their own, lines inside it get the most common one.
fn with_endings(old: &str, new: &str) -> String {
    let (old_lines, old_endings) = split_lines(old);
    let (new_lines, _) = split_lines(new);
    // The last of equals wins, so a tie or no ending at all gives "\n".
    let common = ["\r", "\r\n", "\n"]
        .into_iter()
        .max_by_key(|end| old_endings.iter().filter(|found| *found == end).count())
        .unwrap_or("\n");
    let before = old_lines
        .iter()
        .zip(&new_lines)
        .take_while(|(old, new)| old == new)
        .count();
    let after = old_lines
        .iter()
        .rev()
        .zip(new_lines.iter().rev())
        .take(old_lines.len().min(new_lines.len()) - before)
        .take_while(|(old, new)| old == new)
        .count();

    let mut text = String::new();
    for (index, line) in new_lines.iter().enumerate() {
        text.push_str(line);
        let from_end = new_lines.len() - index;
        if from_end == 1 {
            break;
        }
        let kept = if index < before {
            old_endings.get(index)
        } else if from_end <= after {
            old_endings.get(old_lines.len() - from_end)
        } else {
            None
        };
        text.push_str(kept.copied().unwrap_or(common));
    }
    text
}

fn is_read_only(file: &Path) -> Result<bool, EngineError> {
    Ok(fs::metadata(file)
        .map_err(io_error)?
        .permissions()
        .readonly())
}

fn read_bytes(file: &Path) -> Result<Vec<u8>, EngineError> {
    write::retry(|| fs::read(file)).map_err(io_error)
}

/// The path of the file `name` beside the note at `path`.
fn sibling(path: &str, name: &str) -> String {
    // A file outside the folder is called by its full Windows path.
    match path.rfind(['/', '\\']) {
        Some(at) => format!("{}{name}", &path[..=at]),
        None => name.to_owned(),
    }
}

pub fn read(folder: &Folder, path: &str) -> Result<Note, EngineError> {
    read_at(&folder.note_path(path)?, path)
}

/// Reads `file`, which the caller has checked, as the note the interface calls
/// `path`.
pub(crate) fn read_at(file: &Path, path: &str) -> Result<Note, EngineError> {
    let bytes = read_bytes(file)?;
    let (text, read_only) = match decode(&bytes) {
        Some((_, text)) => (
            text,
            is_read_only(file)?.then_some(ReadOnlyReason::Attribute),
        ),
        None => (
            String::from_utf8_lossy(&bytes).into_owned(),
            Some(ReadOnlyReason::Encoding),
        ),
    };
    Ok(Note {
        path: path.to_owned(),
        text: normalized(&text),
        version: version(&bytes),
        read_only,
    })
}

/// Saves over a note that still has `base_version`. Never creates one.
pub fn save(
    folder: &Folder,
    path: &str,
    text: &str,
    base_version: &str,
) -> Result<Saved, EngineError> {
    save_at(&folder.note_path(path)?, path, text, base_version)
}

/// `save` for a file the caller has checked.
pub(crate) fn save_at(
    file: &Path,
    path: &str,
    text: &str,
    base_version: &str,
) -> Result<Saved, EngineError> {
    let bytes = read_bytes(file)?;
    let current = version(&bytes);
    if current != base_version {
        return Err(EngineError::Conflict {
            version: current,
            their_copy: None,
        });
    }
    let read_only = is_read_only(file)?;
    let Some((encoding, old)) = decode(&bytes).filter(|_| !read_only) else {
        return Err(EngineError::ReadOnly);
    };
    let new = encode(encoding, &with_endings(&old, text));
    if new == bytes {
        return Ok(Saved { version: current });
    }
    let saved = version(&new);
    match write::replace(file, &new, &current).map_err(io_error)? {
        None => Ok(Saved { version: saved }),
        Some(name) => Err(EngineError::Conflict {
            version: saved,
            their_copy: Some(sibling(path, &name)),
        }),
    }
}

/// Holds the parts of a new path that do not exist yet to the name rules.
/// Names made elsewhere are left alone.
fn check_new(folder: &Folder, path: &str) -> Result<(), EngineError> {
    let parts: Vec<&str> = path.split('/').collect();
    // `note_path` refuses these.
    if parts.iter().any(|part| matches!(*part, "" | "." | "..")) {
        return Ok(());
    }
    let mut existing = folder.root().to_owned();
    for (index, part) in parts.iter().enumerate() {
        existing.push(part);
        if existing.symlink_metadata().is_ok() {
            continue;
        }
        let name = match part.rsplit_once('.') {
            Some((stem, extension))
                if index + 1 == parts.len() && extension.eq_ignore_ascii_case("md") =>
            {
                stem
            }
            _ => part,
        };
        check_name(name).map_err(|reason| EngineError::InvalidName { reason })?;
    }
    Ok(())
}

fn make_parent(file: &Path) -> Result<(), EngineError> {
    match file.parent() {
        Some(parent) => fs::create_dir_all(parent).map_err(io_error),
        None => Ok(()),
    }
}

/// Makes a new note, and its folders. Fails if the note exists.
pub fn create(folder: &Folder, path: &str, text: &str) -> Result<NoteVersion, EngineError> {
    check_new(folder, path)?;
    let file = folder.note_path(path)?;
    make_parent(&file)?;
    Ok(NoteVersion {
        path: path.to_owned(),
        version: create_at(&file, text)?,
    })
}

/// Makes a file the caller has checked, and returns its version. Fails if there
/// is one.
pub(crate) fn create_at(file: &Path, text: &str) -> Result<String, EngineError> {
    let bytes = normalized(text).into_bytes();
    write::create(file, &bytes).map_err(io_error)?;
    Ok(version(&bytes))
}

/// Writes `text` beside the note at `path`, under a name that is free.
pub fn save_copy(folder: &Folder, path: &str, text: &str) -> Result<NoteVersion, EngineError> {
    let file = folder.note_path(path)?;
    let bytes = normalized(text).into_bytes();
    make_parent(&file)?;
    let mut number = 1;
    loop {
        let name = write::numbered_name(&file, "my copy", number);
        let copy = file.with_file_name(&name);
        number += 1;
        if copy.symlink_metadata().is_ok() {
            continue;
        }
        match write::create(&copy, &bytes) {
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            result => result.map_err(io_error)?,
        }
        return Ok(NoteVersion {
            path: sibling(path, &name),
            version: version(&bytes),
        });
    }
}
