//! What links to what, which note has which tag, and the text to search. Kept
//! in the app's own folder and made from the notes, so it can be thrown away at any time.

use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs, io,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use rusqlite::{Connection, ErrorCode};

use crate::{
    contract::{Counted, IndexState, MatchLine, NoteTags, SearchHit, SearchResults},
    folder::{Folder, is_online_only},
    links, note, ocr, properties, search, tags, task,
};

/// Each key of a note's front matter with its value, as `properties::read` gives them.
pub(crate) type Properties = Vec<(String, Option<String>)>;

/// Raise it when the tables or what is read from a note change.
const VERSION: i32 = 6;
/// How long one turn holds the engine, so that a save waits no longer.
const TURN: Duration = Duration::from_millis(15);

pub(crate) struct Index {
    file: PathBuf,
    db: Option<Connection>,
    /// Size and write time each note had when it was last looked at.
    stamps: HashMap<String, (u64, u64)>,
    /// Notes not yet read since they changed.
    queue: VecDeque<String>,
    total: usize,
    /// Notes not checked: online-only, or not readable just then.
    skipped: HashSet<String>,
    /// Skipped notes to try once more. Trying them is not "counting".
    again: Vec<String>,
    failed: Option<String>,
}

fn connect(file: &Path) -> rusqlite::Result<Connection> {
    let db = Connection::open(file)?;
    let version: i32 = db.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if !(version == 0 || version == VERSION) {
        return Err(rusqlite::Error::InvalidQuery);
    }
    // Not the whole file: checking the search table reads every note's text,
    // half a second at 5,000 notes. Damage there is met by `search`.
    if version == VERSION {
        for table in [
            "note", "link", "tag", "property", "picture", "words", "task",
        ] {
            let check = format!("PRAGMA quick_check({table})");
            let sound: String = db.query_row(&check, [], |row| row.get(0))?;
            if sound != "ok" {
                return Err(rusqlite::Error::InvalidQuery);
            }
        }
    }
    // A lost last write is read from the notes again.
    db.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;")?;
    if version == 0 {
        db.execute_batch(&format!(
            "BEGIN;
             CREATE TABLE note (id INTEGER PRIMARY KEY, path TEXT UNIQUE,
                                size INTEGER, written INTEGER);
             CREATE VIRTUAL TABLE body
                 USING fts5(text, tokenize = 'trigram remove_diacritics 1');
             CREATE TABLE link (path TEXT, name TEXT, target TEXT,
                                line INTEGER, text TEXT, start INTEGER, stop INTEGER);
             CREATE INDEX link_path ON link (path);
             CREATE INDEX link_name ON link (name);
             CREATE TABLE tag (path TEXT, name TEXT);
             CREATE INDEX tag_path ON tag (path);
             CREATE TABLE property (path TEXT, name TEXT, value TEXT);
             CREATE INDEX property_path ON property (path);
             CREATE TABLE picture (note TEXT, path TEXT, line INTEGER);
             CREATE INDEX picture_note ON picture (note);
             CREATE TABLE task (path TEXT, line INTEGER, raw TEXT);
             CREATE INDEX task_path ON task (path);
             CREATE TABLE words (path TEXT PRIMARY KEY, size INTEGER,
                                 written INTEGER, text TEXT);
             PRAGMA user_version = {VERSION};
             COMMIT;"
        ))?;
    }
    Ok(db)
}

fn remove(file: &Path) -> io::Result<()> {
    for suffix in ["", "-wal", "-shm"] {
        let mut name = file.as_os_str().to_owned();
        name.push(suffix);
        match fs::remove_file(name) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
    }
    Ok(())
}

impl Index {
    /// A missing, damaged or older index starts again from nothing.
    pub fn open(data: &Path, folder: &Folder) -> Self {
        let mut index = Self {
            file: data.join(folder.id()).join("index").join("index.db"),
            db: None,
            stamps: HashMap::new(),
            queue: VecDeque::new(),
            total: 0,
            skipped: HashSet::new(),
            again: Vec::new(),
            failed: None,
        };
        index.load(false);
        index
    }

    pub fn rebuild(&mut self) {
        self.db = None;
        self.load(true);
    }

    fn load(&mut self, afresh: bool) {
        self.stamps.clear();
        self.queue.clear();
        self.skipped.clear();
        self.again.clear();
        self.failed = None;
        let file = self.file.clone();
        let opened = || -> Result<Connection, String> {
            let text = |error: rusqlite::Error| error.to_string();
            if let Some(directory) = file.parent() {
                fs::create_dir_all(directory).map_err(|error| error.to_string())?;
            }
            if !afresh && let Ok(db) = connect(&file) {
                return Ok(db);
            }
            remove(&file).map_err(|error| error.to_string())?;
            connect(&file).map_err(text)
        };
        let loaded = opened().and_then(|db| {
            let stamps = stamps(&db).map_err(|error| error.to_string())?;
            Ok((db, stamps))
        });
        match loaded {
            Ok((db, stamps)) => (self.db, self.stamps) = (Some(db), stamps),
            Err(reason) => self.failed = Some(reason),
        }
    }

    /// Takes the notes there are now: forgets the gone and queues the changed.
    pub fn sync<'a>(&mut self, notes: impl Iterator<Item = (&'a str, u64, u64)>) {
        if self.failed.is_some() {
            return;
        }
        let done = self.total.saturating_sub(self.queue.len());
        let counting = !self.queue.is_empty();
        let mut present = HashSet::new();
        self.queue.clear();
        self.again.clear();
        for (path, size, written) in notes {
            present.insert(path.to_owned());
            if self.stamps.get(path) != Some(&(size, written)) {
                self.queue.push_back(path.to_owned());
            } else if self.skipped.contains(path) {
                self.again.push(path.to_owned());
            }
        }
        self.total = self.queue.len() + if counting { done } else { 0 };
        let gone: Vec<String> = (self.stamps.keys().chain(&self.skipped))
            .filter(|path| !present.contains(*path))
            .cloned()
            .collect();
        self.write(|index, db| {
            for path in &gone {
                index.forget(db, path)?;
            }
            Ok(())
        });
    }

    /// For a note the app has just removed.
    pub fn remove(&mut self, path: &str) {
        let queued = self.queue.len();
        self.queue.retain(|waiting| waiting != path);
        self.total -= queued - self.queue.len();
        self.again.retain(|waiting| waiting != path);
        self.write(|index, db| index.forget(db, path));
    }

    pub fn indexing(&self) -> bool {
        self.failed.is_none() && !(self.queue.is_empty() && self.again.is_empty())
    }

    pub fn state(&self) -> IndexState {
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        if let Some(reason) = &self.failed {
            IndexState::Failed {
                reason: reason.clone(),
            }
        } else if self.queue.is_empty() {
            IndexState::Ready {
                skipped: count(self.skipped.len()),
            }
        } else {
            IndexState::Counting {
                done: count(self.total.saturating_sub(self.queue.len())),
                total: count(self.total),
            }
        }
    }

    /// The answer `value` gives, if the index can be asked now.
    pub fn counted<T>(&self, value: impl FnOnce(&Self) -> rusqlite::Result<T>) -> Counted<T> {
        match self.state() {
            IndexState::Counting { .. } => Counted::Counting,
            IndexState::Failed { reason } => Counted::Failed { reason },
            IndexState::Ready { .. } => match value(self) {
                Ok(value) => Counted::Ready { value },
                Err(error) => Counted::Failed {
                    reason: error.to_string(),
                },
            },
        }
    }

    /// Reads queued notes for one turn.
    pub fn turn(&mut self, folder: &Folder) {
        let start = Instant::now();
        self.write(|index, db| {
            while start.elapsed() < TURN {
                let next = index.queue.pop_front().or_else(|| index.again.pop());
                let Some(path) = next else {
                    break;
                };
                index.read(db, folder, &path)?;
            }
            Ok(())
        });
    }

    /// For a note the app has just written.
    pub fn read_again(&mut self, folder: &Folder, path: &str) {
        self.write(|index, db| index.read(db, folder, path));
    }

    /// Runs `action` in one transaction. A failure stops the index until it is
    /// rebuilt; the notes are not touched by either.
    fn write(&mut self, action: impl FnOnce(&mut Self, &Connection) -> rusqlite::Result<()>) {
        if self.failed.is_some() {
            return;
        }
        let Some(db) = self.db.take() else {
            return;
        };
        let result = db
            .unchecked_transaction()
            .and_then(|transaction| action(self, &db).and_then(|()| transaction.commit()));
        if let Err(error) = result {
            eprintln!("the index could not be written: {error}");
            self.failed = Some(error.to_string());
        }
        self.db = Some(db);
    }

    fn forget(&mut self, db: &Connection, path: &str) -> rusqlite::Result<()> {
        self.stamps.remove(path);
        self.skipped.remove(path);
        db.prepare_cached("DELETE FROM link WHERE path = ?1")?
            .execute([path])?;
        db.prepare_cached("DELETE FROM tag WHERE path = ?1")?
            .execute([path])?;
        db.prepare_cached("DELETE FROM property WHERE path = ?1")?
            .execute([path])?;
        db.prepare_cached("DELETE FROM picture WHERE note = ?1")?
            .execute([path])?;
        db.prepare_cached("DELETE FROM task WHERE path = ?1")?
            .execute([path])?;
        db.prepare_cached("DELETE FROM body WHERE rowid = (SELECT id FROM note WHERE path = ?1)")?
            .execute([path])?;
        db.prepare_cached("DELETE FROM note WHERE path = ?1")?
            .execute([path])?;
        Ok(())
    }

    fn read(&mut self, db: &Connection, folder: &Folder, path: &str) -> rusqlite::Result<()> {
        self.forget(db, path)?;
        let Ok(full) = folder.note_path(path) else {
            return Ok(());
        };
        // Taken before reading, so a change made meanwhile is seen as one.
        let metadata = match fs::metadata(full) {
            Ok(metadata) => metadata,
            Err(error) => {
                if error.kind() != io::ErrorKind::NotFound {
                    self.skipped.insert(path.to_owned());
                }
                return Ok(());
            }
        };
        let stamp = (metadata.file_size(), metadata.last_write_time());
        let text = if is_online_only(&metadata) {
            None
        } else {
            note::read(folder, path).ok().map(|note| note.text)
        };
        let Some(text) = text else {
            // Kept in memory only: tried again, and at the next start.
            self.skipped.insert(path.to_owned());
            self.stamps.insert(path.to_owned(), stamp);
            return Ok(());
        };
        let mut insert =
            db.prepare_cached("INSERT INTO link VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)")?;
        for link in links::find(&text) {
            let at = link.at;
            insert.execute((
                path,
                links::name_key(&link.target),
                &link.target,
                at.line,
                at.text,
                at.start,
                at.end,
            ))?;
        }
        let mut insert = db.prepare_cached("INSERT INTO tag VALUES (?1, ?2)")?;
        for name in tags::read(&text).unwrap_or_default() {
            insert.execute((path, name))?;
        }
        let mut insert = db.prepare_cached("INSERT INTO property VALUES (?1, ?2, ?3)")?;
        for (name, value) in properties::read(&text) {
            insert.execute((path, name, value))?;
        }
        let mut insert = db.prepare_cached("INSERT INTO task VALUES (?1, ?2, ?3)")?;
        for (line, raw) in task::lines(&text) {
            insert.execute((path, line, raw))?;
        }
        for picture in ocr::embedded(folder, path, &text) {
            db.prepare_cached("INSERT INTO picture VALUES (?1, ?2, ?3)")?
                .execute((path, &picture.name, picture.line))?;
            // Words read from a file since replaced are no longer its words.
            db.prepare_cached(
                "DELETE FROM words WHERE path = ?1 AND (size <> ?2 OR written <> ?3)",
            )?
            .execute((
                &picture.name,
                picture.stamp.0 as i64,
                picture.stamp.1 as i64,
            ))?;
        }
        db.prepare_cached("INSERT INTO note (path, size, written) VALUES (?1, ?2, ?3)")?
            .execute((path, stamp.0 as i64, stamp.1 as i64))?;
        db.prepare_cached("INSERT INTO body (rowid, text) VALUES (?1, ?2)")?
            .execute((db.last_insert_rowid(), &text))?;
        self.stamps.insert(path.to_owned(), stamp);
        Ok(())
    }

    /// A picture some note embeds whose words are not known yet.
    pub fn unread(&self) -> Option<String> {
        if self.indexing() || self.failed.is_some() {
            return None;
        }
        let db = self.db.as_ref()?;
        let mut query = db
            .prepare_cached(
                "SELECT path FROM picture WHERE path NOT IN (SELECT path FROM words) LIMIT 1",
            )
            .ok()?;
        query.query_row([], |row| row.get(0)).ok()
    }

    pub fn keep_words(&mut self, picture: &str, stamp: (u64, u64), words: &str) {
        self.write(|_, db| {
            db.prepare_cached("INSERT OR REPLACE INTO words VALUES (?1, ?2, ?3, ?4)")?
                .execute((picture, stamp.0 as i64, stamp.1 as i64, words))?;
            Ok(())
        });
    }

    /// Every link written with this name: the note, the target and the line.
    pub fn named(&self, name: &str) -> rusqlite::Result<Vec<(String, String, MatchLine)>> {
        let Some(db) = &self.db else {
            return Ok(Vec::new());
        };
        db.prepare_cached(
            "SELECT path, target, line, text, start, stop FROM link
             WHERE name = ?1 ORDER BY path COLLATE NOCASE, line, start",
        )?
        .query_map([name], |row| {
            let at = MatchLine {
                line: row.get(2)?,
                text: row.get(3)?,
                start: row.get(4)?,
                end: row.get(5)?,
            };
            Ok((row.get(0)?, row.get(1)?, at))
        })?
        .collect()
    }

    /// The notes with a link in a property.
    pub fn related(&self) -> rusqlite::Result<Vec<String>> {
        let Some(db) = &self.db else {
            return Ok(Vec::new());
        };
        let mut query =
            db.prepare_cached("SELECT DISTINCT path FROM property WHERE value LIKE '%[[%'")?;
        query.query_map([], |row| row.get(0))?.collect()
    }

    /// The properties of every note that names a type, by path.
    pub fn typed(&self) -> rusqlite::Result<Vec<(String, Properties)>> {
        let Some(db) = &self.db else {
            return Ok(Vec::new());
        };
        let mut notes: Vec<(String, Properties)> = Vec::new();
        let mut query = db.prepare_cached(
            "SELECT path, name, value FROM property
             WHERE path IN (SELECT path FROM property WHERE name = 'type' COLLATE NOCASE)
             ORDER BY path COLLATE NOCASE, path, rowid",
        )?;
        let mut rows = query.query([])?;
        while let Some(row) = rows.next()? {
            let path: String = row.get(0)?;
            let property = (row.get(1)?, row.get(2)?);
            match notes.last_mut() {
                Some(note) if note.0 == path => note.1.push(property),
                _ => notes.push((path, vec![property])),
            }
        }
        Ok(notes)
    }

    /// Every task line, by path and line.
    pub fn tasks(&self) -> rusqlite::Result<Vec<(String, u32, String)>> {
        let Some(db) = &self.db else {
            return Ok(Vec::new());
        };
        let mut query = db.prepare_cached(
            "SELECT path, line, raw FROM task ORDER BY path COLLATE NOCASE, path, line",
        )?;
        query
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
            .collect()
    }

    /// Every note that has a tag, by path.
    pub fn tagged(&self) -> rusqlite::Result<Vec<NoteTags>> {
        let Some(db) = &self.db else {
            return Ok(Vec::new());
        };
        let mut notes: Vec<NoteTags> = Vec::new();
        let mut query = db.prepare_cached(
            "SELECT path, name FROM tag ORDER BY path COLLATE NOCASE, path, rowid",
        )?;
        let mut rows = query.query([])?;
        while let Some(row) = rows.next()? {
            let (path, name): (String, String) = (row.get(0)?, row.get(1)?);
            match notes.last_mut() {
                Some(note) if note.path == path => note.tags.push(name),
                _ => notes.push(NoteTags {
                    path,
                    tags: vec![name],
                }),
            }
        }
        Ok(notes)
    }

    /// The notes that hold every part of `query`, by path, `limit` at most.
    pub fn search(&mut self, query: &str, limit: usize) -> Result<SearchResults, String> {
        if let Some(reason) = &self.failed {
            return Err(reason.clone());
        }
        let mut results = SearchResults {
            notes: Vec::new(),
            more: false,
            incomplete: !self.queue.is_empty(),
        };
        let parts = search::parts(query);
        if let Some(db) = &self.db
            && !parts.is_empty()
            && let Err(error) = fill(db, &parts, limit, &mut results)
        {
            // A damaged index stops, so that rebuilding is offered.
            if matches!(
                error.sqlite_error_code(),
                Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase)
            ) {
                self.failed = Some(error.to_string());
            }
            return Err(error.to_string());
        }
        Ok(results)
    }

    /// Every link of the folder, as the note and the target it writes.
    pub fn all_links(&self) -> rusqlite::Result<Vec<(String, String)>> {
        let Some(db) = &self.db else {
            return Ok(Vec::new());
        };
        db.prepare_cached("SELECT DISTINCT path, target FROM link")?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect()
    }

    /// The targets written in one note, in order.
    pub fn targets(&self, path: &str) -> rusqlite::Result<Vec<String>> {
        let Some(db) = &self.db else {
            return Ok(Vec::new());
        };
        db.prepare_cached("SELECT target FROM link WHERE path = ?1 ORDER BY line, start")?
            .query_map([path], |row| row.get(0))?
            .collect()
    }
}

fn fill(
    db: &Connection,
    parts: &[search::Part],
    limit: usize,
    results: &mut SearchResults,
) -> rusqlite::Result<()> {
    // Each part is a quoted string, so none of it is read as query syntax.
    let wanted: Vec<String> = (parts.iter().filter(|part| part.indexed()))
        .map(|part| format!("\"{}\"", part.written.replace('"', "\"\"")))
        .collect();
    let pick = |row: &rusqlite::Row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?));
    let mut notes: Vec<(i64, String)> = if wanted.is_empty() {
        db.prepare_cached("SELECT id, path FROM note")?
            .query_map([], pick)?
            .collect::<rusqlite::Result<_>>()?
    } else {
        db.prepare_cached(
            "SELECT note.id, note.path FROM body JOIN note ON note.id = body.rowid
             WHERE body MATCH ?1",
        )?
        .query_map([wanted.join(" ")], pick)?
        .collect::<rusqlite::Result<_>>()?
    };
    // A part may be in a picture the note embeds, which `body` does not hold.
    if !wanted.is_empty() {
        let mut pictured = db.prepare_cached(
            "SELECT note.id, note.path FROM picture
             JOIN words ON words.path = picture.path
             JOIN note ON note.path = picture.note WHERE words.text <> ''",
        )?;
        for note in pictured.query_map([], pick)? {
            notes.push(note?);
        }
    }
    notes.sort_by_cached_key(|(_, path)| path.to_lowercase());
    notes.dedup();
    let mut read = db.prepare_cached("SELECT text FROM body WHERE rowid = ?1")?;
    let mut words = db.prepare_cached(
        "SELECT picture.line, words.text FROM picture JOIN words ON words.path = picture.path
         WHERE picture.note = ?1 AND words.text <> '' ORDER BY picture.line",
    )?;
    for (id, path) in notes {
        let text: String = read.query_row([id], |row| row.get(0))?;
        let pictured: Vec<(u32, String)> = words
            .query_map([&path], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        let Some(lines) = search::lines(&text, &pictured, parts) else {
            continue;
        };
        if results.notes.len() == limit {
            results.more = true;
            break;
        }
        results.notes.push(SearchHit { path, lines });
    }
    Ok(())
}

fn stamps(db: &Connection) -> rusqlite::Result<HashMap<String, (u64, u64)>> {
    db.prepare("SELECT path, size, written FROM note")?
        .query_map([], |row| {
            let (size, written): (i64, i64) = (row.get(1)?, row.get(2)?);
            Ok((row.get(0)?, (size as u64, written as u64)))
        })?
        .collect()
}

#[cfg(test)]
mod tests {
    use std::{
        fs::{self, File},
        path::Path,
        process::Command,
        time::{Duration, Instant},
    };

    use rusqlite::Connection;

    use crate::{contract::*, engine::Engine, test_dir::TestDir};

    fn setup(name: &str, files: &[(&str, &str)]) -> (TestDir, TestDir) {
        let notes = TestDir::new(&format!("index-{name}-notes"));
        let data = TestDir::new(&format!("index-{name}-data"));
        for (path, text) in files {
            notes.write(path, text);
        }
        (notes, data)
    }

    fn open(notes: &TestDir, data: &TestDir) -> Engine {
        let mut engine = Engine::new(data.0.clone(), || {});
        engine.open_folder(notes.0.to_str().unwrap()).unwrap();
        engine
    }

    fn fill(engine: &mut Engine) {
        while engine.indexing() {
            engine.index();
        }
    }

    /// Two scans far enough apart for a change to hold.
    fn scan(engine: &mut Engine) {
        let now = Instant::now();
        engine.scan(now);
        engine.scan(now + Duration::from_secs(1));
        fill(engine);
    }

    fn linking(engine: &mut Engine, path: &str) -> Vec<String> {
        match engine.backlinks(path).unwrap() {
            Counted::Ready { value } => value.into_iter().map(|link| link.path).collect(),
            other => panic!("{other:?}"),
        }
    }

    fn ready(skipped: u32) -> IndexState {
        IndexState::Ready { skipped }
    }

    fn index_file(data: &TestDir) -> std::path::PathBuf {
        let folder = fs::read_dir(&data.0).unwrap().next().unwrap().unwrap();
        folder.path().join("index").join("index.db")
    }

    fn attrib(flag: &str, file: &Path) {
        let status = Command::new("attrib").arg(flag).arg(file).status().unwrap();
        assert!(status.success());
    }

    #[test]
    fn counts_in_turns_and_never_says_none_early() {
        let (notes, data) = setup("turns", &[("a.md", "[[b]]"), ("b.md", "")]);
        let mut engine = open(&notes, &data);
        assert!(engine.indexing());
        assert_eq!(
            engine.index_state().unwrap(),
            IndexState::Counting { done: 0, total: 2 }
        );
        assert!(matches!(engine.backlinks("b.md"), Ok(Counted::Counting)));

        // A save does not wait for the index.
        let version = engine.read_note("a.md").unwrap().version;
        engine
            .save_note("a.md", "[[b]] [[c]]", &version, 1)
            .unwrap();
        fill(&mut engine);

        assert_eq!(engine.index_state().unwrap(), ready(0));
        assert_eq!(linking(&mut engine, "b.md"), ["a.md"]);
        let Ok(Counted::Ready { value }) = engine.outgoing_links("a.md") else {
            panic!("not ready");
        };
        let out: Vec<_> = value.iter().map(|to| (&*to.path, to.status)).collect();
        assert_eq!(
            out,
            [("b.md", LinkStatus::Found), ("c.md", LinkStatus::Missing)]
        );
    }

    #[test]
    fn follows_the_app_and_other_programs() {
        let (notes, data) = setup("follows", &[("a.md", "[[b]]"), ("b.md", "")]);
        let mut engine = open(&notes, &data);
        fill(&mut engine);

        engine.create_note("c.md", "[[b]]").unwrap();
        assert_eq!(linking(&mut engine, "b.md"), ["a.md", "c.md"]);
        let version = engine.read_note("a.md").unwrap().version;
        engine.save_note("a.md", "nothing", &version, 1).unwrap();
        assert_eq!(linking(&mut engine, "b.md"), ["c.md"]);

        notes.write("d.md", "see [[B]]");
        fs::remove_file(notes.0.join("c.md")).unwrap();
        scan(&mut engine);
        assert_eq!(linking(&mut engine, "b.md"), ["d.md"]);
    }

    #[test]
    fn a_note_changed_while_filling_ends_up_current() {
        let (notes, data) = setup(
            "while",
            &[("a.md", "[[b]]"), ("b.md", ""), ("c.md", "[[b]]")],
        );
        let mut engine = open(&notes, &data);
        notes.write("a.md", "no link now");
        fs::remove_file(notes.0.join("c.md")).unwrap();
        notes.write("d.md", "[[b]]");
        scan(&mut engine);
        assert_eq!(linking(&mut engine, "b.md"), ["d.md"]);
    }

    #[test]
    fn an_unchanged_note_is_not_read_again() {
        let (notes, data) = setup("unchanged", &[("a.md", "[[b]]"), ("b.md", "")]);
        fill(&mut open(&notes, &data));

        // Other text with the same size and time.
        let file = notes.0.join("a.md");
        let written = fs::metadata(&file).unwrap().modified().unwrap();
        fs::write(&file, "[[z]]").unwrap();
        let opened = File::options().write(true).open(&file).unwrap();
        opened.set_modified(written).unwrap();
        drop(opened);

        let mut engine = open(&notes, &data);
        assert!(!engine.indexing());
        assert_eq!(linking(&mut engine, "b.md"), ["a.md"]);
    }

    #[test]
    fn an_online_only_note_is_not_read_and_is_counted() {
        let (notes, data) = setup("online", &[("a.md", "[[b]]"), ("b.md", "")]);
        attrib("+o", &notes.0.join("a.md"));
        let mut engine = open(&notes, &data);
        fill(&mut engine);
        assert_eq!(engine.index_state().unwrap(), ready(1));
        assert_eq!(linking(&mut engine, "b.md"), [""; 0]);

        attrib("-o", &notes.0.join("a.md"));
        engine.rescan().unwrap();
        fill(&mut engine);
        assert_eq!(engine.index_state().unwrap(), ready(0));
        assert_eq!(linking(&mut engine, "b.md"), ["a.md"]);
    }

    fn tagged(engine: &mut Engine) -> Vec<String> {
        match engine.note_tags().unwrap() {
            Counted::Ready { value } => value.into_iter().map(|note| note.path).collect(),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn an_index_from_before_tags_is_made_again() {
        let (notes, data) = setup("before-tags", &[("a.md", "---\ntags: [x]\n---\n")]);
        fill(&mut open(&notes, &data));

        let older = Connection::open(index_file(&data)).unwrap();
        older
            .execute_batch("DROP TABLE IF EXISTS tag; PRAGMA user_version = 1")
            .unwrap();
        drop(older);

        let mut engine = open(&notes, &data);
        assert!(matches!(engine.note_tags(), Ok(Counted::Counting)));
        fill(&mut engine);
        assert_eq!(tagged(&mut engine), ["a.md"]);
    }

    /// Name, value and whether it fits.
    type Value = (String, Option<String>, bool);

    fn records(engine: &mut Engine) -> Vec<(String, String, Vec<Value>)> {
        match engine.records().unwrap() {
            Counted::Ready { value } => (value.into_iter())
                .map(|record| {
                    let values = (record.values.into_iter())
                        .map(|v| (v.name, v.value, v.valid))
                        .collect();
                    (record.path, record.note_type, values)
                })
                .collect(),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn records_are_the_notes_of_a_defined_type_and_follow_the_note() {
        let book = "---\nType: Book\nrating: many\nAUTHOR: Ann\nstatus:\n  - done\nmine: x\n---\n";
        let (notes, data) = setup(
            "records",
            &[
                ("b.md", book),
                ("A.md", "---\ntype: task\n---\n"),
                ("other.md", "---\ntype: recipe\n---\n"),
                ("list.md", "---\ntype: [book]\n---\n"),
                ("plain.md", "type: book\n"),
            ],
        );
        let mut engine = open(&notes, &data);
        assert!(matches!(engine.records(), Ok(Counted::Counting)));
        fill(&mut engine);
        let value = |name: &str, value: Option<&str>, valid| {
            (name.to_owned(), value.map(str::to_owned), valid)
        };
        assert_eq!(
            records(&mut engine),
            [
                ("A.md".to_owned(), "task".to_owned(), vec![]),
                (
                    "b.md".to_owned(),
                    "book".to_owned(),
                    vec![
                        value("author", Some("Ann"), true),
                        value("status", None, false),
                        value("rating", Some("many"), false),
                    ]
                ),
            ]
        );
        // Asking wrote nothing.
        assert_eq!(fs::read_to_string(notes.0.join("b.md")).unwrap(), book);

        let version = engine.read_note("b.md").unwrap().version;
        engine.save_note("b.md", "no more", &version, 1).unwrap();
        assert_eq!(records(&mut engine).len(), 1);
    }

    #[test]
    fn an_index_from_before_properties_is_made_again() {
        let (notes, data) = setup("before-properties", &[("a.md", "---\ntype: task\n---\n")]);
        fill(&mut open(&notes, &data));

        let older = Connection::open(index_file(&data)).unwrap();
        older
            .execute_batch("DROP TABLE IF EXISTS property; PRAGMA user_version = 3")
            .unwrap();
        drop(older);

        let mut engine = open(&notes, &data);
        assert!(matches!(engine.records(), Ok(Counted::Counting)));
        fill(&mut engine);
        assert_eq!(records(&mut engine).len(), 1);
    }

    #[test]
    fn tags_of_an_online_only_note_are_not_read() {
        let (notes, data) = setup("online-tags", &[("a.md", "---\ntags: [x]\n---\n")]);
        attrib("+o", &notes.0.join("a.md"));
        let mut engine = open(&notes, &data);
        fill(&mut engine);
        assert_eq!(tagged(&mut engine), [""; 0]);

        attrib("-o", &notes.0.join("a.md"));
        engine.rescan().unwrap();
        fill(&mut engine);
        assert_eq!(tagged(&mut engine), ["a.md"]);
    }

    #[test]
    fn a_damaged_or_older_index_is_made_again_and_no_note_is_written() {
        let (notes, data) = setup("damaged", &[("a.md", "[[b]]\r\n"), ("b.md", "")]);
        let seen = || {
            let file = notes.0.join("a.md");
            let written = fs::metadata(&file).unwrap().modified().unwrap();
            (fs::read(file).unwrap(), written)
        };
        let before = seen();
        fill(&mut open(&notes, &data));

        fs::write(
            index_file(&data),
            "not a database, but long enough to be one",
        )
        .unwrap();
        let mut engine = open(&notes, &data);
        fill(&mut engine);
        assert_eq!(linking(&mut engine, "b.md"), ["a.md"]);
        drop(engine);

        let older = Connection::open(index_file(&data)).unwrap();
        older.execute_batch("PRAGMA user_version = 99").unwrap();
        drop(older);
        let mut engine = open(&notes, &data);
        assert!(engine.indexing());
        fill(&mut engine);
        assert_eq!(linking(&mut engine, "b.md"), ["a.md"]);

        engine.rebuild_index().unwrap();
        assert!(matches!(engine.backlinks("b.md"), Ok(Counted::Counting)));
        fill(&mut engine);
        assert_eq!(linking(&mut engine, "b.md"), ["a.md"]);
        assert_eq!(seen(), before);
    }

    #[test]
    fn a_damaged_search_table_stops_the_index_until_it_is_rebuilt() {
        let (notes, data) = setup("damaged-body", &[("a.md", "some words")]);
        fill(&mut open(&notes, &data));
        let db = Connection::open(index_file(&data)).unwrap();
        db.execute_batch("UPDATE body_data SET block = x'ffffffff' WHERE id > 10")
            .unwrap();
        drop(db);

        let mut engine = open(&notes, &data);
        fill(&mut engine);
        assert!(engine.search("words", 50).is_err());
        assert!(matches!(
            engine.index_state().unwrap(),
            IndexState::Failed { .. }
        ));

        engine.rebuild_index().unwrap();
        fill(&mut engine);
        assert_eq!(engine.search("words", 50).unwrap().notes.len(), 1);
    }

    #[test]
    #[ignore = "measurement: run in release with --nocapture"]
    fn indexing_5000() {
        let (notes, data) = setup("measure", &[]);
        for i in 0..5000 {
            let text = format!(
                "# Title\n\n[[note {}]] and [[note {}|other]]\n{}",
                (i + 1) % 5000,
                (i * 7) % 5000,
                "Some words in a line.\n".repeat(230)
            );
            notes.write(&format!("f{}/note {i}.md", i % 50), &text);
        }
        for run in ["first", "second"] {
            let start = Instant::now();
            let mut engine = open(&notes, &data);
            println!("{run} open: {:?}", start.elapsed());
            let (start, mut longest) = (Instant::now(), Duration::ZERO);
            while engine.indexing() {
                let turn = Instant::now();
                engine.index();
                longest = longest.max(turn.elapsed());
            }
            println!(
                "{run} indexing: {:?}, longest turn {longest:?}",
                start.elapsed()
            );
            let start = Instant::now();
            let found = linking(&mut engine, "f1/note 1.md").len();
            println!("backlinks: {:?}, {found} found", start.elapsed());
            for depth in [1, 2] {
                let start = Instant::now();
                let graph = engine.graph("f1/note 1.md", depth).unwrap();
                let spent = start.elapsed();
                let Counted::Ready { value } = graph else {
                    panic!("still counting");
                };
                println!("graph {depth}: {spent:?}, {} notes", value.nodes.len());
            }
            // Common, rare and absent; three letters or more, then fewer.
            for query in ["words in a", "note 4999", "zzzz", "in", "zz"] {
                let start = Instant::now();
                let found = engine.search(query, 50).unwrap().notes.len();
                println!("search {query:?}: {:?}, {found} found", start.elapsed());
            }
            let size = fs::metadata(index_file(&data)).unwrap().len();
            println!("index file: {} MB", size / 1_000_000);
        }
    }
}
