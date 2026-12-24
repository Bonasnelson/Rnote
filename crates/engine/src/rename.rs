//! Renaming a note: the file, then every link the change of name would lead
//! elsewhere. The plan is on disk before anything moves, so that a rename cut
//! short is finished at the next start.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{
    contract::{
        Counted, EngineError, Failure, LinkStatus, NameError, NoteVersion, Progress, Renamed,
    },
    folder::{Folder, io_error},
    history::History,
    index::Index,
    links::{self, Names, name_key},
    names::check_name,
    note, relate,
    watch::Watch,
    write,
};

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Plan {
    pub from: String,
    pub to: String,
    /// The notes still to rewrite.
    pub notes: Vec<Planned>,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Planned {
    pub path: String,
    /// The text the rewrite was counted on; a note that has changed is left alone.
    pub version: String,
}

/// Where the plan of a rename under way is kept.
pub(crate) fn record(data: &Path, folder: &Folder) -> PathBuf {
    data.join(folder.id()).join("rename.json")
}

pub(crate) fn store(record: &Path, plan: &Plan) -> Result<(), EngineError> {
    let bytes = serde_json::to_vec(plan).map_err(|error| io_error(error.into()))?;
    if let Some(parent) = record.parent() {
        fs::create_dir_all(parent).map_err(io_error)?;
    }
    write::overwrite(record, &bytes).map_err(io_error)
}

/// The rename the app did not get to the end of, if there is one.
pub(crate) fn unfinished(record: &Path) -> Option<Plan> {
    let bytes = fs::read(record).ok()?;
    let plan = serde_json::from_slice(&bytes).ok();
    if plan.is_none() {
        drop_record(record);
    }
    plan
}

fn drop_record(record: &Path) {
    if let Err(error) = fs::remove_file(record) {
        eprintln!("the plan of a finished rename was not removed: {error}");
    }
}

fn folder_part(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

fn name_part(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or_default()
}

/// A name without the `.md` it may end in, and that ending.
fn split_md(name: &str) -> (&str, &str) {
    match name.len().checked_sub(3) {
        Some(end)
            if name
                .get(end..)
                .is_some_and(|e| e.eq_ignore_ascii_case(".md")) =>
        {
            name.split_at(end)
        }
        _ => (name, ""),
    }
}

fn same(one: &str, other: &str) -> bool {
    one.to_lowercase() == other.to_lowercase()
}

/// The note at `path` and where `new_path` would put it, as spelled on disk. A
/// rename keeps a note in its folder and never takes another note's place.
pub(crate) fn check(
    folder: &Folder,
    path: &str,
    new_path: &str,
) -> Result<(String, String), EngineError> {
    let file = folder.note_path(path)?;
    if !fs::metadata(&file).map_err(io_error)?.is_file() {
        return Err(EngineError::NotFound);
    }
    let mut names = folder.note_names()?.into_iter().map(|note| note.path);
    let from = names
        .find(|known| same(known, path))
        .ok_or(EngineError::NotFound)?;
    let own = folder_part(&from);
    let name = name_part(new_path);
    check_name(split_md(name).0)
        .map_err(|reason: NameError| EngineError::InvalidName { reason })?;
    if !same(folder_part(new_path), own) {
        return Err(EngineError::Other {
            message: "a rename keeps the note in its folder".to_owned(),
        });
    }
    let to = if own.is_empty() {
        name.to_owned()
    } else {
        format!("{own}/{name}")
    };
    let new_file = folder.note_path(&to)?;
    if !same(&from, &to) && new_file.symlink_metadata().is_ok() {
        return Err(EngineError::AlreadyExists);
    }
    Ok((from, to))
}

/// What a rename means for the links: the notes there are before and after it.
struct Change {
    from: String,
    to: String,
    before: Names,
    after: Names,
}

impl Change {
    /// `notes` may hold the renamed note under either name, or neither.
    fn new<'a>(notes: impl Iterator<Item = &'a str>, from: &str, to: &str) -> Self {
        let others: Vec<&str> = notes
            .filter(|path| !same(path, from) && !same(path, to))
            .collect();
        Self {
            before: Names::new(others.iter().copied().chain([from])),
            after: Names::new(others.iter().copied().chain([to])),
            from: from.to_owned(),
            to: to.to_owned(),
        }
    }

    /// `text`, of the note at `note`, with each link leading where it did, or
    /// `None` if none has to change.
    fn rewrite(&self, note: &str, text: &str) -> Option<String> {
        let renamed = same(note, &self.from) || same(note, &self.to);
        let (was_at, is_at) = if renamed {
            (self.from.as_str(), self.to.as_str())
        } else {
            (note, note)
        };
        let mut new = text.to_owned();
        // Those of the front matter come first; `links::find` takes the body's.
        let mut places = relate::front_names(text);
        places.extend(links::find(text).into_iter().map(|link| link.name));
        // From the end, so that the places of the links before stay right.
        for place in places.iter().rev() {
            let written = &text[place.clone()];
            if written.is_empty() {
                continue;
            }
            let was = self.before.resolve(was_at, written);
            if was.status != LinkStatus::Found {
                continue;
            }
            let moved = same(&was.path, &self.from);
            let meant = if moved { &self.to } else { &was.path };
            if !moved && same(&self.after.resolve(is_at, written).path, meant) {
                continue;
            }
            let replacement = self.written(is_at, written, meant);
            if replacement != written {
                new.replace_range(place.clone(), &replacement);
            }
        }
        (new != text).then_some(new)
    }

    /// How to write a link in the note at `at` so that it leads to `meant`: the
    /// bare name if that gets there, and otherwise the path from the top.
    fn written(&self, at: &str, old: &str, meant: &str) -> String {
        let (stem, _) = split_md(meant);
        let name = name_part(stem);
        let (_, ending) = split_md(old);
        if !old.contains('/') && same(&self.after.resolve(at, name).path, meant) {
            format!("{name}{ending}")
        } else if stem.contains('/') {
            format!("{stem}{ending}")
        } else {
            format!("/{stem}{ending}")
        }
    }
}

/// The notes whose links the rename changes, by their path before it.
pub(crate) fn linking(
    folder: &Folder,
    watch: &Watch,
    index: &Index,
    from: &str,
    to: &str,
) -> Counted<Vec<Planned>> {
    let sources = index.counted(|index| {
        let mut found = index.named(&name_key(from))?;
        found.extend(index.named(&name_key(to))?);
        let mut found: Vec<String> = found.into_iter().map(|link| link.0).collect();
        found.extend(index.related()?);
        Ok(found)
    });
    let sources = match sources {
        Counted::Ready { value } => value,
        Counted::Counting => return Counted::Counting,
        Counted::Failed { reason } => return Counted::Failed { reason },
    };
    if from == to {
        return Counted::Ready { value: Vec::new() };
    }
    let candidates: BTreeMap<String, String> = sources
        .into_iter()
        .chain([from.to_owned()])
        .map(|path| (path.to_lowercase(), path))
        .collect();
    let change = Change::new(watch.notes().map(|note| note.0), from, to);
    let value = candidates
        .into_values()
        .filter_map(|path| match note::read(folder, &path) {
            Ok(note) => change.rewrite(&path, &note.text).map(|_| Planned {
                path,
                version: note.version,
            }),
            // Gone since it was indexed.
            Err(EngineError::NotFound) => None,
            // Named as not updated when the rename reaches it.
            Err(_) => Some(Planned {
                path,
                version: String::new(),
            }),
        })
        .collect();
    Counted::Ready { value }
}

fn move_note(folder: &Folder, from: &str, to: &str) -> Result<(), EngineError> {
    let (old, new) = (folder.note_path(from)?, folder.note_path(to)?);
    // A change of letter case finds the one file under both names.
    if !same(from, to) {
        match (
            old.symlink_metadata().is_ok(),
            new.symlink_metadata().is_ok(),
        ) {
            (true, false) => {}
            // Moved before the rename was cut short.
            (false, true) => return Ok(()),
            (true, true) => return Err(EngineError::AlreadyExists),
            (false, false) => return Err(EngineError::NotFound),
        }
    }
    write::retry(|| write::rename_new(&old, &new)).map_err(io_error)
}

fn rewrite_note(
    folder: &Folder,
    watch: &mut Watch,
    index: &mut Index,
    change: &Change,
    planned: &Planned,
    history: &History,
) -> Result<Option<String>, EngineError> {
    let current = note::read(folder, &planned.path)?;
    let Some(text) = change.rewrite(&planned.path, &current.text) else {
        return Ok(None);
    };
    if current.version != planned.version {
        return Err(EngineError::Conflict {
            version: current.version,
            their_copy: None,
        });
    }
    history.replacing(&planned.path, &current.text, &text);
    let saved = note::save(folder, &planned.path, &text, &current.version)?;
    watch.rewritten(&planned.path, &text, &saved.version);
    index.read_again(folder, &planned.path);
    Ok(Some(saved.version))
}

/// Moves the file unless it has moved, rewrites the planned notes (by their path
/// after the rename), and drops the plan.
pub(crate) fn finish(
    folder: &Folder,
    watch: &mut Watch,
    index: &mut Index,
    history: &History,
    record: &Path,
    mut plan: Plan,
    mut progress: impl FnMut(Progress),
) -> Result<Renamed, EngineError> {
    let notes = plan.notes.clone();
    let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
    let total = count(notes.len());
    progress(Progress { done: 0, total });
    if let Err(error) = move_note(folder, &plan.from, &plan.to) {
        drop_record(record);
        return Err(error);
    }
    watch.moved(&plan.from, &plan.to);
    index.remove(&plan.from);
    index.read_again(folder, &plan.to);
    if let Err(error) = history.moved(&plan.from, &plan.to) {
        eprintln!("the earlier texts of a renamed note stayed behind: {error}");
    }

    let change = Change::new(watch.notes().map(|note| note.0), &plan.from, &plan.to);
    let (mut updated, mut failed) = (Vec::new(), Vec::new());
    for (done, note) in notes.into_iter().enumerate() {
        match rewrite_note(folder, watch, index, &change, &note, history) {
            Ok(version) => {
                updated.extend(version.map(|version| NoteVersion {
                    path: note.path.clone(),
                    version,
                }));
                // Never looked at again, even if the app stops now: its new
                // links could be read as old ones.
                plan.notes.retain(|left| left.path != note.path);
                if let Err(error) = store(record, &plan) {
                    eprintln!("the plan of a rename was not updated: {error:?}");
                }
            }
            Err(reason) => failed.push(Failure {
                path: note.path,
                reason,
            }),
        }
        progress(Progress {
            done: count(done + 1),
            total,
        });
    }
    drop_record(record);
    Ok(Renamed {
        path: plan.to,
        updated,
        failed,
    })
}
