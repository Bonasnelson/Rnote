//! The notes folder: what is in it and which paths stay inside it.

use crate::{
    contract::{EngineError, Entry, EntryKind, FolderInfo, NoteName},
    excerpt::{HEAD, excerpt},
};
use sha2::{Digest, Sha256};
use std::{
    cell::RefCell,
    collections::HashMap,
    fs::{self, File, Metadata},
    io::{self, Read},
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
};

pub(crate) fn io_error(error: io::Error) -> EngineError {
    match error.kind() {
        io::ErrorKind::NotFound => EngineError::NotFound,
        io::ErrorKind::StorageFull => EngineError::DiskFull,
        io::ErrorKind::AlreadyExists => EngineError::AlreadyExists,
        _ => EngineError::Other {
            message: error.to_string(),
        },
    }
}

pub(crate) fn unavailable(error: io::Error) -> EngineError {
    EngineError::FolderUnavailable {
        message: error.to_string(),
    }
}

pub(crate) fn is_hidden(metadata: &Metadata) -> bool {
    const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
    metadata.file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0
}

/// Reading an online-only cloud file would download it.
pub(crate) fn is_online_only(metadata: &Metadata) -> bool {
    const OFFLINE: u32 = 0x1000;
    const RECALL_ON_OPEN: u32 = 0x40000;
    const RECALL_ON_DATA_ACCESS: u32 = 0x400000;
    metadata.file_attributes() & (OFFLINE | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS) != 0
}

/// A Windows file time counts 100 ns steps from 1601.
fn unix_millis(file_time: u64) -> i64 {
    (file_time / 10_000) as i64 - 11_644_473_600_000
}

pub(crate) fn is_note(name: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
}

/// A canonical path as people write it, without the `\\?\` Windows adds.
pub(crate) fn plain(path: &Path) -> String {
    let full = path.to_string_lossy();
    match full.strip_prefix(r"\\?\UNC\") {
        Some(share) => format!(r"\\{share}"),
        None => full.strip_prefix(r"\\?\").unwrap_or(&full).to_owned(),
    }
}

pub struct Folder {
    /// Canonical, so in the `\\?\` form that takes paths over 260 characters.
    root: PathBuf,
    /// Excerpts by path, with the size and write time they were read at.
    excerpts: RefCell<HashMap<String, (u64, u64, String)>>,
}

impl Folder {
    pub fn open(path: &Path) -> Result<Self, EngineError> {
        let root = fs::canonicalize(path).map_err(unavailable)?;
        // Also fails for a file and for a folder that may not be read.
        fs::read_dir(&root).map_err(unavailable)?;
        Ok(Self {
            root,
            excerpts: RefCell::default(),
        })
    }

    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    pub fn info(&self) -> FolderInfo {
        let path = plain(&self.root);
        let name = match self.root.file_name() {
            Some(name) => name.to_string_lossy().into_owned(),
            None => path.clone(),
        };
        FolderInfo { path, name }
    }

    /// Names this folder's index and recovery data.
    pub fn id(&self) -> String {
        let key = self.root.to_string_lossy().to_lowercase();
        Sha256::digest(key.as_bytes())
            .iter()
            .take(8)
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    /// Notes and folders, sorted by path without case. Hidden and dot entries,
    /// junctions and symbolic links are left out.
    pub fn list(&self) -> Result<Vec<Entry>, EngineError> {
        let mut entries = Vec::new();
        walk(&self.root, "", &mut |path, kind, metadata| {
            let note = kind == EntryKind::Note;
            entries.push(Entry {
                modified: note.then(|| unix_millis(metadata.last_write_time())),
                path,
                kind,
            });
        })
        .map_err(unavailable)?;
        entries.sort_by_cached_key(|entry| entry.path.to_lowercase());
        Ok(entries)
    }

    /// The first lines of each note, one for each path asked. Empty for a path
    /// that leads outside the folder or cannot be read.
    pub fn excerpts(&self, paths: &[String]) -> Vec<String> {
        paths
            .iter()
            .map(|path| {
                let found = self.note_path(path).and_then(|full| {
                    let metadata = fs::metadata(&full).map_err(io_error)?;
                    Ok(self.excerpt_of(path, &full, &metadata))
                });
                found.unwrap_or_default()
            })
            .collect()
    }

    /// Read again only when the size or write time changed.
    fn excerpt_of(&self, path: &str, full: &Path, metadata: &Metadata) -> String {
        if is_online_only(metadata) {
            return String::new();
        }
        let seen = (metadata.file_size(), metadata.last_write_time());
        if let Some((size, written, text)) = self.excerpts.borrow().get(path)
            && (*size, *written) == seen
        {
            return text.clone();
        }
        let mut head = Vec::new();
        let read = File::open(full).and_then(|file| file.take(HEAD as u64).read_to_end(&mut head));
        // A file another program holds is tried again next time.
        if read.is_err() {
            return String::new();
        }
        let name = full.file_stem().unwrap_or_default();
        let text = excerpt(&head, &name.to_string_lossy());
        self.excerpts
            .borrow_mut()
            .insert(path.to_owned(), (seen.0, seen.1, text.clone()));
        text
    }

    /// Every note with the name it is linked by, in the order of `list`.
    pub fn note_names(&self) -> Result<Vec<NoteName>, EngineError> {
        let notes = self.list()?.into_iter();
        Ok(notes
            .filter(|entry| entry.kind == EntryKind::Note)
            .map(|entry| {
                let file = entry.path.rsplit('/').next().unwrap_or_default();
                // `list` only takes names ending in ".md", in any case.
                let name = file[..file.len() - 3].to_owned();
                NoteName {
                    name,
                    path: entry.path,
                }
            })
            .collect())
    }

    /// The full path of a note, refused unless it stays inside the folder.
    /// The note itself need not exist.
    pub fn note_path(&self, relative: &str) -> Result<PathBuf, EngineError> {
        self.inner_path(relative, true)
    }

    /// The same for any file, such as a picture.
    pub(crate) fn file_path(&self, relative: &str) -> Result<PathBuf, EngineError> {
        self.inner_path(relative, false)
    }

    fn inner_path(&self, relative: &str, note: bool) -> Result<PathBuf, EngineError> {
        let parts: Vec<&str> = relative.split('/').collect();
        if parts
            .iter()
            .any(|part| matches!(*part, "" | "." | "..") || part.contains(['\\', ':']))
        {
            return Err(EngineError::OutsideFolder);
        }
        if parts.iter().any(|part| part.starts_with('.'))
            || (note && !parts.last().is_some_and(|name| is_note(name)))
        {
            return Err(EngineError::NotFound);
        }

        let mut path = self.root.clone();
        let mut existing = self.root.clone();
        for part in parts {
            path.push(part);
            match fs::symlink_metadata(&path) {
                // True for symbolic links and junctions, not for cloud placeholders.
                Ok(found) if found.file_type().is_symlink() => {
                    return Err(EngineError::OutsideFolder);
                }
                Ok(found) if is_hidden(&found) => return Err(EngineError::NotFound),
                Ok(_) => existing.clone_from(&path),
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(io_error(error)),
            }
        }
        // Short names and other redirects are judged by where they really lead.
        let real = fs::canonicalize(&existing).map_err(io_error)?;
        let inside = real
            .strip_prefix(&self.root)
            .map_err(|_| EngineError::OutsideFolder)?;
        if inside
            .components()
            .any(|part| part.as_os_str().to_string_lossy().starts_with('.'))
        {
            return Err(EngineError::NotFound);
        }
        Ok(path)
    }
}

/// Hands `found` each note and folder below `directory`, with what is known of it.
pub(crate) fn walk(
    directory: &Path,
    prefix: &str,
    found: &mut dyn FnMut(String, EntryKind, &Metadata),
) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        // A name that is not valid Unicode could not be sent back to us.
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let (kind, metadata) = (entry.file_type()?, entry.metadata()?);
        if name.starts_with('.') || kind.is_symlink() || is_hidden(&metadata) {
            continue;
        }
        let path = format!("{prefix}{name}");
        if kind.is_dir() {
            // shortcut: an unreadable subfolder is listed as empty; report it if users hit this.
            let _ = walk(&entry.path(), &format!("{path}/"), found);
            found(path, EntryKind::Folder, &metadata);
        } else if is_note(&name) {
            found(path, EntryKind::Note, &metadata);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{contract::EntryKind, contract::NameError, names::check_name, test_dir::TestDir};
    use std::process::Command;

    fn run(program: &str, args: &[&std::ffi::OsStr]) {
        let status = Command::new(program).args(args).output().unwrap().status;
        assert!(status.success(), "{program} {args:?}");
    }

    fn junction(link: &Path, target: &Path) {
        run(
            "cmd",
            &[
                "/C".as_ref(),
                "mklink".as_ref(),
                "/J".as_ref(),
                link.as_ref(),
                target.as_ref(),
            ],
        );
    }

    fn listed(folder: &Folder) -> Vec<(String, EntryKind)> {
        folder
            .list()
            .unwrap()
            .into_iter()
            .map(|e| (e.path, e.kind))
            .collect()
    }

    #[test]
    fn card_text_is_read_only_when_asked() {
        let dir = TestDir::new("cards");
        let note = dir.write("a.md", "# One");
        let away = dir.write("sub/b.md", "not to be read");
        run("attrib", &["+o".as_ref(), away.as_ref()]);
        dir.write("z.md", &format!("{}late", " ".repeat(HEAD)));
        let folder = Folder::open(&dir.0).unwrap();
        let list = folder.list().unwrap();
        assert!(list[0].modified.unwrap() > 1_700_000_000_000);
        assert_eq!(list[1].modified, None);

        let asked = ["a.md", "sub/b.md", "z.md", "gone.md", "../a.md", "sub"].map(String::from);
        assert_eq!(folder.excerpts(&asked), ["One", "", "", "", "", ""]);

        // Same size and time: the file is not read again.
        let one = |folder: &Folder| folder.excerpts(&asked[..1]).remove(0);
        let written = fs::metadata(&note).unwrap().modified().unwrap();
        fs::write(&note, "# Two").unwrap();
        let file = File::options().write(true).open(&note).unwrap();
        file.set_modified(written).unwrap();
        drop(file);
        assert_eq!(one(&folder), "One");
        fs::write(&note, "# Three").unwrap();
        assert_eq!(one(&folder), "Three");
    }

    #[test]
    #[ignore = "measurement: run in release with --nocapture"]
    fn listing_5000() {
        let dir = TestDir::new("listing");
        let text = format!("# Title\n\n{}", "Some words in a line.\n".repeat(230));
        for i in 0..5000 {
            dir.write(&format!("f{}/note {i}.md", i % 50), &text);
        }
        let folder = Folder::open(&dir.0).unwrap();
        for run in ["first", "second"] {
            let start = std::time::Instant::now();
            let list = folder.list().unwrap();
            println!(
                "{run} listing: {:?}, {} entries",
                start.elapsed(),
                list.len()
            );
        }
        let screen: Vec<String> = (0..30).map(|i| format!("f{i}/note {i}.md")).collect();
        let start = std::time::Instant::now();
        let texts = folder.excerpts(&screen);
        println!("card text listing: {:?}, 30 notes", start.elapsed());
        assert!(texts.iter().all(|text| !text.is_empty()));
    }

    #[test]
    fn skips_hidden_and_dot() {
        let dir = TestDir::new("skips");
        let outside = TestDir::new("skips-outside");
        outside.write("secret.md", "");
        for file in [
            "b.md",
            "A.MD",
            "sub/c.md",
            ".obsidian/x.md",
            ".hidden.md",
            "image.png",
        ] {
            dir.write(file, "");
        }
        let hidden = dir.write("h.md", "");
        run("attrib", &["+h".as_ref(), hidden.as_ref()]);
        junction(&dir.0.join("linked"), &outside.0);

        let folder = Folder::open(&dir.0).unwrap();

        let note = |p: &str| (p.to_owned(), EntryKind::Note);
        assert_eq!(
            listed(&folder),
            [
                note("A.MD"),
                note("b.md"),
                ("sub".to_owned(), EntryKind::Folder),
                note("sub/c.md")
            ]
        );
        let names: Vec<(String, String)> = folder
            .note_names()
            .unwrap()
            .into_iter()
            .map(|n| (n.name, n.path))
            .collect();
        let named = |name: &str, path: &str| (name.to_owned(), path.to_owned());
        assert_eq!(
            names,
            [
                named("A", "A.MD"),
                named("b", "b.md"),
                named("c", "sub/c.md")
            ]
        );
        assert_eq!(
            folder.info().name,
            dir.0.file_name().unwrap().to_str().unwrap()
        );
        assert!(!folder.info().path.starts_with(r"\\?\"));
    }

    #[test]
    fn refuses_outside_paths() {
        let dir = TestDir::new("outside");
        let other = TestDir::new("outside-other");
        other.write("secret.md", "");
        dir.write("a.md", "");
        dir.write(".obsidian/x.md", "");
        junction(&dir.0.join("linked"), &other.0);
        let folder = Folder::open(&dir.0).unwrap();

        for path in [
            "../a.md",
            "sub/../../a.md",
            "/a.md",
            r"..\a.md",
            "C:/a.md",
            "a.md:x.md",
            "linked/secret.md",
            "linked/new.md",
            "",
            "sub//a.md",
            "./a.md",
        ] {
            assert_eq!(
                folder.note_path(path),
                Err(EngineError::OutsideFolder),
                "{path}"
            );
        }
        for path in [".obsidian/x.md", ".new.md", "a.txt", "sub"] {
            assert_eq!(folder.note_path(path), Err(EngineError::NotFound), "{path}");
        }
        assert!(folder.note_path("a.md").unwrap().ends_with("a.md"));
        assert!(
            folder
                .note_path("new/deeper/b.md")
                .unwrap()
                .ends_with(r"new\deeper\b.md")
        );
    }

    #[test]
    fn rejects_bad_names() {
        let character = |c: &str| {
            Err(NameError::Character {
                character: c.to_owned(),
            })
        };
        for c in [
            "#", "[", "]", "^", "|", "?", "*", "<", ">", ":", "\"", "/", "\\", "\t",
        ] {
            assert_eq!(check_name(&format!("a{c}b")), character(c), "{c:?}");
        }
        assert_eq!(check_name(".draft"), character("."));
        for name in ["CON", "nul", "Com1", "LPT9", "aux.backup", "con "] {
            assert_eq!(check_name(name), Err(NameError::Reserved), "{name}");
        }
        for name in ["a.", "a "] {
            assert_eq!(
                check_name(name),
                Err(NameError::TrailingDotOrSpace),
                "{name}"
            );
        }
        assert_eq!(check_name(""), Err(NameError::Empty));
        // With ".md" added, 252 units is the longest name Windows takes.
        assert_eq!(check_name(&"a".repeat(253)), Err(NameError::TooLong));
        assert_eq!(check_name(&"a".repeat(252)), Ok(()));
        for name in ["Console", "COM", "Über 日本 🌱", "a.b (my copy)"] {
            assert_eq!(check_name(name), Ok(()), "{name}");
        }
    }

    #[test]
    fn two_folders_get_two_ids() {
        let one = TestDir::new("id-one");
        let two = TestDir::new("id-two");
        let id = |p: &Path| Folder::open(p).unwrap().id();

        assert_ne!(id(&one.0), id(&two.0));
        let shouted = PathBuf::from(one.0.to_str().unwrap().to_uppercase());
        assert_eq!(id(&one.0), id(&shouted));
        assert!(matches!(
            Folder::open(&one.0.join("missing")),
            Err(EngineError::FolderUnavailable { .. })
        ));
    }
}
