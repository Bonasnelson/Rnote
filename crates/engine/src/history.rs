//! Earlier texts of notes, in `<data>/<folder id>/history/`: one directory for
//! each note and one `<milliseconds>.md` file for each copy kept.

use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use crate::{folder::Folder, note::version, write};

/// Milliseconds that must pass before an ordinary save keeps another copy.
const GAP: u64 = 5 * 60 * 1000;
const MOST: usize = 50;

pub(crate) fn now() -> u64 {
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
}

pub struct History {
    directory: PathBuf,
}

impl History {
    /// `data` is the app's own folder, outside the notes.
    pub fn new(data: &Path, folder: &Folder) -> Self {
        Self::at(data.join(folder.id()).join("history"))
    }

    fn at(directory: PathBuf) -> Self {
        Self { directory }
    }

    fn of(&self, note: &str) -> PathBuf {
        // Note names compare without case; hashed, so any path makes a short name.
        self.directory.join(version(note.to_lowercase().as_bytes()))
    }

    /// The copies of a note, oldest first.
    fn ids(&self, note: &str) -> io::Result<Vec<u64>> {
        let entries = match fs::read_dir(self.of(note)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            entries => entries?,
        };
        let mut found: Vec<u64> = entries
            .flatten()
            .filter_map(|entry| {
                entry
                    .file_name()
                    .to_str()?
                    .strip_suffix(".md")?
                    .parse()
                    .ok()
            })
            .collect();
        found.sort_unstable();
        Ok(found)
    }

    fn file(&self, note: &str, id: u64) -> PathBuf {
        self.of(note).join(format!("{id}.md"))
    }

    /// `before_save` as of now. A history that cannot be written never stops a save.
    pub(crate) fn replacing(&self, note: &str, old: &str, new: &str) {
        if let Err(error) = self.before_save(note, old, new, now()) {
            eprintln!("an earlier text was not kept: {error}");
        }
    }

    /// Called before `old` is overwritten by `new`.
    pub fn before_save(&self, note: &str, old: &str, new: &str, now: u64) -> io::Result<()> {
        let newest = self.ids(note)?.last().copied();
        let recent = newest.is_some_and(|kept| now.saturating_sub(kept) < GAP);
        if recent && new.len() * 2 >= old.len() {
            return Ok(());
        }
        self.keep(note, old, now)
    }

    /// Keeps `text`, unless it is what the newest copy holds.
    pub fn keep(&self, note: &str, text: &str, now: u64) -> io::Result<()> {
        let mut ids = self.ids(note)?;
        let newest = ids.last().copied();
        if let Some(newest) = newest
            && fs::read(self.file(note, newest))? == text.as_bytes()
        {
            return Ok(());
        }
        // Later than the newest, even when the clock was set back.
        let id = newest.map_or(now, |newest| now.max(newest + 1));
        fs::create_dir_all(self.of(note))?;
        write::create(&self.file(note, id), text.as_bytes())?;
        ids.push(id);
        for old in ids.iter().take(ids.len().saturating_sub(MOST)) {
            fs::remove_file(self.file(note, *old))?;
        }
        Ok(())
    }

    /// The copies of a note as (id, bytes), newest first.
    pub fn list(&self, note: &str) -> io::Result<Vec<(u64, u64)>> {
        (self.ids(note)?.into_iter().rev())
            .map(|id| Ok((id, fs::metadata(self.file(note, id))?.len())))
            .collect()
    }

    /// The text of one copy. An id is digits only, so it cannot name a path.
    pub fn read(&self, note: &str, id: &str) -> io::Result<String> {
        let number = (id.bytes().all(|byte| byte.is_ascii_digit()))
            .then(|| id.parse().ok())
            .flatten()
            .ok_or(io::ErrorKind::NotFound)?;
        fs::read_to_string(self.file(note, number))
    }

    /// Takes the copies along when a note is renamed. Copies already under the
    /// new name, of a note that had it before, stay.
    pub fn moved(&self, from: &str, to: &str) -> io::Result<()> {
        let (old, new) = (self.of(from), self.of(to));
        if old == new || !old.exists() {
            return Ok(());
        }
        fs::create_dir_all(&new)?;
        for id in self.ids(from)? {
            let mut free = id;
            while self.file(to, free).exists() {
                free += 1;
            }
            write::rename_new(&self.file(from, id), &self.file(to, free))?;
        }
        fs::remove_dir(old)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{engine::Engine, test_dir::TestDir};

    const MINUTE: u64 = 60 * 1000;

    fn texts(history: &History, note: &str) -> Vec<String> {
        let copies = history.list(note).unwrap();
        copies
            .iter()
            .map(|(id, _)| history.read(note, &id.to_string()).unwrap())
            .collect()
    }

    #[test]
    fn keeps_the_first_text_then_one_every_five_minutes() {
        let dir = TestDir::new("history-gap");
        let history = History::at(dir.0.clone());
        history
            .before_save("a.md", "one", "one two", MINUTE)
            .unwrap();
        history
            .before_save("A.md", "one two", "one two three", 2 * MINUTE)
            .unwrap();
        assert_eq!(texts(&history, "a.md"), ["one"]);
        history
            .before_save("a.md", "later", "later still", 6 * MINUTE)
            .unwrap();
        assert_eq!(texts(&history, "a.md"), ["later", "one"]);
    }

    #[test]
    fn keeps_the_text_that_a_save_cuts_by_more_than_half() {
        let dir = TestDir::new("history-cut");
        let history = History::at(dir.0.clone());
        history
            .before_save("a.md", "start", "a long text here", 1)
            .unwrap();
        history
            .before_save("a.md", "a long text here", "", 2)
            .unwrap();
        assert_eq!(texts(&history, "a.md"), ["a long text here", "start"]);
    }

    #[test]
    fn keeps_the_same_text_once_and_drops_the_oldest_after_fifty() {
        let dir = TestDir::new("history-most");
        let history = History::at(dir.0.clone());
        history.keep("a.md", "0", 1).unwrap();
        history.keep("a.md", "0", 2).unwrap();
        assert_eq!(texts(&history, "a.md"), ["0"]);
        for number in 1..=50 {
            history.keep("a.md", &number.to_string(), 3).unwrap();
        }
        let kept = texts(&history, "a.md");
        assert_eq!(kept.len(), 50);
        assert_eq!((kept[0].as_str(), kept[49].as_str()), ("50", "1"));
    }

    #[test]
    fn refuses_an_id_that_is_not_a_number() {
        let dir = TestDir::new("history-id");
        let history = History::at(dir.0.join("history"));
        dir.write("outside.md", "not a copy");
        for id in ["../../outside", "outside", "", "1/2", "+1"] {
            assert!(history.read("a.md", id).is_err(), "{id}");
        }
    }

    #[test]
    fn a_rename_keeps_the_copies_of_both_names() {
        let dir = TestDir::new("history-moved");
        let history = History::at(dir.0.clone());
        history.keep("old.md", "from old", 5).unwrap();
        history.keep("new.md", "from new", 5).unwrap();
        history.moved("old.md", "new.md").unwrap();
        history.moved("old.md", "new.md").unwrap();
        let mut kept = texts(&history, "new.md");
        kept.sort();
        assert_eq!(kept, ["from new", "from old"]);
        assert!(texts(&history, "old.md").is_empty());
    }

    fn opened(name: &str, files: &[(&str, &str)]) -> (TestDir, TestDir, Engine, History) {
        let notes = TestDir::new(&format!("history-{name}-notes"));
        let data = TestDir::new(&format!("history-{name}-data"));
        for (path, text) in files {
            notes.write(path, text);
        }
        let mut engine = Engine::new(data.0.clone(), || {});
        engine.open_folder(notes.0.to_str().unwrap()).unwrap();
        while engine.indexing() {
            engine.index();
        }
        let history = History::new(&data.0, &Folder::open(&notes.0).unwrap());
        (notes, data, engine, history)
    }

    fn save(engine: &mut Engine, path: &str, text: &str) {
        let base = engine.read_note(path).unwrap().version;
        engine.save_note(path, text, &base, 1).unwrap();
    }

    #[test]
    fn a_save_keeps_the_text_it_replaces() {
        let (_notes, _data, mut engine, history) = opened("save", &[("a.md", "first\r\nline")]);
        save(&mut engine, "a.md", "second\nline");
        save(&mut engine, "a.md", "third\nline");
        assert_eq!(texts(&history, "a.md"), ["first\nline"]);
    }

    #[test]
    fn a_refused_save_keeps_nothing() {
        let (_notes, _data, mut engine, history) = opened("refused", &[("a.md", "first")]);
        assert!(
            engine
                .save_note("a.md", "second", "an old version", 1)
                .is_err()
        );
        assert!(texts(&history, "a.md").is_empty());
    }

    #[test]
    fn a_history_that_cannot_be_written_does_not_stop_a_save() {
        let (notes, data, mut engine, _) = opened("blocked", &[("a.md", "first")]);
        let id = Folder::open(&notes.0).unwrap().id();
        data.write(
            &format!("{id}/history"),
            "a file where the directory belongs",
        );
        save(&mut engine, "a.md", "second");
        assert_eq!(fs::read_to_string(notes.0.join("a.md")).unwrap(), "second");
    }

    #[test]
    fn a_rename_moves_the_history_and_keeps_the_links_it_rewrites() {
        let files = [("old.md", "one"), ("b.md", "see [[old]]")];
        let (_notes, _data, mut engine, history) = opened("rename", &files);
        save(&mut engine, "old.md", "two");
        engine.rename_note("old.md", "new.md", |_| {}).unwrap();
        assert_eq!(texts(&history, "new.md"), ["one"]);
        assert!(texts(&history, "old.md").is_empty());
        assert_eq!(texts(&history, "b.md"), ["see [[old]]"]);
    }
}
