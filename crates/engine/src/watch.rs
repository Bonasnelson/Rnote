//! Noticing what other programs do in the notes folder.
//!
//! A scan compares the disk with what was last known and reports a difference
//! once it has stayed the same for a short time, so a half-written file is not
//! read and a delete-and-rename save is not a deletion. `notifier` only says
//! when to scan.

use crate::{
    contract::{EngineError, EntryKind, Event, Message, NoteRef, NoteVersion},
    folder::{Folder, unavailable, walk},
    note,
    recovery::Recovery,
};
use notify::{RecursiveMode, Watcher};
use std::{
    collections::{BTreeMap, HashMap},
    fs, io, mem,
    os::windows::fs::MetadataExt,
    time::{Duration, Instant},
};

const SETTLE: Duration = Duration::from_millis(500);

/// A note or folder as it is on disk.
// shortcut: a change that keeps both size and write time is not noticed; compare
// content if a sync tool turns out to do that.
#[derive(Clone, PartialEq)]
struct Seen {
    path: String,
    kind: EntryKind,
    size: u64,
    written: u64,
}

struct Known {
    seen: Seen,
    /// Of the content, once it has been looked at.
    version: Option<String>,
    /// Kept for a recovery copy, once the interface has had the note.
    // shortcut: stays in memory for the whole run.
    text: Option<String>,
}

struct Removed {
    path: String,
    text: String,
    version: String,
}

pub struct Watch {
    /// By path without case, as Windows compares names.
    known: BTreeMap<String, Known>,
    /// Differences waiting to hold: what was seen, and since when.
    pending: HashMap<String, (Option<Seen>, Instant)>,
    /// Removed notes whose recovery copy is not written yet.
    owed: Vec<Removed>,
    /// The notes folder cannot be reached.
    lost: bool,
}

fn look(folder: &Folder) -> io::Result<BTreeMap<String, Seen>> {
    let mut found = BTreeMap::new();
    walk(folder.root(), "", &mut |path, kind, metadata| {
        // A folder's own size and time say nothing about its notes.
        let (size, written) = match kind {
            EntryKind::Note => (metadata.file_size(), metadata.last_write_time()),
            EntryKind::Folder => (0, 0),
        };
        let seen = Seen {
            path,
            kind,
            size,
            written,
        };
        found.insert(seen.path.to_lowercase(), seen);
    })?;
    Ok(found)
}

impl Watch {
    /// Takes the folder as it is now; only later differences are reported.
    pub fn new(folder: &Folder) -> Result<Self, EngineError> {
        let known = look(folder)
            .map_err(unavailable)?
            .into_iter()
            .map(|(key, seen)| {
                let known = Known {
                    seen,
                    version: None,
                    text: None,
                };
                (key, known)
            })
            .collect();
        Ok(Self {
            known,
            pending: HashMap::new(),
            owed: Vec::new(),
            lost: false,
        })
    }

    /// Call when the interface has a note's text as it is on disk: after a read,
    /// a save, a create or a copy. The app's own writes are then not reported.
    pub fn holds(&mut self, path: &str, text: &str, version: &str) {
        let known = self
            .known
            .entry(path.to_lowercase())
            .or_insert_with(|| Known {
                // Made by the app and not scanned yet.
                seen: Seen {
                    path: path.to_owned(),
                    kind: EntryKind::Note,
                    size: 0,
                    written: 0,
                },
                version: None,
                text: None,
            });
        known.version = Some(version.to_owned());
        known.text = Some(text.to_owned());
    }

    /// Call when the app itself has removed a note: no scan reports it, and no
    /// recovery copy is made of it.
    pub fn forget(&mut self, path: &str) {
        let key = path.to_lowercase();
        self.known.remove(&key);
        self.pending.remove(&key);
        self.owed.retain(|note| note.path.to_lowercase() != key);
    }

    /// Call when the app itself has renamed a note: no scan reports it.
    pub fn moved(&mut self, from: &str, to: &str) {
        let key = from.to_lowercase();
        self.pending.remove(&key);
        self.pending.remove(&to.to_lowercase());
        if let Some(mut known) = self.known.remove(&key) {
            known.seen.path = to.to_owned();
            self.known.insert(to.to_lowercase(), known);
        }
    }

    /// Call when the app has changed a note of its own accord. The interface is
    /// given its text only if it already had it.
    pub fn rewritten(&mut self, path: &str, text: &str, version: &str) {
        if let Some(known) = self.known.get_mut(&path.to_lowercase()) {
            known.version = Some(version.to_owned());
            if known.text.is_some() {
                known.text = Some(text.to_owned());
            }
        }
    }

    /// Each note's path, size and write time, as last seen.
    pub(crate) fn notes(&self) -> impl Iterator<Item = (&str, u64, u64)> {
        self.known
            .values()
            .filter(|known| known.seen.kind == EntryKind::Note)
            .map(|known| {
                let seen = &known.seen;
                (seen.path.as_str(), seen.size, seen.written)
            })
    }

    /// Whether the notes folder could not be reached at the last scan.
    pub fn lost(&self) -> bool {
        self.lost
    }

    /// Whether to scan again soon, with or without a new notification.
    pub fn waiting(&self) -> bool {
        self.lost || !self.pending.is_empty() || !self.owed.is_empty()
    }

    /// What differs from the known notes. `None` marks one that is gone.
    fn differences(&self, folder: &Folder) -> io::Result<BTreeMap<String, Option<Seen>>> {
        let mut found = look(folder)?;
        let mut differences = BTreeMap::new();
        for (key, known) in &self.known {
            match found.remove(key) {
                Some(seen) if seen != known.seen => {
                    differences.insert(key.clone(), Some(seen));
                }
                Some(_) => {}
                None => {
                    let parts = known.seen.path.split('/');
                    let path = parts.fold(folder.root().to_owned(), |path, part| path.join(part));
                    // Only what is really gone: not a note that is now hidden, or
                    // in a folder that cannot be read just now.
                    if fs::symlink_metadata(path)
                        .is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
                    {
                        differences.insert(key.clone(), None);
                    }
                }
            }
        }
        differences.extend(found.into_iter().map(|(key, seen)| (key, Some(seen))));
        // Checked last: a folder that went away during the scan deletes nothing.
        fs::read_dir(folder.root())?;
        Ok(differences)
    }

    /// Takes in a difference that has held, and says whether the list changed.
    /// `None` if the note cannot be read yet.
    fn apply(
        &mut self,
        folder: &Folder,
        recovery: &mut Recovery,
        key: &str,
        state: Option<Seen>,
        events: &mut Vec<Event>,
    ) -> Option<bool> {
        let Some(seen) = state else {
            let gone = self.known.remove(key)?;
            if gone.seen.kind == EntryKind::Note {
                if let (Some(text), Some(version)) = (gone.text, gone.version) {
                    self.owed.push(Removed {
                        path: gone.seen.path.clone(),
                        text,
                        version,
                    });
                }
                events.push(Event::NoteRemoved(NoteRef {
                    path: gone.seen.path,
                }));
            }
            return Some(true);
        };
        let old = self.known.get(key);
        let listed = old.is_none_or(|old| old.seen.path != seen.path || old.seen.kind != seen.kind);
        let (mut version, mut text) = (None, None);
        if seen.kind == EntryKind::Note {
            let note = note::read(folder, &seen.path).ok()?;
            if old.and_then(|old| old.version.as_ref()) != Some(&note.version) {
                events.push(Event::NoteChanged(NoteVersion {
                    path: seen.path.clone(),
                    version: note.version.clone(),
                }));
            }
            if old.is_none() {
                // A copy left over if this fails only repeats what the note holds.
                let _ = recovery.written(&seen.path, &note.text);
            }
            text = old
                .is_some_and(|old| old.text.is_some())
                .then_some(note.text);
            version = Some(note.version);
        }
        let known = Known {
            seen,
            version,
            text,
        };
        self.known.insert(key.to_owned(), known);
        Some(listed)
    }

    /// The events due at `now`.
    pub fn scan(&mut self, folder: &Folder, recovery: &mut Recovery, now: Instant) -> Vec<Event> {
        let mut events = Vec::new();
        let differences = match self.differences(folder) {
            Ok(differences) => differences,
            Err(error) => {
                if !mem::replace(&mut self.lost, true) {
                    events.push(Event::FolderUnavailable(Message {
                        message: error.to_string(),
                    }));
                }
                self.pending.clear();
                return events;
            }
        };
        let mut listed = mem::take(&mut self.lost);
        self.pending
            .retain(|key, (state, _)| differences.get(key) == Some(state));
        for (key, state) in differences {
            let (_, since) = self
                .pending
                .entry(key.clone())
                .or_insert_with(|| (state.clone(), now));
            if now.duration_since(*since) < SETTLE {
                continue;
            }
            match self.apply(folder, recovery, &key, state, &mut events) {
                Some(changed) => {
                    listed |= changed;
                    self.pending.remove(&key);
                }
                // Held by another program: tried again after the same wait.
                None => {
                    if let Some((_, since)) = self.pending.get_mut(&key) {
                        *since = now;
                    }
                }
            }
        }
        self.owed.retain(|note| {
            recovery
                .keep_removed(&note.path, &note.text, &note.version)
                .is_err()
        });
        if listed {
            events.push(Event::ListChanged);
        }
        events
    }
}

/// Calls `changed` when something in the folder may have changed. Notifications
/// can be missed, so scans also run when the folder opens and the window returns.
pub fn notifier(
    folder: &Folder,
    changed: impl Fn() + Send + 'static,
) -> notify::Result<notify::RecommendedWatcher> {
    let mut watcher = notify::recommended_watcher(move |_| changed())?;
    watcher.watch(folder.root(), RecursiveMode::Recursive)?;
    Ok(watcher)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{note, test_dir::TestDir};
    use std::{fs, path::Path, process::Command, sync::mpsc, time::Duration};

    struct Setup {
        notes: TestDir,
        data: TestDir,
        folder: Folder,
        recovery: Recovery,
        watch: Watch,
        start: Instant,
    }

    impl Setup {
        fn new(name: &str, files: &[(&str, &str)]) -> Self {
            let notes = TestDir::new(&format!("watch-{name}-notes"));
            let data = TestDir::new(&format!("watch-{name}-data"));
            for (path, text) in files {
                notes.write(path, text);
            }
            let folder = Folder::open(&notes.0).unwrap();
            let recovery = Recovery::new(&data.0, &folder);
            let watch = Watch::new(&folder).unwrap();
            Self {
                notes,
                data,
                folder,
                recovery,
                watch,
                start: Instant::now(),
            }
        }

        /// The events of a scan `millis` after the start, as "name path".
        fn at(&mut self, millis: u64) -> Vec<String> {
            let now = self.start + Duration::from_millis(millis);
            self.watch
                .scan(&self.folder, &mut self.recovery, now)
                .iter()
                .map(|event| {
                    let (name, payload) = event.parts();
                    match payload["path"].as_str() {
                        Some(path) => format!("{name} {path}"),
                        None => name,
                    }
                })
                .collect()
        }

        /// A scan that sees the change, and one after it has held.
        fn settled(&mut self, millis: u64) -> Vec<String> {
            assert_eq!(self.at(millis), [""; 0]);
            self.at(millis + 500)
        }

        /// What `read_note` does in the app.
        fn open(&mut self, path: &str) -> String {
            let note = note::read(&self.folder, path).unwrap();
            self.watch.holds(path, &note.text, &note.version);
            note.version
        }

        fn remove(&self, path: &str) {
            fs::remove_file(self.notes.0.join(path)).unwrap();
        }

        fn rename(&self, from: &str, to: &str) {
            fs::rename(self.notes.0.join(from), self.notes.0.join(to)).unwrap();
        }

        fn copies(&self) -> Vec<(String, String)> {
            self.recovery
                .list()
                .unwrap()
                .into_iter()
                .map(|copy| (copy.path, copy.text))
                .collect()
        }
    }

    fn copy(path: &str, text: &str) -> (String, String) {
        (path.to_owned(), text.to_owned())
    }

    #[test]
    fn half_written_file_is_not_reported() {
        let mut t = Setup::new("half", &[("a.md", "one\n")]);
        t.notes.write("a.md", "tw");
        assert_eq!(t.at(0), [""; 0]);
        assert!(t.watch.waiting());
        t.notes.write("a.md", "two and more\n");
        assert_eq!(t.at(600), [""; 0]);
        assert_eq!(t.at(1000), [""; 0]);
        assert_eq!(t.at(1100), ["note_changed a.md"]);
        assert!(!t.watch.waiting());
        assert_eq!(t.at(2000), [""; 0]);
    }

    #[test]
    fn delete_and_rename_save_is_a_change() {
        let mut t = Setup::new("replace", &[("a.md", "one\n")]);
        t.open("a.md");
        t.remove("a.md");
        assert_eq!(t.at(0), [""; 0]);
        t.notes.write("a.md", "theirs\n");
        assert_eq!(t.at(100), [""; 0]);
        assert_eq!(t.at(700), ["note_changed a.md"]);
        assert_eq!(t.copies(), []);
    }

    #[test]
    fn own_save_is_silent() {
        let mut t = Setup::new("own", &[("a.md", "one\n")]);
        let version = t.open("a.md");
        let saved = note::save(&t.folder, "a.md", "mine\n", &version).unwrap();
        t.watch.holds("a.md", "mine\n", &saved.version);
        assert_eq!(t.settled(0), [""; 0]);

        let made = note::create(&t.folder, "b.md", "new\n").unwrap();
        t.watch.holds("b.md", "new\n", &made.version);
        assert_eq!(t.settled(1000), [""; 0]);

        // Touched, with the same text.
        t.notes.write("a.md", "mine\n");
        assert_eq!(t.settled(2000), [""; 0]);
        assert!(!t.watch.waiting());
    }

    #[test]
    fn new_and_respelled_notes_change_the_list() {
        let mut t = Setup::new("list", &[("a.md", "one\n")]);
        t.notes.write("sub/b.md", "two\n");
        assert_eq!(t.settled(0), ["note_changed sub/b.md", "list_changed"]);

        fs::create_dir(t.notes.0.join("empty")).unwrap();
        assert_eq!(t.settled(1000), ["list_changed"]);

        t.open("a.md");
        t.rename("a.md", "A.md");
        assert_eq!(t.settled(2000), ["list_changed"]);
        assert_eq!(t.settled(3000), [""; 0]);
    }

    #[test]
    fn removed_note_keeps_a_recovery_copy() {
        let mut t = Setup::new(
            "removed",
            &[("a.md", "one\r\n"), ("b.md", "two\n"), ("c.md", "three\n")],
        );
        t.open("a.md");
        let version = t.open("b.md");
        t.recovery
            .keep("b.md", "two, unsaved\n", &version, 1)
            .unwrap();
        for path in ["a.md", "b.md", "c.md"] {
            t.remove(path);
        }
        assert_eq!(
            t.settled(0),
            [
                "note_removed a.md",
                "note_removed b.md",
                "note_removed c.md",
                "list_changed"
            ]
        );
        assert_eq!(
            t.copies(),
            [copy("a.md", "one\n"), copy("b.md", "two, unsaved\n")]
        );

        // It comes back as it was: the copy has nothing to add.
        t.notes.write("a.md", "one\n");
        assert_eq!(t.settled(1000), ["note_changed a.md", "list_changed"]);
        assert_eq!(t.copies(), [copy("b.md", "two, unsaved\n")]);
    }

    #[test]
    fn copy_that_cannot_be_written_is_tried_again() {
        let mut t = Setup::new("owed", &[("a.md", "one\n")]);
        t.open("a.md");
        // A file where the folder for this notes folder's data belongs.
        let blocked = t.data.write(&t.folder.id(), "");
        t.remove("a.md");
        assert_eq!(t.settled(0), ["note_removed a.md", "list_changed"]);
        fs::remove_file(blocked).unwrap();
        assert_eq!(t.at(1000), [""; 0]);
        assert_eq!(t.copies(), [copy("a.md", "one\n")]);
    }

    #[test]
    fn hidden_note_is_not_removed() {
        let mut t = Setup::new("hidden", &[("a.md", "one\n")]);
        t.open("a.md");
        let status = Command::new("attrib")
            .arg("+h")
            .arg(t.notes.0.join("a.md"))
            .status()
            .unwrap();
        assert!(status.success());
        assert_eq!(t.settled(0), [""; 0]);
        assert_eq!(t.copies(), []);
    }

    #[test]
    fn lost_folder_deletes_nothing() {
        let mut t = Setup::new("lost", &[("a.md", "one\n"), ("sub/b.md", "two\n")]);
        t.open("a.md");
        let away = t.notes.0.with_extension("away");
        let _ = fs::remove_dir_all(&away);
        fs::rename(&t.notes.0, &away).unwrap();
        assert_eq!(t.at(0), ["folder_unavailable"]);
        assert_eq!(t.at(1000), [""; 0]);
        assert_eq!(t.copies(), []);

        fs::rename(&away, &t.notes.0).unwrap();
        assert_eq!(t.at(2000), ["list_changed"]);
        assert_eq!(t.settled(3000), [""; 0]);
    }

    #[test]
    fn notifier_reports_a_write() {
        let dir = TestDir::new("watch-notify");
        let folder = Folder::open(&dir.0).unwrap();
        let (send, receive) = mpsc::channel();
        let _watcher = notifier(&folder, move || {
            let _ = send.send(());
        })
        .unwrap();
        fs::write(Path::new(&dir.0).join("a.md"), "x").unwrap();
        receive.recv_timeout(Duration::from_secs(5)).unwrap();
    }
}
