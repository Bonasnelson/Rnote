//! Single files outside the notes folder. Only ones the user chose are touched.

use crate::{
    contract::{EngineError, Note, Saved},
    folder::{io_error, plain},
    note, write,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

const KINDS: [&str; 3] = ["md", "markdown", "txt"];

/// The full paths the user has chosen, kept from one run to the next.
fn list(data: &Path) -> PathBuf {
    data.join("chosen.json")
}

fn chosen(data: &Path) -> Vec<String> {
    write::retry(|| fs::read(list(data)))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

fn same(one: &str, other: &str) -> bool {
    one.to_lowercase() == other.to_lowercase()
}

fn remember(data: &Path, path: &str) -> Result<(), EngineError> {
    let mut paths = chosen(data);
    if paths.iter().any(|known| same(known, path)) {
        return Ok(());
    }
    paths.push(path.to_owned());
    let bytes = serde_json::to_vec(&paths).map_err(|error| io_error(error.into()))?;
    fs::create_dir_all(data).map_err(io_error)?;
    write::overwrite(&list(data), &bytes).map_err(io_error)
}

/// Remembers a file the user chose, given by its canonical path, and returns the
/// path it is called by from then on.
pub(crate) fn pick(data: &Path, file: &Path) -> Result<String, EngineError> {
    let known = file
        .extension()
        .is_some_and(|found| KINDS.iter().any(|kind| found.eq_ignore_ascii_case(kind)));
    if !known || !fs::metadata(file).map_err(io_error)?.is_file() {
        let message = "Only .md, .markdown and .txt files can be opened.".to_owned();
        return Err(EngineError::Other { message });
    }
    let path = plain(file);
    remember(data, &path)?;
    Ok(path)
}

/// Refused unless the user chose the file. It need not be reachable.
pub(crate) fn check(data: &Path, path: &str) -> Result<(), EngineError> {
    let known = chosen(data).iter().any(|known| same(known, path));
    known.then_some(()).ok_or(EngineError::OutsideFolder)
}

/// Where the chosen file `path` is. Refused if it was not chosen, or if a link
/// now stands in its way.
fn located(data: &Path, path: &str) -> Result<PathBuf, EngineError> {
    check(data, path)?;
    let path = Path::new(path);
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
        return Err(EngineError::OutsideFolder);
    };
    let real = fs::canonicalize(parent).map_err(io_error)?;
    let file = real.join(name);
    if !same(&plain(&real), &parent.to_string_lossy())
        || file
            .symlink_metadata()
            .is_ok_and(|found| found.is_symlink())
    {
        return Err(EngineError::OutsideFolder);
    }
    Ok(file)
}

pub(crate) fn read(data: &Path, path: &str) -> Result<Note, EngineError> {
    let file = located(data, path)?;
    // Puts back what a crash in the middle of a save left.
    let _ = write::settle(&file);
    note::read_at(&file, path)
}

/// With no `base` version, writes a file that is gone back; never over one.
pub(crate) fn save(data: &Path, path: &str, text: &str, base: &str) -> Result<Saved, EngineError> {
    let file = located(data, path)?;
    if base.is_empty() {
        let version = note::create_at(&file, text)?;
        return Ok(Saved { version });
    }
    let result = note::save_at(&file, path, text, base);
    if let Err(EngineError::Conflict {
        their_copy: Some(copy),
        ..
    }) = &result
    {
        // The copy holds the other program's text, so it can be opened too. The
        // conflict is the answer whether or not that is remembered.
        let _ = remember(data, copy);
    }
    result
}

#[cfg(test)]
mod tests {
    use crate::{
        contract::{Chosen, EngineError, ReadOnlyReason},
        engine::Engine,
        test_dir::TestDir,
    };
    use std::{fs, path::Path};

    fn file(engine: &mut Engine, chosen: &Path) -> String {
        match engine.open_file(chosen).unwrap() {
            Chosen::File { path } => path,
            note => panic!("{note:?}"),
        }
    }

    #[test]
    fn a_file_that_was_not_chosen_is_refused() {
        let away = TestDir::new("single-unchosen");
        let data = TestDir::new("single-unchosen-data");
        let chosen = away.write("chosen.md", "one");
        let other = away.write("other.md", "private");
        let mut engine = Engine::new(data.0.clone(), || {});
        let path = file(&mut engine, &chosen);
        let other_path = path.replace("chosen.md", "other.md");
        for refused in [other_path.as_str(), "other.md", ""] {
            assert!(
                matches!(engine.read_file(refused), Err(EngineError::OutsideFolder)),
                "{refused}"
            );
            assert!(matches!(
                engine.save_file(refused, "two", "v1", 1),
                Err(EngineError::OutsideFolder)
            ));
        }
        assert_eq!(fs::read_to_string(other).unwrap(), "private");
        for kind in ["run.exe", "page.html", "none"] {
            let odd = away.write(kind, "x");
            assert!(engine.open_file(&odd).is_err(), "{kind}");
        }
    }

    #[test]
    fn a_chosen_file_saves_as_it_was_written_and_is_remembered() {
        let away = TestDir::new("single-save");
        let data = TestDir::new("single-save-data");
        let chosen = away.write("list.txt", "one\r\ntwo\r\n");
        let mut engine = Engine::new(data.0.clone(), || {});
        let path = file(&mut engine, &chosen);
        assert!(!path.starts_with(r"\\?\"), "{path}");

        let read = engine.read_file(&path).unwrap().note.unwrap();
        assert_eq!(read.text, "one\ntwo\n");
        assert_eq!(read.path, path);
        let saved = engine
            .save_file(&path, "one\n2\n", &read.version, 1)
            .unwrap();
        assert_eq!(fs::read(&chosen).unwrap(), b"one\r\n2\r\n");

        fs::write(&chosen, "theirs").unwrap();
        assert!(matches!(
            engine.save_file(&path, "mine", &saved.version, 2),
            Err(EngineError::Conflict { .. })
        ));
        assert_eq!(fs::read_to_string(&chosen).unwrap(), "theirs");

        // The next run of the app still knows the file.
        let mut engine = Engine::new(data.0.clone(), || {});
        assert_eq!(
            engine.read_file(&path).unwrap().note.unwrap().text,
            "theirs"
        );
        assert_eq!(fs::read_dir(&away.0).unwrap().count(), 1);
    }

    #[test]
    fn a_locked_or_unreadable_file_opens_read_only() {
        let away = TestDir::new("single-readonly");
        let data = TestDir::new("single-readonly-data");
        let locked = away.write("locked.md", "kept");
        let odd = away.0.join("odd.txt");
        fs::write(&odd, [0x68, 0xE9]).unwrap();
        let mut permissions = fs::metadata(&locked).unwrap().permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&locked, permissions.clone()).unwrap();
        let mut engine = Engine::new(data.0.clone(), || {});
        for (chosen, reason) in [
            (&locked, ReadOnlyReason::Attribute),
            (&odd, ReadOnlyReason::Encoding),
        ] {
            let path = file(&mut engine, chosen);
            let read = engine.read_file(&path).unwrap().note.unwrap();
            assert_eq!(read.read_only, Some(reason));
            assert!(matches!(
                engine.save_file(&path, "new", &read.version, 1),
                Err(EngineError::ReadOnly)
            ));
        }
        assert_eq!(fs::read(&odd).unwrap(), [0x68, 0xE9]);
        #[allow(clippy::permissions_set_readonly_false)]
        permissions.set_readonly(false);
        fs::set_permissions(&locked, permissions).unwrap();
    }

    #[test]
    fn a_note_of_the_open_folder_stays_a_note() {
        let notes = TestDir::new("single-inside");
        let data = TestDir::new("single-inside-data");
        let note = notes.write("sub/a.md", "one");
        let text = notes.write("sub/a.txt", "two");
        let mut engine = Engine::new(data.0.clone(), || {});
        engine.open_folder(notes.0.to_str().unwrap()).unwrap();
        assert_eq!(
            engine.open_file(&note).unwrap(),
            Chosen::Note {
                path: "sub/a.md".to_owned()
            }
        );
        // Only ".md" files are notes; the rest are files wherever they are.
        let path = file(&mut engine, &text);
        assert_eq!(engine.read_file(&path).unwrap().note.unwrap().text, "two");
    }

    #[test]
    fn a_folder_swapped_for_a_link_is_not_followed() {
        let outer = TestDir::new("single-swap");
        let data = TestDir::new("single-swap-data");
        let chosen = outer.write("here/a.md", "mine");
        outer.write("there/a.md", "private");
        let mut engine = Engine::new(data.0.clone(), || {});
        let path = file(&mut engine, &chosen);
        fs::remove_dir_all(outer.0.join("here")).unwrap();
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(outer.0.join("here"))
            .arg(outer.0.join("there"))
            .output()
            .unwrap();
        assert!(made.status.success());
        assert!(matches!(
            engine.read_file(&path),
            Err(EngineError::OutsideFolder)
        ));
        fs::remove_dir(outer.0.join("here")).unwrap();
    }

    #[test]
    fn unsaved_text_of_a_chosen_file_comes_back_until_it_is_saved() {
        let away = TestDir::new("single-recovery");
        let data = TestDir::new("single-recovery-data");
        let chosen = away.write("a.md", "one");
        let mut engine = Engine::new(data.0.clone(), || {});
        let path = file(&mut engine, &chosen);
        let version = engine.read_file(&path).unwrap().note.unwrap().version;
        engine.keep_file_unsaved(&path, "two", &version, 1).unwrap();
        assert!(matches!(
            engine.keep_file_unsaved("C:\\elsewhere.md", "two", "", 1),
            Err(EngineError::OutsideFolder)
        ));

        // The app stopped before saving.
        let mut engine = Engine::new(data.0.clone(), || {});
        let unsaved = engine.read_file(&path).unwrap().unsaved.unwrap();
        assert_eq!((unsaved.text.as_str(), unsaved.path), ("two", path.clone()));
        assert_eq!(unsaved.base_version, version);
        assert!(engine.pending_recovery().unwrap().is_empty());

        engine.save_file(&path, "two", &version, 1).unwrap();
        assert!(engine.read_file(&path).unwrap().unsaved.is_none());

        // Given up instead, with no folder open.
        engine.keep_file_unsaved(&path, "three", "v", 2).unwrap();
        engine.discard_recovery(&path).unwrap();
        assert!(engine.read_file(&path).unwrap().unsaved.is_none());
    }

    #[test]
    fn the_text_of_a_file_that_is_gone_can_be_put_back() {
        let away = TestDir::new("single-gone");
        let data = TestDir::new("single-gone-data");
        let chosen = away.write("a.md", "one");
        let mut engine = Engine::new(data.0.clone(), || {});
        let path = file(&mut engine, &chosen);
        assert!(matches!(
            engine.save_file(&path, "two", "", 1),
            Err(EngineError::AlreadyExists)
        ));
        fs::remove_file(&chosen).unwrap();
        assert!(matches!(
            engine.read_file(&path),
            Err(EngineError::NotFound)
        ));
        engine.keep_file_unsaved(&path, "two", "v", 2).unwrap();
        let opened = engine.read_file(&path).unwrap();
        assert!(opened.note.is_none());
        assert_eq!(opened.unsaved.unwrap().text, "two");
        engine.save_file(&path, "two", "", 2).unwrap();
        assert_eq!(fs::read_to_string(&chosen).unwrap(), "two");
        assert!(engine.read_file(&path).unwrap().unsaved.is_none());
    }
}
