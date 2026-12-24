//! Unsaved text, kept in the app's data folder until it is saved or given up.
//!
//! One file for each note, in `<data>/<folder id>/recovery/`. Nothing here needs
//! the notes folder, so typing is still kept when the folder cannot be reached.

use crate::{
    contract::{EngineError, PendingRecovery, Recovered},
    folder::Folder,
    note::version,
    write,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap},
    fs, io,
    path::{Path, PathBuf},
};

/// What one file holds.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Stored {
    folder: String,
    path: String,
    text: String,
    base_version: String,
}

impl From<Stored> for Recovered {
    fn from(copy: Stored) -> Self {
        Self {
            path: copy.path,
            text: copy.text,
            base_version: copy.base_version,
        }
    }
}

struct Seen {
    /// The highest edit number kept or saved.
    edit: u32,
    /// The copy on disk is from this run, so `edit` says how new it is.
    kept: bool,
}

/// The copies of one folder. Edit numbers are only remembered while this lives,
/// as they start over with each run of the app.
pub struct Recovery {
    directory: PathBuf,
    folder: String,
    seen: HashMap<String, Seen>,
}

fn failed(error: io::Error) -> EngineError {
    match error.kind() {
        io::ErrorKind::StorageFull => EngineError::DiskFull,
        // Never `NotFound`: that would read as the note being gone.
        _ => EngineError::Other {
            message: error.to_string(),
        },
    }
}

/// Note names compare without case.
fn key(note: &str) -> String {
    note.to_lowercase()
}

/// The copies in one directory. A file that cannot be read stays where it is.
// shortcut: it is not listed either; report it if users hit this.
fn stored(directory: &Path) -> io::Result<Vec<Stored>> {
    let entries = match fs::read_dir(directory) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        entries => entries?,
    };
    Ok(entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|file| file.extension().is_some_and(|found| found == "json"))
        .filter_map(|file| read(&file))
        .collect())
}

fn read(file: &Path) -> Option<Stored> {
    let bytes = write::retry(|| fs::read(file)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

impl Recovery {
    /// `data` is the app's own folder, outside the notes.
    pub fn new(data: &Path, folder: &Folder) -> Self {
        Self {
            directory: data.join(folder.id()).join("recovery"),
            folder: folder.info().path,
            seen: HashMap::new(),
        }
    }

    /// The copies of files outside any notes folder, by full path. They are not
    /// in a "recovery" directory, so `pending` never counts them as a folder's.
    pub(crate) fn files(data: &Path) -> Self {
        Self {
            directory: data.join("files"),
            folder: String::new(),
            seen: HashMap::new(),
        }
    }

    /// The copy of one note, if there is one.
    pub(crate) fn get(&self, note: &str) -> Option<Recovered> {
        read(&self.file(note)).map(Recovered::from)
    }

    fn file(&self, note: &str) -> PathBuf {
        // Hashed, so any note path makes a short and harmless file name.
        let name = version(key(note).as_bytes());
        self.directory.join(format!("{name}.json"))
    }

    /// Keeps the unsaved text of a note, unless a newer edit was kept or saved.
    pub fn keep(
        &mut self,
        note: &str,
        text: &str,
        base_version: &str,
        edit: u32,
    ) -> Result<(), EngineError> {
        let key = key(note);
        if self.seen.get(&key).is_some_and(|seen| edit <= seen.edit) {
            return Ok(());
        }
        self.write(note, text, base_version)?;
        self.seen.insert(key, Seen { edit, kept: true });
        Ok(())
    }

    fn write(&self, note: &str, text: &str, base_version: &str) -> Result<(), EngineError> {
        let copy = Stored {
            folder: self.folder.clone(),
            path: note.to_owned(),
            text: text.to_owned(),
            base_version: base_version.to_owned(),
        };
        let bytes = serde_json::to_vec(&copy).map_err(|error| failed(error.into()))?;
        fs::create_dir_all(&self.directory).map_err(failed)?;
        write::overwrite(&self.file(note), &bytes).map_err(failed)
    }

    /// Keeps the last text of a note another program removed. A copy that is
    /// already there holds unsaved text, so it stays.
    pub fn keep_removed(
        &mut self,
        note: &str,
        text: &str,
        base_version: &str,
    ) -> Result<(), EngineError> {
        if self.file(note).try_exists().map_err(failed)? {
            return Ok(());
        }
        self.write(note, text, base_version)
    }

    /// Call when `text` is in the note again without an edit number: it was saved
    /// again after a removal, or it came back. A copy of the same text is dropped.
    pub fn written(&mut self, note: &str, text: &str) -> Result<(), EngineError> {
        if read(&self.file(note)).is_some_and(|copy| copy.text == text) {
            self.discard(note)?;
        }
        Ok(())
    }

    /// Call after `text`, the note's edit number `edit`, was saved. Drops the
    /// copy unless it holds something newer. A copy from an earlier run is only
    /// dropped if it is the text just saved.
    pub fn saved(&mut self, note: &str, edit: u32, text: &str) -> Result<(), EngineError> {
        let file = self.file(note);
        let seen = self.seen.entry(key(note)).or_insert(Seen {
            edit: 0,
            kept: false,
        });
        let covered = if seen.kept {
            seen.edit <= edit
        } else {
            read(&file).is_some_and(|copy| copy.text == text)
        };
        seen.edit = seen.edit.max(edit);
        if covered {
            self.discard(note)?;
        }
        Ok(())
    }

    /// Removes a note's copy, if there is one.
    pub fn discard(&mut self, note: &str) -> Result<(), EngineError> {
        match write::retry(|| fs::remove_file(self.file(note))) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(failed(error)),
            _ => {}
        }
        if let Some(seen) = self.seen.get_mut(&key(note)) {
            seen.kept = false;
        }
        Ok(())
    }

    pub fn list(&self) -> Result<Vec<Recovered>, EngineError> {
        let mut copies: Vec<Recovered> = stored(&self.directory)
            .map_err(failed)?
            .into_iter()
            .map(Recovered::from)
            .collect();
        copies.sort_by_cached_key(|copy| key(&copy.path));
        Ok(copies)
    }
}

/// Folders that cannot be opened now and have unsaved text waiting.
pub fn pending(data: &Path) -> Vec<PendingRecovery> {
    let mut counts = BTreeMap::new();
    for folder in fs::read_dir(data).into_iter().flatten().flatten() {
        for copy in stored(&folder.path().join("recovery")).unwrap_or_default() {
            *counts.entry(copy.folder).or_insert(0) += 1;
        }
    }
    counts
        .into_iter()
        .filter(|(folder, _)| Folder::open(Path::new(folder)).is_err())
        .map(|(folder_path, count)| PendingRecovery { folder_path, count })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_dir::TestDir;
    use std::{fs, os::windows::fs::OpenOptionsExt};

    struct Setup {
        notes: TestDir,
        data: TestDir,
    }

    impl Setup {
        fn new(name: &str) -> Self {
            Self {
                notes: TestDir::new(&format!("{name}-notes")),
                data: TestDir::new(&format!("{name}-data")),
            }
        }

        /// A new run of the app on the same folder.
        fn run(&self) -> Recovery {
            Recovery::new(&self.data.0, &Folder::open(&self.notes.0).unwrap())
        }
    }

    fn texts(recovery: &Recovery) -> Vec<(String, String)> {
        recovery
            .list()
            .unwrap()
            .into_iter()
            .map(|copy| (copy.path, copy.text))
            .collect()
    }

    fn one(path: &str, text: &str) -> Vec<(String, String)> {
        vec![(path.to_owned(), text.to_owned())]
    }

    /// The only copy's file.
    fn file(data: &Path) -> PathBuf {
        let folder = fs::read_dir(data).unwrap().next().unwrap().unwrap().path();
        let mut files = fs::read_dir(folder.join("recovery")).unwrap();
        let file = files.next().unwrap().unwrap().path();
        assert!(files.next().is_none());
        file
    }

    #[test]
    fn save_keeps_newer_recovery_text() {
        let setup = Setup::new("newer");
        let mut run = setup.run();
        run.keep("a.md", "typed\n", "v1", 2).unwrap();

        run.saved("a.md", 1, "saved\n").unwrap();
        assert_eq!(texts(&run), one("a.md", "typed\n"));
        assert_eq!(run.list().unwrap()[0].base_version, "v1");
        run.saved("a.md", 2, "typed\n").unwrap();
        assert_eq!(texts(&run), []);

        // A copy left by an earlier run goes only with a save of the same text.
        run.keep("a.md", "left over\n", "v1", 3).unwrap();
        let mut later = setup.run();
        later.saved("a.md", 9, "other\n").unwrap();
        assert_eq!(texts(&later), one("a.md", "left over\n"));
        later.saved("a.md", 10, "left over\n").unwrap();
        assert_eq!(texts(&later), []);
    }

    #[test]
    fn older_write_is_ignored() {
        let setup = Setup::new("older");
        let mut run = setup.run();
        run.keep("a.md", "typed\n", "v1", 2).unwrap();
        run.keep("a.md", "older\n", "v1", 1).unwrap();
        assert_eq!(texts(&run), one("a.md", "typed\n"));

        // One that arrives after the save of its own text.
        run.saved("a.md", 3, "saved\n").unwrap();
        run.keep("a.md", "late\n", "v1", 3).unwrap();
        assert_eq!(texts(&run), []);
        // The next run counts from the start again.
        run.keep("a.md", "typed\n", "v2", 4).unwrap();
        let mut later = setup.run();
        later.keep("A.md", "next run\n", "v2", 1).unwrap();
        assert_eq!(texts(&later), one("A.md", "next run\n"));
    }

    #[test]
    fn same_name_in_two_folders_stays_apart() {
        let setup = Setup::new("apart");
        let other = TestDir::new("apart-other");
        let mut first = setup.run();
        let mut second = Recovery::new(&setup.data.0, &Folder::open(&other.0).unwrap());
        first.keep("a.md", "first\n", "v1", 1).unwrap();
        second.keep("a.md", "second\n", "v1", 1).unwrap();
        assert_eq!(texts(&first), one("a.md", "first\n"));
        assert_eq!(texts(&second), one("a.md", "second\n"));
        first.discard("a.md").unwrap();
        first.discard("a.md").unwrap();
        assert_eq!(texts(&first), []);
        assert_eq!(texts(&second), one("a.md", "second\n"));

        assert!(pending(&setup.data.0).is_empty());
        let path = Folder::open(&other.0).unwrap().info().path;
        fs::remove_dir_all(&other.0).unwrap();
        second.keep("b.md", "typed while away\n", "v1", 2).unwrap();
        let waiting: Vec<(String, u32)> = pending(&setup.data.0)
            .into_iter()
            .map(|p| (p.folder_path, p.count))
            .collect();
        assert_eq!(waiting, [(path, 2)]);
    }

    #[test]
    fn failed_recovery_write_is_reported() {
        let setup = Setup::new("failed");
        let blocked = setup.data.write("blocked", "a file, not a folder");
        let mut nowhere = Recovery::new(&blocked, &Folder::open(&setup.notes.0).unwrap());
        assert!(nowhere.keep("a.md", "typed\n", "v1", 1).is_err());

        let data = TestDir::new("failed-held");
        let mut run = Recovery::new(&data.0, &Folder::open(&setup.notes.0).unwrap());
        run.keep("a.md", "one\n", "v1", 1).unwrap();
        // Others may read, but not replace.
        let held = fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(file(&data.0))
            .unwrap();
        assert!(run.keep("a.md", "two\n", "v1", 2).is_err());
        assert_eq!(texts(&run), one("a.md", "one\n"));
        drop(held);
        // The same edit again is not "older": it never got written.
        run.keep("a.md", "two\n", "v1", 2).unwrap();
        assert_eq!(texts(&run), one("a.md", "two\n"));
        assert_eq!(file(&data.0).extension().unwrap(), "json");

        // A damaged file does not hide the rest.
        fs::write(file(&data.0).with_file_name("damaged.json"), "{").unwrap();
        assert_eq!(texts(&run), one("a.md", "two\n"));
    }
}
