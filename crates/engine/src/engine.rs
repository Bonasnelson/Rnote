//! The open notes folder and what the app does with it. The app's commands and
//! the contract scenarios both go through here.

use crate::{
    automation, canvas,
    contract::*,
    date,
    folder::{Folder, io_error, is_note, is_online_only, unavailable},
    graph, habits,
    image::{self, Pictures},
    index::Index,
    ink,
    links::{Names, name_key},
    media, note, ocr, query, recovery,
    recovery::Recovery,
    recycle::recycle,
    relate, rename, render, scan, searches, single, store, task, types, views,
    watch::{Watch, notifier},
    write,
};
use notify::RecommendedWatcher;
use std::{
    collections::HashSet,
    fs, io,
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
    history: crate::history::History,
    watch: Watch,
    index: Index,
    /// The last rename asked about: what each of its notes held then.
    previewed: Option<rename::Plan>,
    /// Of a rename finished at this start, until the interface has taken it.
    report: Option<Renamed>,
    /// Held only for its notifications, which stop when it is dropped.
    _notifier: Option<RecommendedWatcher>,
}

/// The most notes one search answers with, whatever is asked for.
const MOST_FOUND: u32 = 100;

pub struct Engine {
    /// The app's own folder, outside the notes.
    data: PathBuf,
    /// Called when a scan is worth running.
    changed: Changed,
    open: Option<Open>,
    /// Unsaved text of single files, whatever folder is open.
    files: Recovery,
}

/// Without notifications, changes are still found when the window returns.
fn notifications(changed: &Changed, folder: &Folder) -> Option<RecommendedWatcher> {
    let changed = changed.clone();
    notifier(folder, move || changed())
        .map_err(|error| eprintln!("outside changes are not watched: {error}"))
        .ok()
}

/// For what may fail without undoing a write that already happened.
/// What a page asks for from outside its own text: another note's, or the
/// folder's reference list. Nothing large, and nothing only kept in the cloud.
fn lend(folder: &Folder, names: &Names, from: &str, wanted: render::Wanted) -> Option<String> {
    let small = |path: &str, most: u64| {
        let file = folder.file_path(path).ok()?;
        let found = fs::metadata(&file).ok()?;
        (found.is_file() && found.len() <= most && !is_online_only(&found)).then_some(file)
    };
    match wanted {
        render::Wanted::Note(name) => {
            let to = names.resolve(from, name);
            if to.status != LinkStatus::Found {
                return None;
            }
            small(&to.path, 200_000)?;
            Some(note::read(folder, &to.path).ok()?.text)
        }
        render::Wanted::References => ["references.bib", "References.md"]
            .iter()
            .find_map(|name| fs::read_to_string(small(name, 1_000_000)?).ok()),
    }
}

fn note_failure(result: Answer<()>) {
    if let Err(error) = result {
        eprintln!("an old recovery copy was not removed: {error:?}");
    }
}

impl Engine {
    pub fn new(data: PathBuf, changed: impl Fn() + Send + Sync + 'static) -> Self {
        Self {
            files: Recovery::files(&data),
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
        let mut index = Index::open(&self.data, &folder);
        index.sync(watch.notes());
        self.open = Some(Open {
            recovery: Recovery::new(&self.data, &folder),
            history: crate::history::History::new(&self.data, &folder),
            watch,
            index,
            previewed: None,
            report: None,
            asked: path.to_owned(),
            _notifier: notifications(&self.changed, &folder),
            folder,
        });
        self.finish_rename();
        // Wakes whoever scans, which also does the indexing.
        (self.changed)();
        Ok(info)
    }

    /// Finishes a rename the app did not get to the end of.
    fn finish_rename(&mut self) {
        let Some(open) = &mut self.open else {
            return;
        };
        let record = rename::record(&self.data, &open.folder);
        let Some(plan) = rename::unfinished(&record) else {
            return;
        };
        let from = plan.from.clone();
        let done = rename::finish(
            &open.folder,
            &mut open.watch,
            &mut open.index,
            &open.history,
            &record,
            plan,
            |_| {},
        );
        open.report = Some(done.unwrap_or_else(|reason| Renamed {
            path: from.clone(),
            updated: Vec::new(),
            failed: vec![Failure { path: from, reason }],
        }));
    }

    pub fn list_entries(&mut self) -> Answer<Vec<Entry>> {
        self.within(|open| open.folder.list())
    }

    pub fn excerpts(&mut self, paths: &[String]) -> Answer<Vec<String>> {
        self.within(|open| Ok(open.folder.excerpts(paths)))
    }

    /// The texts of the notes that can be read, without taking them as held by
    /// the window.
    pub fn texts(&mut self, paths: &[String]) -> Answer<Vec<(String, String)>> {
        self.within(|open| {
            Ok((paths.iter())
                .filter_map(|path| {
                    let note = note::read(&open.folder, path).ok()?;
                    Some((path.clone(), note.text))
                })
                .collect())
        })
    }

    pub fn note_names(&mut self) -> Answer<Vec<NoteName>> {
        self.within(|open| open.folder.note_names())
    }

    /// Asks for a scan; what it finds arrives as events.
    pub fn rescan(&mut self) -> Answer<()> {
        let open = self.open()?;
        // Notes that could not be read before may be readable now.
        open.index.sync(open.watch.notes());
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
            // Kept before it is replaced. A save that will be refused replaces nothing.
            if let Ok(old) = note::read(&open.folder, path)
                && old.version == base
                && old.read_only.is_none()
                && old.text != text
            {
                open.history.replacing(path, &old.text, text);
            }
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
                open.index.read_again(&open.folder, path);
                // The app's own change is not one a rename has to step round.
                for note in open.previewed.iter_mut().flat_map(|plan| &mut plan.notes) {
                    if note.path.to_lowercase() == path.to_lowercase() && note.version == base {
                        note.version.clone_from(version);
                    }
                }
                note_failure(open.recovery.saved(path, edit, text));
            }
            result
        })
    }

    pub fn create_note(&mut self, path: &str, text: &str) -> Answer<NoteVersion> {
        self.within(|open| {
            let made = note::create(&open.folder, path, text)?;
            open.watch.holds(path, text, &made.version);
            open.index.read_again(&open.folder, path);
            note_failure(open.recovery.written(path, text));
            Ok(made)
        })
    }

    pub fn save_copy(&mut self, path: &str, text: &str) -> Answer<NoteVersion> {
        self.within(|open| {
            let made = note::save_copy(&open.folder, path, text)?;
            open.watch.holds(&made.path, text, &made.version);
            open.index.read_again(&open.folder, &made.path);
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
        // A full path is a single file's; a note's is relative to its folder.
        if Path::new(path).is_absolute() {
            return self.files.discard(path);
        }
        self.open()?.recovery.discard(path)
    }

    pub fn history(&mut self, path: &str) -> Answer<Vec<HistoryEntry>> {
        self.within(|open| {
            let kept = open.history.list(path).map_err(io_error)?;
            Ok(kept
                .into_iter()
                .map(|(id, size)| HistoryEntry {
                    id: id.to_string(),
                    kept_at: id,
                    size,
                })
                .collect())
        })
    }

    pub fn read_history(&mut self, path: &str, id: &str) -> Answer<HistoryText> {
        self.within(|open| {
            let text = open.history.read(path, id).map_err(io_error)?;
            Ok(HistoryText { text })
        })
    }

    /// Unlike a save, this fails when the copy cannot be written: a restore must
    /// not go on without it.
    pub fn keep_history(&mut self, path: &str) -> Answer<()> {
        self.within(|open| {
            let note = note::read(&open.folder, path)?;
            if note.read_only.is_some() {
                return Err(EngineError::ReadOnly);
            }
            (open.history)
                .keep(path, &note.text, crate::history::now())
                .map_err(io_error)
        })
    }

    pub fn canvases(&mut self) -> Answer<Vec<String>> {
        self.within(|open| canvas::list(&open.folder))
    }

    pub fn read_canvas(&mut self, path: &str) -> Answer<Note> {
        self.within(|open| canvas::read(&open.folder, path))
    }

    pub fn create_canvas(&mut self, path: &str) -> Answer<NoteVersion> {
        self.within(|open| canvas::create(&open.folder, path))
    }

    pub fn save_canvas(&mut self, path: &str, text: &str, base: &str) -> Answer<Saved> {
        self.within(|open| canvas::save(&open.folder, path, text, base))
    }

    /// The events due at `now`.
    pub fn scan(&mut self, now: Instant) -> Vec<Event> {
        let Some(open) = &mut self.open else {
            return Vec::new();
        };
        let was_lost = open.watch.lost();
        let mut events = open.watch.scan(&open.folder, &mut open.recovery, now);
        // The old notifications went with the folder.
        if was_lost && !open.watch.lost() {
            open._notifier = notifications(&self.changed, &open.folder);
        }
        if !events.is_empty() && !open.watch.lost() {
            // The index is brought up to date before the events are sent.
            open.index.sync(open.watch.notes());
            events.splice(0..0, self.index());
        }
        events
    }

    /// Whether there are notes left to index.
    pub fn indexing(&self) -> bool {
        self.open.as_ref().is_some_and(|open| open.index.indexing())
    }

    /// Indexes for a few milliseconds, and says how far the index has got.
    pub fn index(&mut self) -> Option<Event> {
        let open = self.open.as_mut()?;
        if !open.index.indexing() {
            return None;
        }
        let before = open.index.state();
        open.index.turn(&open.folder);
        let after = open.index.state();
        let news = matches!(after, IndexState::Counting { .. }) || after != before;
        news.then_some(Event::IndexProgress(after))
    }

    pub fn index_state(&mut self) -> Answer<IndexState> {
        Ok(self.open()?.index.state())
    }

    pub fn rebuild_index(&mut self) -> Answer<()> {
        let open = self.open()?;
        open.index.rebuild();
        open.index.sync(open.watch.notes());
        (self.changed)();
        Ok(())
    }

    pub fn resolve_links(
        &mut self,
        from: &str,
        targets: &[String],
    ) -> Answer<Counted<Vec<Resolved>>> {
        let open = self.open()?;
        Ok(open.index.counted(|_| {
            let names = Names::new(open.watch.notes().map(|note| note.0));
            Ok(targets.iter().map(|t| names.resolve(from, t)).collect())
        }))
    }

    /// The links to the note at `path` from other notes.
    pub fn backlinks(&mut self, path: &str) -> Answer<Counted<Vec<Backlink>>> {
        let open = self.open()?;
        Ok(open.index.counted(|index| {
            let names = Names::new(open.watch.notes().map(|note| note.0));
            let wanted = path.to_lowercase();
            let mut found = index.named(&name_key(path))?;
            found.retain(|(from, target, _)| {
                from.to_lowercase() != wanted
                    && names.resolve(from, target).path.to_lowercase() == wanted
            });
            Ok(found
                .into_iter()
                .map(|(path, _, at)| Backlink { path, at })
                .collect())
        }))
    }

    /// Where the note at `path` links to, each place once, itself left out.
    pub fn outgoing_links(&mut self, path: &str) -> Answer<Counted<Vec<Resolved>>> {
        let open = self.open()?;
        Ok(open.index.counted(|index| {
            let names = Names::new(open.watch.notes().map(|note| note.0));
            let mut seen = HashSet::from([path.to_lowercase()]);
            let targets = index.targets(path)?.into_iter();
            Ok(targets
                .map(|target| names.resolve(path, &target))
                .filter(|to| seen.insert(to.path.to_lowercase()))
                .collect())
        }))
    }

    /// The notes up to two links away from the one at `path`, and the links
    /// between them.
    pub fn graph(&mut self, path: &str, depth: u8) -> Answer<Counted<Graph>> {
        let open = self.open()?;
        Ok(open.index.counted(|index| {
            let names = Names::new(open.watch.notes().map(|note| note.0));
            // shortcut: resolves every link of the folder each time; keep the
            // resolved pairs in the index if a large folder makes this slow.
            let links = index.all_links()?;
            Ok(graph::around(&names, &links, path, depth.clamp(1, 2)))
        }))
    }

    pub fn full_graph(&mut self) -> Answer<Counted<Graph>> {
        let open = self.open()?;
        Ok(open.index.counted(|index| {
            let names = Names::new(open.watch.notes().map(|note| note.0));
            let links = index.all_links()?;
            let notes = open.watch.notes().map(|note| note.0);
            Ok(graph::whole(&names, &links, notes))
        }))
    }

    /// Wiki links are read as written in the note at `path`.
    pub fn render(&mut self, path: &str, text: &str) -> Answer<String> {
        let open = self.open()?;
        let names = Names::new(open.watch.notes().map(|note| note.0));
        let mut pictures = Pictures::new(&open.folder, path);
        Ok(render::render(
            text,
            |target| Some(names.resolve(path, target)),
            |address| pictures.data(address),
            |address| media::address(&open.folder, path, address),
            |wanted| lend(&open.folder, &names, path, wanted),
        ))
    }

    /// The note as one HTML page that needs no other file.
    pub fn export_page(&mut self, path: &str, text: &str) -> Answer<String> {
        let open = self.open()?;
        let names = Names::new(open.watch.notes().map(|note| note.0));
        let mut pictures = Pictures::new(&open.folder, path);
        // A file on its own has nowhere for a wiki link to lead.
        let body = render::render(
            text,
            |_| None,
            |address| pictures.data(address),
            |_| None,
            |wanted| lend(&open.folder, &names, path, wanted),
        );
        let name = Path::new(path).file_stem().unwrap_or_default();
        Ok(render::document(&name.to_string_lossy(), &body))
    }

    /// Writes an exported page where the user chose.
    pub fn write_export(&mut self, page: &str, to: &Path) -> Answer<()> {
        let open = self.open()?;
        let in_folder = to
            .parent()
            .and_then(|parent| fs::canonicalize(parent).ok())
            .is_some_and(|parent| parent.starts_with(open.folder.root()));
        if in_folder
            && to
                .file_name()
                .is_some_and(|n| is_note(&n.to_string_lossy()))
        {
            return Err(EngineError::Other {
                message: "An export cannot be written over a note.".to_owned(),
            });
        }
        // The answer names the file, which the system's own message does not.
        write::overwrite(to, page.as_bytes()).map_err(|error| match error.kind() {
            io::ErrorKind::StorageFull => EngineError::DiskFull,
            _ => EngineError::Other {
                message: format!("{} could not be written. {error}", to.display()),
            },
        })
    }

    pub fn save_image(&mut self, data: &str) -> Answer<String> {
        image::save(&self.open()?.folder, data)
    }

    pub fn save_drawing(&mut self, strokes: &[ink::Stroke]) -> Answer<String> {
        let drawn = ink::svg(strokes)?;
        image::keep(&self.open()?.folder, drawn.as_bytes(), "drawing", "svg")
    }

    /// Keeps a scanned page among the attachments.
    pub fn keep_scan(&mut self, page: &scan::Page) -> Answer<String> {
        image::keep(&self.open()?.folder, &page.bytes, "scan", page.extension)
    }

    pub fn unread_picture(&mut self) -> Option<ocr::Unread> {
        let open = self.open.as_mut()?;
        ocr::unread(&open.folder, &mut open.index)
    }

    pub fn keep_words(&mut self, picture: &ocr::Unread, words: &str) {
        if let Some(open) = &mut self.open {
            ocr::keep(&open.folder, &mut open.index, picture, words);
        }
    }

    /// The open folder, to tell whether it is still the same one later.
    pub fn folder_root(&mut self) -> Answer<PathBuf> {
        Ok(self.open()?.folder.root().to_owned())
    }

    /// Keeps a recording, given as base64, among the attachments.
    pub fn save_recording(&mut self, data: &str) -> Answer<String> {
        media::save_recording(&self.open()?.folder, data)
    }

    /// Keeps a marked copy of the PDF at `path`, given as base64, beside it.
    pub fn save_annotated(&mut self, path: &str, data: &str) -> Answer<String> {
        media::save_annotated(&self.open()?.folder, path, data)
    }

    /// The file and content type behind a preview's address, if it is a PDF,
    /// video or audio file of the open folder.
    pub fn media_file(&mut self, url_path: &str) -> Answer<(PathBuf, &'static str)> {
        media::file(&self.open()?.folder, url_path).ok_or(EngineError::NotFound)
    }

    /// Takes the file the user chose in the dialog.
    pub fn open_file(&mut self, chosen: &Path) -> Answer<Chosen> {
        let real = fs::canonicalize(chosen).map_err(io_error)?;
        if let Some(open) = &self.open
            && let Ok(inside) = real.strip_prefix(open.folder.root())
        {
            let parts: Vec<_> = inside.iter().map(|part| part.to_string_lossy()).collect();
            let path = parts.join("/");
            if open.folder.note_path(&path).is_ok() {
                return Ok(Chosen::Note { path });
            }
        }
        let path = single::pick(&self.data, &real)?;
        Ok(Chosen::File { path })
    }

    pub fn read_file(&mut self, path: &str) -> Answer<OpenedFile> {
        let unsaved = self.files.get(path);
        let note = match single::read(&self.data, path) {
            Ok(note) => Some(note),
            // Gone, with text that was never saved: that is still to be had.
            Err(EngineError::NotFound) if unsaved.is_some() => None,
            Err(error) => return Err(error),
        };
        Ok(OpenedFile { note, unsaved })
    }

    pub fn save_file(&mut self, path: &str, text: &str, base: &str, edit: u32) -> Answer<Saved> {
        let result = single::save(&self.data, path, text, base);
        // As for a note: the text is also written when another program's was kept.
        if matches!(
            result,
            Ok(_)
                | Err(EngineError::Conflict {
                    their_copy: Some(_),
                    ..
                })
        ) {
            note_failure(self.files.saved(path, edit, text));
        }
        result
    }

    pub fn keep_file_unsaved(
        &mut self,
        path: &str,
        text: &str,
        base: &str,
        edit: u32,
    ) -> Answer<()> {
        single::check(&self.data, path)?;
        self.files.keep(path, text, base, edit)
    }

    /// The notes that link to the one at `path`, asked before it is deleted.
    pub fn delete_preview(&mut self, path: &str) -> Answer<Counted<Vec<String>>> {
        Ok(match self.backlinks(path)? {
            Counted::Ready { value } => {
                let mut linking: Vec<String> = value.into_iter().map(|link| link.path).collect();
                // Sorted by note already, so one that links twice is beside itself.
                linking.dedup();
                Counted::Ready { value: linking }
            }
            Counted::Counting => Counted::Counting,
            Counted::Failed { reason } => Counted::Failed { reason },
        })
    }

    /// Moves a note to the Recycle Bin, and drops its recovery copy.
    pub fn delete_note(&mut self, path: &str) -> Answer<()> {
        self.within(|open| {
            let file = open.folder.note_path(path)?;
            // Never a folder, whatever it is named.
            if !fs::metadata(&file).map_err(io_error)?.is_file() {
                return Err(EngineError::NotFound);
            }
            recycle(&file)?;
            open.watch.forget(path);
            open.index.remove(path);
            note_failure(open.recovery.discard(path));
            Ok(())
        })
    }

    /// The notes a rename would rewrite, asked before it.
    pub fn rename_preview(&mut self, path: &str, new_path: &str) -> Answer<Counted<Vec<String>>> {
        self.within(|open| {
            let (from, to) = rename::check(&open.folder, path, new_path)?;
            let linking = rename::linking(&open.folder, &open.watch, &open.index, &from, &to);
            Ok(match linking {
                Counted::Ready { value: notes } => {
                    let value = notes.iter().map(|note| note.path.clone()).collect();
                    open.previewed = Some(rename::Plan { from, to, notes });
                    Counted::Ready { value }
                }
                Counted::Counting => Counted::Counting,
                Counted::Failed { reason } => Counted::Failed { reason },
            })
        })
    }

    /// Renames a note and rewrites the links that lead to it. A note that is
    /// read-only, or changed since it was counted, is named and left alone.
    pub fn rename_note(
        &mut self,
        path: &str,
        new_path: &str,
        progress: impl FnMut(Progress),
    ) -> Answer<Renamed> {
        let data = self.data.clone();
        self.within(|open| {
            let (from, to) = rename::check(&open.folder, path, new_path)?;
            if from == to {
                return Ok(Renamed {
                    path: to,
                    updated: Vec::new(),
                    failed: Vec::new(),
                });
            }
            let linking = rename::linking(&open.folder, &open.watch, &open.index, &from, &to);
            let mut notes = match linking {
                Counted::Ready { value } => value,
                Counted::Counting => {
                    let message = "links are still being counted".to_owned();
                    return Err(EngineError::Other { message });
                }
                Counted::Failed { reason } => {
                    return Err(EngineError::Other { message: reason });
                }
            };
            let previewed = open.previewed.take();
            let previewed = previewed.filter(|plan| plan.from == from && plan.to == to);
            for note in &mut notes {
                let counted = previewed.iter().flat_map(|plan| &plan.notes);
                if let Some(counted) = counted.into_iter().find(|old| old.path == note.path) {
                    note.version.clone_from(&counted.version);
                }
                if note.path == from {
                    note.path.clone_from(&to);
                }
            }
            let plan = rename::Plan { from, to, notes };
            let record = rename::record(&data, &open.folder);
            rename::store(&record, &plan)?;
            rename::finish(
                &open.folder,
                &mut open.watch,
                &mut open.index,
                &open.history,
                &record,
                plan,
                progress,
            )
        })
    }

    pub fn take_rename_report(&mut self) -> Answer<Option<Renamed>> {
        Ok(self.open()?.report.take())
    }

    /// Every note that has a tag, with its tags.
    pub fn note_tags(&mut self) -> Answer<Counted<Vec<NoteTags>>> {
        let open = self.open()?;
        Ok(open.index.counted(Index::tagged))
    }

    /// The folder's note types.
    pub fn note_types(&mut self) -> Answer<TypeList> {
        self.within(|open| types::load(&open.folder))
    }

    pub fn save_note_types(&mut self, types: &[NoteType], base: &str) -> Answer<TypeList> {
        self.within(|open| types::save(&open.folder, types, base))
    }

    /// Every note whose `type` is a defined one, with the properties it has.
    pub fn records(&mut self) -> Answer<Counted<Vec<Record>>> {
        let open = self.open()?;
        let defined = types::load(&open.folder)?.types;
        let names = Names::new(open.watch.notes().map(|note| note.0));
        // This call has no today: a formula that needs it has no value here.
        Ok(open
            .index
            .counted(|index| Ok(relate::records(&defined, index.typed()?, &names, ""))))
    }

    /// The records of one type that the query keeps, in its order.
    pub fn query(&mut self, query: &Query, today: &str) -> Answer<Counted<QueryResult>> {
        let open = self.open()?;
        let defined = types::load(&open.folder)?.types;
        let names = Names::new(open.watch.notes().map(|note| note.0));
        let found = open
            .index
            .counted(|index| Ok(relate::records(&defined, index.typed()?, &names, today)));
        Ok(match found {
            Counted::Ready { value } => Counted::Ready {
                value: query::run(&defined, value, query, today).map_err(store::other)?,
            },
            Counted::Counting => Counted::Counting,
            Counted::Failed { reason } => Counted::Failed { reason },
        })
    }

    pub fn views(&mut self) -> Answer<ViewList> {
        self.within(|open| views::load(&open.folder))
    }

    pub fn save_views(
        &mut self,
        views: &[View],
        dashboards: Option<&[Dashboard]>,
        base: &str,
    ) -> Answer<ViewList> {
        self.within(|open| views::save(&open.folder, views, dashboards, base))
    }

    pub fn searches(&mut self) -> Answer<SearchList> {
        self.within(|open| searches::load(&open.folder))
    }

    pub fn save_searches(&mut self, list: &[SavedSearch], base: &str) -> Answer<SearchList> {
        self.within(|open| searches::save(&open.folder, list, base))
    }

    /// A new note with its type, the values and the type's template.
    pub fn create_record(
        &mut self,
        note_type: &str,
        path: &str,
        values: &[Assignment],
        today: &str,
    ) -> Answer<NoteVersion> {
        let defined = self.within(|open| types::load(&open.folder))?.types;
        let text = types::new_record(&defined, note_type, values, today).map_err(store::other)?;
        let rules = self.rules(&defined)?;
        let text = automation::run(&defined, &rules, None, text, today);
        self.create_note(path, &text)
    }

    pub fn automations(&mut self) -> Answer<AutomationList> {
        let defined = self.within(|open| types::load(&open.folder))?.types;
        self.within(|open| automation::load(&open.folder, &defined))
    }

    pub fn save_automations(&mut self, rules: &[Automation], base: &str) -> Answer<AutomationList> {
        let defined = self.within(|open| types::load(&open.folder))?.types;
        self.within(|open| automation::save(&open.folder, &defined, rules, base))
    }

    fn rules(&mut self, types: &[NoteType]) -> Answer<Vec<Automation>> {
        Ok(self
            .within(|open| automation::load(&open.folder, types))?
            .rules)
    }

    /// Writes one property line of a record, and answers the note as it then is.
    pub fn set_property(
        &mut self,
        path: &str,
        name: &str,
        value: Option<&str>,
        base: Option<&str>,
        today: &str,
    ) -> Answer<Note> {
        let defined = self.within(|open| types::load(&open.folder))?.types;
        let note = self.within(|open| note::read(&open.folder, path))?;
        if note.read_only.is_some() {
            return Err(EngineError::ReadOnly);
        }
        if base.is_some_and(|base| base != note.version) {
            return Err(EngineError::Conflict {
                version: note.version,
                their_copy: None,
            });
        }
        let text =
            types::assigned(&defined, &note.text, name, value, today).map_err(store::other)?;
        if text == note.text {
            return Ok(note);
        }
        let rules = self.rules(&defined)?;
        let text = automation::run(&defined, &rules, Some(&note.text), text, today);
        // Edit number 0: no edit of the interface is saved by this.
        let saved = self.save_note(path, &text, &note.version, 0)?;
        Ok(Note {
            text,
            version: saved.version,
            ..note
        })
    }

    /// Every task of every note.
    pub fn tasks(&mut self) -> Answer<Counted<Vec<Task>>> {
        let open = self.open()?;
        Ok(open.index.counted(|index| Ok(task::all(index.tasks()?))))
    }

    /// Changes the task on line `line`, which must still read `raw`.
    pub fn set_task(
        &mut self,
        path: &str,
        line: u32,
        raw: &str,
        change: &TaskChange,
        today: &str,
    ) -> Answer<Note> {
        let mut note = self.task_note(path, line, raw)?;
        let new = match change {
            TaskChange::After { other } => {
                let id = match other {
                    Some(other) => {
                        if other.path == path && other.line == line {
                            return Err(store::other("A task cannot wait for itself.".into()));
                        }
                        let id = self.identify(other, raw)?;
                        // The other task may be in this note, which has then changed.
                        note = self.task_note(path, line, raw)?;
                        Some(id)
                    }
                    None => None,
                };
                vec![task::after(raw, id.as_deref())]
            }
            change => task::changed(raw, change, today).map_err(store::other)?,
        };
        self.write_task(note, line, &new)
    }

    /// Habit ticks and time entries of the daily notes of these days.
    pub fn logs(&mut self, from: &str, to: &str) -> Answer<Logs> {
        let (first, last) = date::days(from)
            .zip(date::days(to))
            .filter(|(first, last)| (0..=400).contains(&(last - first)))
            .ok_or_else(|| {
                store::other("Ask for at most 400 days, from the earlier date to the later.".into())
            })?;
        self.within(|open| {
            // A day without a note, or with one that cannot be read, holds nothing.
            let days = (first..=last)
                .filter_map(date::written)
                .filter_map(|day| {
                    let note = note::read(&open.folder, &habits::path(&day)).ok()?;
                    habits::day(&day, &note.text)
                })
                .collect();
            Ok(habits::logs(days))
        })
    }

    /// Writes a habit tick or a time entry into the daily note of `date`.
    pub fn log(&mut self, date: &str, change: &LogChange) -> Answer<Note> {
        if date::days(date).is_none() {
            return Err(store::other(format!("\"{date}\" is not a date.")));
        }
        let path = habits::path(date);
        let old = match self.within(|open| note::read(&open.folder, &path)) {
            Ok(note) => Some(note),
            Err(EngineError::NotFound) => None,
            Err(error) => return Err(error),
        };
        // The same start as the interface gives a new daily note.
        let before = old
            .as_ref()
            .map_or_else(|| format!("# {date}\n\n"), |note| note.text.clone());
        let after = habits::changed(&before, change).map_err(store::other)?;
        if after != before {
            match &old {
                Some(note) => {
                    self.save_note(&path, &after, &note.version, 0)?;
                }
                None => {
                    self.create_note(&path, &after)?;
                }
            }
        }
        self.within(|open| note::read(&open.folder, &path))
    }

    /// The note of a task line, if the line is still a task that reads `raw`.
    fn task_note(&mut self, path: &str, line: u32, raw: &str) -> Answer<Note> {
        let note = self.within(|open| note::read(&open.folder, path))?;
        if note.read_only.is_some() {
            return Err(EngineError::ReadOnly);
        }
        if !task::lines(&note.text).contains(&(line, raw)) {
            return Err(EngineError::Conflict {
                version: note.version,
                their_copy: None,
            });
        }
        Ok(note)
    }

    /// The id of `other`, given to it first if it has none, for `waiter` to name.
    fn identify(&mut self, other: &TaskRef, waiter: &str) -> Answer<String> {
        let note = self.task_note(&other.path, other.line, &other.raw)?;
        let waited = task::parse(&other.raw).unwrap_or_default();
        let own = task::parse(waiter).and_then(|task| task.id);
        if own.is_some_and(|own| waited.depends.contains(&own)) {
            return Err(store::other("That task already waits for this one.".into()));
        }
        if let Some(id) = waited.id {
            return Ok(id);
        }
        let key = format!("{}\n{}\n{}", other.path, other.line, other.raw);
        let id = note::version(key.as_bytes())[..6].to_owned();
        self.write_task(note, other.line, &[task::with_id(&other.raw, &id)])?;
        Ok(id)
    }

    /// `note` with `new` in place of line `line`.
    fn write_task(&mut self, note: Note, line: u32, new: &[String]) -> Answer<Note> {
        let mut lines: Vec<&str> = note.text.split('\n').collect();
        let at = line as usize - 1;
        let mut new: Vec<&str> = new.iter().map(String::as_str).collect();
        // Unticked and ticked again: the next one is already there.
        if new.len() == 2 && at > 0 && lines[at - 1] == new[0] {
            new.remove(0);
        }
        lines.splice(at..=at, new);
        let text = lines.join("\n");
        if text == note.text {
            return Ok(note);
        }
        // Edit number 0: no edit of the interface is saved by this.
        let saved = self.save_note(&note.path, &text, &note.version, 0)?;
        Ok(Note {
            text,
            version: saved.version,
            ..note
        })
    }

    /// The notes that hold every word of `query`, with the lines that do.
    pub fn search(&mut self, query: &str, limit: u32) -> Answer<SearchResults> {
        let limit = limit.min(MOST_FOUND) as usize;
        let found = self.open()?.index.search(query, limit);
        found.map_err(|message| EngineError::Other { message })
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
            Call::History { path } => value(engine.history(&path)),
            Call::ReadHistory { path, id } => value(engine.read_history(&path, &id)),
            Call::KeepHistory { path } => value(engine.keep_history(&path)),
            Call::Canvases {} => value(engine.canvases()),
            Call::ReadCanvas { path } => value(engine.read_canvas(&path)),
            Call::CreateCanvas { path } => value(engine.create_canvas(&path)),
            Call::SaveCanvas {
                path,
                text,
                base_version,
            } => value(engine.save_canvas(&path, &text, &base_version)),
            Call::ResolveLinks { from, targets } => value(engine.resolve_links(&from, &targets)),
            Call::Backlinks { path } => value(engine.backlinks(&path)),
            Call::OutgoingLinks { path } => value(engine.outgoing_links(&path)),
            Call::NoteTags {} => value(engine.note_tags()),
            Call::NoteTypes {} => value(engine.note_types()),
            Call::SaveNoteTypes {
                types,
                base_version,
            } => value(engine.save_note_types(&types, &base_version)),
            Call::Records {} => value(engine.records()),
            Call::Query { query, today } => value(engine.query(&query, &today)),
            Call::Views {} => value(engine.views()),
            Call::Automations {} => value(engine.automations()),
            Call::SaveAutomations {
                rules,
                base_version,
            } => value(engine.save_automations(&rules, &base_version)),
            Call::SaveViews {
                views,
                dashboards,
                base_version,
            } => value(engine.save_views(&views, dashboards.as_deref(), &base_version)),
            Call::CreateRecord {
                note_type,
                path,
                values,
                today,
            } => value(engine.create_record(&note_type, &path, &values, &today)),
            Call::SetProperty {
                path,
                name,
                value: given,
                base_version,
                today,
            } => value(engine.set_property(
                &path,
                &name,
                given.as_deref(),
                base_version.as_deref(),
                &today,
            )),
            Call::Logs { from, to } => value(engine.logs(&from, &to)),
            Call::Log { date, change } => value(engine.log(&date, &change)),
            Call::Tasks {} => value(engine.tasks()),
            Call::SetTask {
                path,
                line,
                raw,
                change,
                today,
            } => value(engine.set_task(&path, line, &raw, &change, &today)),
            Call::Searches {} => value(engine.searches()),
            Call::SaveSearches {
                searches,
                base_version,
            } => value(engine.save_searches(&searches, &base_version)),
            Call::IndexState {} => value(engine.index_state()),
            Call::RebuildIndex {} => value(engine.rebuild_index()),
            Call::Search { query, limit } => value(engine.search(&query, limit)),
            Call::DeletePreview { path } => value(engine.delete_preview(&path)),
            Call::DeleteNote { path } => value(engine.delete_note(&path)),
            Call::RenamePreview { path, new_path } => {
                value(engine.rename_preview(&path, &new_path))
            }
            Call::RenameNote { path, new_path } => {
                value(engine.rename_note(&path, &new_path, |_| {}))
            }
            Call::TakeRenameReport {} => value(engine.take_rename_report()),
            Call::Graph { path, depth } => value(engine.graph(&path, depth)),
            Call::FullGraph {} => value(engine.full_graph()),
            Call::Render { path, text } => value(engine.render(&path, &text)),
            Call::SaveImage { data } => value(engine.save_image(&data)),
            Call::ReadFile { path } => value(engine.read_file(&path)),
            Call::KeepFileUnsaved {
                path,
                text,
                base_version,
                edit,
            } => value(engine.keep_file_unsaved(&path, &text, &base_version, edit)),
            Call::SaveFile {
                path,
                text,
                base_version,
                edit,
            } => value(engine.save_file(&path, &text, &base_version, edit)),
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
                            // A dot goes down a level: "0.id" is the first one's id.
                            for (key, field) in capture.unwrap_or_default() {
                                let at = format!("/{}", field.replace('.', "/"));
                                let found = got.pointer(&at).cloned().unwrap_or_default();
                                captured.insert(key, found);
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
                        while engine.indexing() {
                            events.extend(engine.index().iter().map(Event::parts));
                        }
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
    fn scenarios() {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contract/scenarios");
        let mut ran = 0;
        for file in fs::read_dir(directory).unwrap() {
            let text = fs::read_to_string(file.unwrap().path()).unwrap();
            let scenario: Scenario = serde_json::from_str(&text).unwrap();
            run(scenario);
            ran += 1;
        }
        assert!(ran >= 12, "only {ran} scenarios ran");
    }

    #[test]
    fn the_whole_graph_holds_every_note_once_and_marks_missing_ones() {
        let notes = TestDir::new("engine-whole-notes");
        let data = TestDir::new("engine-whole-data");
        notes.write("a.md", "[[b]] [[gone]] [[a]] ![[pic.png]]");
        notes.write("b.md", "[[a]]");
        notes.write("sub/alone.md", "no links");
        notes.write("pic.png", "not really a picture");
        let mut engine = Engine::new(data.0.clone(), || {});
        engine.open_folder(notes.0.to_str().unwrap()).unwrap();
        assert!(matches!(engine.full_graph(), Ok(Counted::Counting)));
        while engine.indexing() {
            engine.index();
        }
        let Ok(Counted::Ready { value }) = engine.full_graph() else {
            panic!("still counting");
        };
        let nodes: Vec<_> = value
            .nodes
            .iter()
            .map(|node| (node.path.as_str(), node.missing))
            .collect();
        assert_eq!(
            nodes,
            [
                ("a.md", false),
                ("sub/alone.md", false),
                ("b.md", false),
                ("gone.md", true),
            ]
        );
        let edges: Vec<_> = value
            .edges
            .iter()
            .map(|edge| (edge.from.as_str(), edge.to.as_str()))
            .collect();
        assert_eq!(
            edges,
            [("a.md", "b.md"), ("a.md", "gone.md"), ("b.md", "a.md")]
        );
    }

    #[test]
    fn an_export_is_one_page_and_writes_over_no_note() {
        let notes = TestDir::new("engine-export-notes");
        let data = TestDir::new("engine-export-data");
        let away = TestDir::new("engine-export-away");
        notes.write("a & b.md", "kept");
        let mut engine = Engine::new(data.0.clone(), || {});
        engine.open_folder(notes.0.to_str().unwrap()).unwrap();
        let page = engine
            .export_page("a & b.md", "# Hi\n\n[[a & b|me]] [w](https://example.com)")
            .unwrap();
        for part in [
            "<!DOCTYPE html>",
            "<meta charset=\"utf-8\">",
            "default-src 'none'; img-src data:; style-src 'unsafe-inline'",
            "<title>a &amp; b</title>",
            "<style>",
            "<h1>Hi</h1>",
            "<p>me <a href=\"https://example.com\">w</a></p>",
        ] {
            assert!(page.contains(part), "{part} is not in {page}");
        }

        let to = away.write("out.html", "old");
        engine.write_export(&page, &to).unwrap();
        assert_eq!(fs::read_to_string(&to).unwrap(), page);

        let locked = away.write("locked.html", "old");
        let mut permissions = fs::metadata(&locked).unwrap().permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&locked, permissions.clone()).unwrap();
        let Err(EngineError::Other { message }) = engine.write_export(&page, &locked) else {
            panic!("a locked file was written");
        };
        assert!(message.contains("locked.html"), "{message}");
        assert_eq!(fs::read_to_string(&locked).unwrap(), "old");
        #[allow(clippy::permissions_set_readonly_false)]
        permissions.set_readonly(false);
        fs::set_permissions(&locked, permissions).unwrap();

        for note in ["a & b.md", "new.MD"] {
            let refused = engine.write_export(&page, &notes.0.join(note));
            assert!(matches!(refused, Err(EngineError::Other { .. })), "{note}");
        }
        assert_eq!(
            fs::read_to_string(notes.0.join("a & b.md")).unwrap(),
            "kept"
        );
        assert!(!notes.0.join("new.MD").exists());

        // Outside the folder a ".md" name is just a file the user chose.
        engine.write_export(&page, &away.0.join("copy.md")).unwrap();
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
    fn a_deleted_note_leaves_no_recovery_copy_and_no_event() {
        let notes = TestDir::new("engine-delete-notes");
        let data = TestDir::new("engine-delete-data");
        notes.write("b.md", "one\n");
        let mut engine = Engine::new(data.0.clone(), || {});
        engine.open_folder(notes.0.to_str().unwrap()).unwrap();
        let version = engine.read_note("b.md").unwrap().version;
        engine.keep_unsaved("b.md", "two\n", &version, 1).unwrap();

        engine.delete_note("b.md").unwrap();

        assert!(!notes.0.join("b.md").exists());
        let mut now = Instant::now();
        for _ in 0..2 {
            now += Duration::from_millis(500);
            assert!(engine.scan(now).is_empty());
        }
        assert!(engine.list_recovery().unwrap().is_empty());
    }

    #[test]
    fn a_note_that_cannot_be_recycled_stays_as_it_was() {
        let notes = TestDir::new("engine-nobin-notes");
        let data = TestDir::new("engine-nobin-data");
        notes.write("no-bin.md", "one\n");
        let mut engine = Engine::new(data.0.clone(), || {});
        engine.open_folder(notes.0.to_str().unwrap()).unwrap();
        engine.keep_unsaved("no-bin.md", "two\n", "v1", 1).unwrap();

        assert!(matches!(
            engine.delete_note("no-bin.md"),
            Err(EngineError::RecycleBinUnavailable)
        ));

        assert_eq!(
            fs::read_to_string(notes.0.join("no-bin.md")).unwrap(),
            "one\n"
        );
        assert_eq!(engine.list_recovery().unwrap().len(), 1);
    }

    #[test]
    fn a_folder_named_like_a_note_is_not_deleted() {
        let notes = TestDir::new("engine-delfolder-notes");
        let data = TestDir::new("engine-delfolder-data");
        notes.write("x.md/kept.md", "one\n");
        let mut engine = Engine::new(data.0.clone(), || {});
        engine.open_folder(notes.0.to_str().unwrap()).unwrap();

        assert!(matches!(
            engine.delete_note("x.md"),
            Err(EngineError::NotFound)
        ));

        assert!(notes.0.join("x.md/kept.md").exists());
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
