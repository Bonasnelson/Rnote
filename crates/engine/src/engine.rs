//! The open notes folder and what the app does with it. The app's commands and
//! the contract scenarios both go through here.

use crate::{
    contract::*,
    folder::{Folder, unavailable},
    note, recovery,
    recovery::Recovery,
    watch::{Watch, notifier},
    write,
};
use notify::RecommendedWatcher;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
    time::Instant,
};

type Answer<T> = Result<T, EngineError>;
type Changed = Arc<dyn Fn() + Send + Sync>;

struct Open {
    folder: Folder,
    /// The path it was opened by, which is what a retry sends again.
    asked: String,
    recovery: Recovery,
    watch: Watch,
    /// Held only for its notifications, which stop when it is dropped.
    _notifier: Option<RecommendedWatcher>,
}

pub struct Engine {
    /// The app's own folder, outside the notes.
    data: PathBuf,
    /// Called when a scan is worth running.
    changed: Changed,
    open: Option<Open>,
}

/// Without notifications, changes are still found when the window returns.
fn notifications(changed: &Changed, folder: &Folder) -> Option<RecommendedWatcher> {
    let changed = changed.clone();
    notifier(folder, move || changed())
        .map_err(|error| eprintln!("outside changes are not watched: {error}"))
        .ok()
}

/// For what may fail without undoing a write that already happened.
fn note_failure(result: Answer<()>) {
    if let Err(error) = result {
        eprintln!("an old recovery copy was not removed: {error:?}");
    }
}

impl Engine {
    pub fn new(data: PathBuf, changed: impl Fn() + Send + Sync + 'static) -> Self {
        Self {
            data,
            changed: Arc::new(changed),
            open: None,
        }
    }

    fn open(&mut self) -> Answer<&mut Open> {
        self.open
            .as_mut()
            .ok_or_else(|| EngineError::FolderUnavailable {
                message: "no folder is open".to_owned(),
            })
    }

    /// Runs `action` on the open folder. A note is only missing if the folder
    /// can still be reached.
    fn within<T>(&mut self, action: impl FnOnce(&mut Open) -> Answer<T>) -> Answer<T> {
        let open = self.open()?;
        action(open).map_err(|error| match (error, fs::read_dir(open.folder.root())) {
            (EngineError::NotFound, Err(gone)) => unavailable(gone),
            (error, _) => error,
        })
    }

    pub fn open_folder(&mut self, path: &str) -> Answer<FolderInfo> {
        // Another folder that fails to open must not leave the last one answering
        // for it. A retry of the same one keeps it, so typing is still kept.
        if self.open.as_ref().is_some_and(|open| open.asked != path) {
            self.open = None;
        }
        let folder = Folder::open(Path::new(path))?;
        write::sweep(&folder);
        let watch = Watch::new(&folder)?;
        let info = folder.info();
        self.open = Some(Open {
            recovery: Recovery::new(&self.data, &folder),
            watch,
            asked: path.to_owned(),
            _notifier: notifications(&self.changed, &folder),
            folder,
        });
        Ok(info)
    }

    pub fn list_entries(&mut self) -> Answer<Vec<Entry>> {
        self.within(|open| open.folder.list())
    }

    pub fn excerpts(&mut self, paths: &[String]) -> Answer<Vec<String>> {
        self.within(|open| Ok(open.folder.excerpts(paths)))
    }

    pub fn note_names(&mut self) -> Answer<Vec<NoteName>> {
        self.within(|open| open.folder.note_names())
    }

    /// Asks for a scan; what it finds arrives as events.
    pub fn rescan(&mut self) -> Answer<()> {
        let open = self.open()?;
        let reached = fs::read_dir(open.folder.root())
            .map(drop)
            .map_err(unavailable);
        // Asked for either way: the scan is what reports a folder that has gone.
        (self.changed)();
        reached
    }

    pub fn pending_recovery(&self) -> Answer<Vec<PendingRecovery>> {
        Ok(recovery::pending(&self.data))
    }

    pub fn read_note(&mut self, path: &str) -> Answer<Note> {
        self.within(|open| {
            let note = note::read(&open.folder, path)?;
            // Text in an unknown encoding is only for show: no copy is made of it.
            if note.read_only != Some(ReadOnlyReason::Encoding) {
                open.watch.holds(path, &note.text, &note.version);
            }
            Ok(note)
        })
    }

    pub fn save_note(&mut self, path: &str, text: &str, base: &str, edit: u32) -> Answer<Saved> {
        self.within(|open| {
            let result = note::save(&open.folder, path, text, base);
            // The text is also in the note when another program's was kept beside it.
            let written = match &result {
                Ok(saved) => Some(&saved.version),
                Err(EngineError::Conflict {
                    version,
                    their_copy: Some(_),
                }) => Some(version),
                Err(_) => None,
            };
            if let Some(version) = written {
                open.watch.holds(path, text, version);
                note_failure(open.recovery.saved(path, edit, text));
            }
            result
        })
    }

    pub fn create_note(&mut self, path: &str, text: &str) -> Answer<NoteVersion> {
        self.within(|open| {
            let made = note::create(&open.folder, path, text)?;
            open.watch.holds(path, text, &made.version);
            note_failure(open.recovery.written(path, text));
            Ok(made)
        })
    }

    pub fn save_copy(&mut self, path: &str, text: &str) -> Answer<NoteVersion> {
        self.within(|open| {
            let made = note::save_copy(&open.folder, path, text)?;
            open.watch.holds(&made.path, text, &made.version);
            Ok(made)
        })
    }

    // The recovery operations work while the folder cannot be reached.

    pub fn keep_unsaved(&mut self, path: &str, text: &str, base: &str, edit: u32) -> Answer<()> {
        self.open()?.recovery.keep(path, text, base, edit)
    }

    pub fn list_recovery(&mut self) -> Answer<Vec<Recovered>> {
        self.open()?.recovery.list()
    }

    pub fn discard_recovery(&mut self, path: &str) -> Answer<()> {
        self.open()?.recovery.discard(path)
    }

    /// The events due at `now`.
    pub fn scan(&mut self, now: Instant) -> Vec<Event> {
        let Some(open) = &mut self.open else {
            return Vec::new();
        };
        let was_lost = open.watch.lost();
        let events = open.watch.scan(&open.folder, &mut open.recovery, now);
        // The old notifications went with the folder.
        if was_lost && !open.watch.lost() {
            open._notifier = notifications(&self.changed, &open.folder);
        }
        events
    }

    /// Whether to scan again soon, with or without a new notification.
    pub fn waiting(&self) -> bool {
        self.open.as_ref().is_some_and(|open| open.watch.waiting())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_dir::TestDir;
    use serde::Serialize;
    use serde_json::{Value, json};
    use std::{
        collections::HashMap,
        fs,
        path::Path,
        sync::atomic::{AtomicUsize, Ordering},
        time::Duration,
    };

    fn value<T: Serialize>(answer: Answer<T>) -> Result<Value, Value> {
        answer.map(|ok| json!(ok)).map_err(|error| json!(error))
    }

    fn call(engine: &mut Engine, call: Call) -> Result<Value, Value> {
        match call {
            Call::OpenFolder { path } => value(engine.open_folder(&path)),
            Call::ListEntries {} => value(engine.list_entries()),
            Call::Excerpts { paths } => value(engine.excerpts(&paths)),
            Call::ReadNote { path } => value(engine.read_note(&path)),
            Call::SaveNote {
                path,
                text,
                base_version,
                edit,
            } => value(engine.save_note(&path, &text, &base_version, edit)),
            Call::CreateNote { path, text } => {
                value(engine.create_note(&path, &text.unwrap_or_default()))
            }
            Call::SaveCopy { path, text } => value(engine.save_copy(&path, &text)),
            Call::KeepUnsaved {
                path,
                text,
                base_version,
                edit,
            } => value(engine.keep_unsaved(&path, &text, &base_version, edit)),
            Call::ListRecovery {} => value(engine.list_recovery()),
            Call::DiscardRecovery { path } => value(engine.discard_recovery(&path)),
            other => panic!("no scenario uses {other:?} yet"),
        }
    }

    /// The fields `expected` lists must be in `actual`; lists match in full.
    fn matches(expected: &Value, actual: &Value) -> bool {
        match (expected, actual) {
            (Value::Object(expected), Value::Object(actual)) => expected
                .iter()
                .all(|(key, value)| matches(value, actual.get(key).unwrap_or(&Value::Null))),
            (Value::Array(expected), Value::Array(actual)) => {
                expected.len() == actual.len()
                    && expected.iter().zip(actual).all(|(e, a)| matches(e, a))
            }
            _ => expected == actual,
        }
    }

    /// Replaces each `"$name"` with what was captured under that name.
    fn filled(value: Value, captured: &HashMap<String, Value>) -> Value {
        match value {
            Value::String(text) => match text.strip_prefix('$') {
                Some(name) => captured[name].clone(),
                None => Value::String(text),
            },
            Value::Array(items) => items.into_iter().map(|v| filled(v, captured)).collect(),
            Value::Object(fields) => fields
                .into_iter()
                .map(|(key, v)| (key, filled(v, captured)))
                .collect(),
            other => other,
        }
    }

    fn run(scenario: Scenario) {
        let name = &scenario.name;
        let notes = TestDir::new(&format!("scenario-{name}-notes"));
        let data = TestDir::new(&format!("scenario-{name}-data"));
        for (path, text) in &scenario.folder.files {
            notes.write(path, text);
        }
        let mut engine = Engine::new(data.0.clone(), || {});
        let folder = json!(notes.0.to_str().unwrap());
        let mut captured = HashMap::from([("FOLDER".to_owned(), folder)]);
        let mut now = Instant::now();
        let mut events = Vec::new();

        for (index, step) in scenario.steps.into_iter().enumerate() {
            let at = format!("{name}, step {}", index + 1);
            match step {
                Step::Call {
                    request,
                    ok,
                    error,
                    capture,
                } => {
                    let request = serde_json::from_value(filled(request, &captured)).unwrap();
                    match (call(&mut engine, request), error) {
                        (Err(got), Some(expected)) => {
                            assert!(matches(&expected, &got), "{at}: {got}");
                        }
                        (Ok(got), None) => {
                            if let Some(expected) = ok {
                                assert!(matches(&expected, &got), "{at}: {got}");
                            }
                            for (key, field) in capture.unwrap_or_default() {
                                captured.insert(key, got[field.as_str()].clone());
                            }
                        }
                        (got, _) => panic!("{at}: {got:?}"),
                    }
                }
                Step::Write { path, text } => {
                    notes.write(&path, &text);
                }
                Step::Remove { path } => fs::remove_file(notes.0.join(path)).unwrap(),
                Step::Event { name, payload } => {
                    for _ in 0..2 {
                        now += Duration::from_millis(500);
                        events.extend(engine.scan(now).iter().map(Event::parts));
                    }
                    assert!(
                        events
                            .iter()
                            .any(|(found, got)| *found == name && matches(&payload, got)),
                        "{at}: {events:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn scenarios_phase1() {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contract/scenarios");
        let mut ran = 0;
        for file in fs::read_dir(directory).unwrap() {
            let text = fs::read_to_string(file.unwrap().path()).unwrap();
            let scenario: Scenario = serde_json::from_str(&text).unwrap();
            if scenario.phase == 1 {
                run(scenario);
                ran += 1;
            }
        }
        assert!(ran >= 8, "only {ran} scenarios ran");
    }

    /// A moved folder raises no notification, so this is how it is noticed.
    #[test]
    fn rescan_of_an_unreachable_folder_still_asks_for_a_scan() {
        let outer = TestDir::new("engine-moved");
        let data = TestDir::new("engine-moved-data");
        outer.write("notes/a.md", "one\n");
        let asked = Arc::new(AtomicUsize::new(0));
        let count = asked.clone();
        let mut engine = Engine::new(data.0.clone(), move || {
            count.fetch_add(1, Ordering::SeqCst);
        });
        let notes = outer.0.join("notes");
        engine.open_folder(notes.to_str().unwrap()).unwrap();

        fs::rename(&notes, outer.0.join("away")).unwrap();
        let before = asked.load(Ordering::SeqCst);

        assert!(matches!(
            engine.rescan(),
            Err(EngineError::FolderUnavailable { .. })
        ));
        assert!(asked.load(Ordering::SeqCst) > before);
        assert!(matches!(
            engine.scan(Instant::now())[..],
            [Event::FolderUnavailable(_)]
        ));
    }

    #[test]
    fn another_folder_that_cannot_open_closes_the_one_before() {
        let notes = TestDir::new("engine-switch-notes");
        let data = TestDir::new("engine-switch-data");
        notes.write("a.md", "one\n");
        let mut engine = Engine::new(data.0.clone(), || {});
        engine.open_folder(notes.0.to_str().unwrap()).unwrap();

        let missing = notes.0.join("missing");
        assert!(engine.open_folder(missing.to_str().unwrap()).is_err());

        assert!(matches!(
            engine.list_entries(),
            Err(EngineError::FolderUnavailable { .. })
        ));
    }

    #[test]
    fn retrying_a_lost_folder_still_keeps_typing() {
        let outer = TestDir::new("engine-retry");
        let data = TestDir::new("engine-retry-data");
        outer.write("notes/a.md", "one\n");
        let mut engine = Engine::new(data.0.clone(), || {});
        let notes = outer.0.join("notes");
        let notes = notes.to_str().unwrap();
        engine.open_folder(notes).unwrap();

        fs::rename(notes, outer.0.join("away")).unwrap();
        assert!(engine.open_folder(notes).is_err());

        engine.keep_unsaved("a.md", "two\n", "v1", 1).unwrap();
        assert_eq!(engine.list_recovery().unwrap().len(), 1);
    }

    #[test]
    fn unreachable_folder_is_not_a_missing_note() {
        let notes = TestDir::new("engine-gone-notes");
        let data = TestDir::new("engine-gone-data");
        notes.write("a.md", "one\n");
        let mut engine = Engine::new(data.0.clone(), || {});
        engine.open_folder(notes.0.to_str().unwrap()).unwrap();
        let version = engine.read_note("a.md").unwrap().version;

        fs::remove_dir_all(&notes.0).unwrap();

        assert!(matches!(
            engine.save_note("a.md", "two\n", &version, 1),
            Err(EngineError::FolderUnavailable { .. })
        ));
        assert!(matches!(
            engine.read_note("a.md"),
            Err(EngineError::FolderUnavailable { .. })
        ));
        // Typing is still kept.
        engine.keep_unsaved("a.md", "two\n", &version, 2).unwrap();
        assert_eq!(engine.list_recovery().unwrap().len(), 1);
    }
}
