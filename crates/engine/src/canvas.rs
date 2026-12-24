//! Canvases: `*.canvas` files in the open JSON Canvas format, saved as written.

use std::{fs, io, path::Path, path::PathBuf};

use serde_json::Value;

use crate::{
    contract::{EngineError, Note, NoteVersion, Saved},
    folder::{Folder, io_error, is_hidden},
    names::check_name,
    note,
};

const EXTENSION: &str = ".canvas";
const MOST: usize = 5 * 1024 * 1024;
const EMPTY: &str = "{\"nodes\":[],\"edges\":[]}\n";

fn stem(name: &str) -> Option<&str> {
    let at = name.len().checked_sub(EXTENSION.len())?;
    let (stem, extension) = name.split_at_checked(at)?;
    extension.eq_ignore_ascii_case(EXTENSION).then_some(stem)
}

fn file(folder: &Folder, path: &str) -> Result<PathBuf, EngineError> {
    if stem(path).is_none() {
        return Err(EngineError::NotFound);
    }
    folder.file_path(path)
}

/// The paths of the folder's canvases, sorted.
pub(crate) fn list(folder: &Folder) -> Result<Vec<String>, EngineError> {
    let mut found = Vec::new();
    collect(folder.root(), "", &mut found).map_err(io_error)?;
    found.sort_by_key(|path| path.to_lowercase());
    Ok(found)
}

fn collect(directory: &Path, prefix: &str, found: &mut Vec<String>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let (kind, metadata) = (entry.file_type()?, entry.metadata()?);
        if name.starts_with('.') || kind.is_symlink() || is_hidden(&metadata) {
            continue;
        }
        if kind.is_dir() {
            // An unreadable subfolder is listed as empty, as for notes.
            let _ = collect(&entry.path(), &format!("{prefix}{name}/"), found);
        } else if stem(&name).is_some() {
            found.push(format!("{prefix}{name}"));
        }
    }
    Ok(())
}

/// Only an object whose `nodes` and `edges`, where present, are lists.
fn check(text: &str) -> Result<(), EngineError> {
    let fits = text.len() <= MOST
        && serde_json::from_str::<Value>(text).is_ok_and(|value| {
            value.as_object().is_some_and(|object| {
                ["nodes", "edges"]
                    .iter()
                    .all(|key| object.get(*key).is_none_or(Value::is_array))
            })
        });
    fits.then_some(()).ok_or_else(|| EngineError::Other {
        message: "not a canvas, or over 5 MB".to_owned(),
    })
}

pub(crate) fn read(folder: &Folder, path: &str) -> Result<Note, EngineError> {
    let file = file(folder, path)?;
    let size = fs::metadata(&file).map_err(io_error)?.len();
    if size > MOST as u64 {
        return Err(EngineError::Other {
            message: "the canvas is over 5 MB".to_owned(),
        });
    }
    note::read_at(&file, path)
}

/// A new empty board, and the folders it needs. Never over an existing file.
pub(crate) fn create(folder: &Folder, path: &str) -> Result<NoteVersion, EngineError> {
    let file = file(folder, path)?;
    let mut existing = folder.root().to_owned();
    for part in path.split('/') {
        existing.push(part);
        if existing.symlink_metadata().is_err() {
            check_name(stem(part).unwrap_or(part))
                .map_err(|reason| EngineError::InvalidName { reason })?;
        }
    }
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent).map_err(io_error)?;
    }
    Ok(NoteVersion {
        path: path.to_owned(),
        version: note::create_at(&file, EMPTY)?,
    })
}

pub(crate) fn save(
    folder: &Folder,
    path: &str,
    text: &str,
    base: &str,
) -> Result<Saved, EngineError> {
    let file = file(folder, path)?;
    check(text)?;
    note::save_at(&file, path, text, base)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_dir::TestDir;

    fn folder(dir: &TestDir) -> Folder {
        Folder::open(&dir.0).unwrap()
    }

    #[test]
    fn a_new_board_is_empty_and_never_replaces_one() {
        let dir = TestDir::new("canvas-create");
        let folder = folder(&dir);
        let made = create(&folder, "boards/plan.canvas").unwrap();
        let read = read(&folder, "boards/plan.canvas").unwrap();
        assert_eq!((read.text.as_str(), read.version), (EMPTY, made.version));
        assert!(matches!(
            create(&folder, "boards/plan.canvas"),
            Err(EngineError::AlreadyExists)
        ));
        assert_eq!(list(&folder).unwrap(), ["boards/plan.canvas"]);
    }

    #[test]
    fn a_save_keeps_the_text_and_refuses_an_old_version() {
        let dir = TestDir::new("canvas-save");
        dir.write("a.canvas", "{}");
        let folder = folder(&dir);
        let base = read(&folder, "a.canvas").unwrap().version;
        let text = "{\"nodes\":[{\"id\":\"1\",\"x\":1,\"unknown\":true}]}";
        save(&folder, "a.canvas", text, &base).unwrap();
        assert_eq!(read(&folder, "a.canvas").unwrap().text, text);
        assert!(matches!(
            save(&folder, "a.canvas", "{}", &base),
            Err(EngineError::Conflict { .. })
        ));
        assert_eq!(read(&folder, "a.canvas").unwrap().text, text);
    }

    #[test]
    fn what_is_not_a_canvas_is_refused() {
        let dir = TestDir::new("canvas-refused");
        dir.write("a.canvas", "{}");
        dir.write("note.md", "text");
        let folder = folder(&dir);
        let base = read(&folder, "a.canvas").unwrap().version;
        let huge = format!("{{\"x\":\"{}\"}}", "a".repeat(MOST));
        for text in ["", "[]", "{\"nodes\":{}}", "{\"edges\":1}", &huge] {
            assert!(save(&folder, "a.canvas", text, &base).is_err());
        }
        assert_eq!(read(&folder, "a.canvas").unwrap().text, "{}");
        for path in ["note.md", "../out.canvas", ".hidden/a.canvas", "a?.canvas"] {
            assert!(create(&folder, path).is_err(), "{path}");
        }
        assert!(read(&folder, "note.md").is_err());
    }
}
