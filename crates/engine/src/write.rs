//! Writing that never leaves a note half written, and cleaning up after a crash.
//!
//! A new text goes to a temporary file that then takes the note's place. While it
//! does, the old text has a backup name. Whatever is left of the two is dealt
//! with before the next write and when the folder opens.

use crate::{
    folder::{Folder, is_hidden, is_note},
    note::version,
};
use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    thread,
    time::Duration,
};
use windows::{
    Win32::Storage::FileSystem::{
        MOVE_FILE_FLAGS, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
        REPLACE_FILE_FLAGS, ReplaceFileW,
    },
    core::HSTRING,
};

// Ends of the names `.<note><mark>`. Two units, so the longest note name still
// fits, and a private-use character, so no file of the user's is taken for ours.
const TEMP: &str = "\u{E000}t";
const BACKUP: &str = "\u{E000}b";

fn win32(error: windows::core::Error) -> io::Error {
    io::Error::from_raw_os_error(error.code().0 & 0xFFFF)
}

/// Retries briefly while another program (sync, antivirus) holds the file.
pub(crate) fn retry<T>(mut action: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    for _ in 0..10 {
        match action() {
            // Access denied, sharing or lock violation, could not remove the replaced file.
            Err(error) if matches!(error.raw_os_error(), Some(5 | 32 | 33 | 1175)) => {
                thread::sleep(Duration::from_millis(50));
            }
            result => return result,
        }
    }
    action()
}

fn move_file(from: &Path, to: &Path, flags: MOVE_FILE_FLAGS) -> io::Result<()> {
    let (from, to) = (
        HSTRING::from(from.as_os_str()),
        HSTRING::from(to.as_os_str()),
    );
    // SAFETY: both strings are NUL-terminated and outlive the call.
    unsafe { MoveFileExW(&from, &to, flags) }.map_err(win32)
}

/// Moves a file, failing instead of overwriting.
pub(crate) fn rename_new(from: &Path, to: &Path) -> io::Result<()> {
    move_file(from, to, MOVEFILE_WRITE_THROUGH)
}

fn stem(note: &Path) -> String {
    note.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

fn leftover(note: &Path, mark: &str) -> PathBuf {
    // The folder's sweep takes a note's leftovers by its stem. Another file keeps
    // its whole name and ends otherwise, so "a.txt" never shares one with "a.md".
    let name = match note.file_name().and_then(|name| name.to_str()) {
        Some(name) if !is_note(name) => format!(".{name}{mark}o"),
        _ => format!(".{}{mark}", stem(note)),
    };
    note.with_file_name(name)
}

/// "X (label).md", then "X (label 2).md", with X cut if the name would be too long.
pub(crate) fn numbered_name(note: &Path, label: &str, number: u32) -> String {
    let suffix = match number {
        1 => format!(" ({label})"),
        _ => format!(" ({label} {number})"),
    };
    let extension = note.extension().unwrap_or("md".as_ref()).to_string_lossy();
    let mut stem = stem(note);
    while stem.encode_utf16().count() + suffix.len() + extension.len() > 254 {
        stem.pop();
    }
    format!("{stem}{suffix}.{extension}")
}

/// Gives a leftover file a visible name beside its note.
fn keep(note: &Path, file: &Path, label: &str) -> io::Result<String> {
    let mut number = 1;
    loop {
        let name = numbered_name(note, label, number);
        match retry(|| rename_new(file, &note.with_file_name(&name))) {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => number += 1,
            result => return result.map(|()| name),
        }
    }
}

/// Deals with what an interrupted write of this note left behind.
pub(crate) fn settle(note: &Path) -> io::Result<()> {
    let (temp, backup) = (leftover(note, TEMP), leftover(note, BACKUP));
    if backup.try_exists()? {
        if note.try_exists()? {
            keep(note, &backup, "recovered copy")?;
        } else {
            rename_new(&backup, note)?;
        }
    }
    if temp.try_exists()? {
        if note.try_exists()? {
            fs::remove_file(&temp)?;
        } else {
            rename_new(&temp, note)?;
        }
    }
    Ok(())
}

fn write_flushed(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

/// Puts `bytes` in a new file; fails if there is one.
pub(crate) fn create(note: &Path, bytes: &[u8]) -> io::Result<()> {
    settle(note)?;
    let temp = leftover(note, TEMP);
    let result = write_flushed(&temp, bytes).and_then(|()| retry(|| rename_new(&temp, note)));
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

/// Writes a file of the app's own, over what it held: the old bytes or the new.
pub(crate) fn overwrite(file: &Path, bytes: &[u8]) -> io::Result<()> {
    let temp = leftover(file, TEMP);
    let flags = MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH;
    let result = write_flushed(&temp, bytes).and_then(|()| retry(|| move_file(&temp, file, flags)));
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

/// Replaces a note that held the text of version `base`. Returns the name of the
/// copy kept if it turns out another program wrote in between.
pub(crate) fn replace(note: &Path, bytes: &[u8], base: &str) -> io::Result<Option<String>> {
    // An older backup would be overwritten.
    settle(note)?;
    let (temp, backup) = (leftover(note, TEMP), leftover(note, BACKUP));
    let [replaced, replacement, saved] =
        [note, &temp, &backup].map(|path| HSTRING::from(path.as_os_str()));
    let written = write_flushed(&temp, bytes).and_then(|()| {
        retry(|| {
            // SAFETY: the strings are NUL-terminated and outlive the call.
            unsafe {
                ReplaceFileW(
                    &replaced,
                    &replacement,
                    &saved,
                    REPLACE_FILE_FLAGS(0),
                    None,
                    None,
                )
            }
            .map_err(win32)
        })
    });
    if let Err(error) = written {
        // It can fail after the note was moved to the backup name. If that cannot
        // be undone, both files stay for the next settle.
        if note.exists() || !backup.exists() || rename_new(&backup, note).is_ok() {
            let _ = fs::remove_file(&temp);
        }
        return Err(error);
    }
    match retry(|| fs::read(&backup)) {
        Ok(old) if version(&old) != base => keep(note, &backup, "their copy").map(Some),
        Ok(_) => {
            let _ = fs::remove_file(&backup);
            Ok(None)
        }
        // Unchecked, so not removed: it is kept as a recovered copy later.
        Err(_) => Ok(None),
    }
}

/// Restores or keeps what a crash left behind. Run when a folder opens, before
/// anything is written.
pub fn sweep(folder: &Folder) {
    sweep_directory(folder.root());
}

fn sweep_directory(directory: &Path) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let (Ok(name), Ok(kind)) = (entry.file_name().into_string(), entry.file_type()) else {
            continue;
        };
        if kind.is_dir() {
            let hidden = entry.metadata().map_or(true, |found| is_hidden(&found));
            if !name.starts_with('.') && !kind.is_symlink() && !hidden {
                sweep_directory(&entry.path());
            }
        } else if let Some(stem) = name
            .strip_prefix('.')
            .and_then(|rest| rest.strip_suffix(TEMP).or(rest.strip_suffix(BACKUP)))
        {
            // shortcut: a leftover that cannot be moved waits for the next start;
            // report it if users hit this.
            let _ = settle(&directory.join(format!("{stem}.md")));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        contract::{EngineError, NameError, ReadOnlyReason},
        note::{create, read, save, save_copy},
        test_dir::TestDir,
    };
    use std::{fs, os::windows::fs::OpenOptionsExt, path::PathBuf, thread, time::Duration};

    fn open(name: &str) -> (TestDir, Folder) {
        let dir = TestDir::new(name);
        let folder = Folder::open(&dir.0).unwrap();
        (dir, folder)
    }

    fn put(dir: &TestDir, name: &str, bytes: &[u8]) -> PathBuf {
        let path = dir.0.join(name);
        fs::write(&path, bytes).unwrap();
        path
    }

    fn names(directory: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(directory)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    fn utf16(text: &str, mark: [u8; 2], unit: fn(u16) -> [u8; 2]) -> Vec<u8> {
        mark.into_iter()
            .chain(text.encode_utf16().flat_map(unit))
            .collect()
    }

    fn contents(path: PathBuf) -> String {
        fs::read_to_string(path).unwrap()
    }

    #[test]
    fn round_trips_bom_utf16_crlf() {
        let (dir, folder) = open("round-trip");
        let marked = |text: &str| [b"\xEF\xBB\xBF".as_slice(), text.as_bytes()].concat();
        let little = |text: &str| utf16(text, [0xFF, 0xFE], u16::to_le_bytes);
        let big = |text: &str| utf16(text, [0xFE, 0xFF], u16::to_be_bytes);
        let plain = |text: &str| text.as_bytes().to_vec();
        for (name, encode) in [
            ("bom.md", &marked as &dyn Fn(&str) -> Vec<u8>),
            ("le.md", &little),
            ("be.md", &big),
            ("plain.md", &plain),
        ] {
            let file = put(&dir, name, &encode("é 🌱\r\ntwo\r\n"));
            let note = read(&folder, name).unwrap();
            assert_eq!(note.text, "é 🌱\ntwo\n", "{name}");
            assert_eq!(note.read_only, None, "{name}");

            let same = save(&folder, name, &note.text, &note.version).unwrap();
            assert_eq!(same.version, note.version, "{name}");

            let saved = save(&folder, name, "é 🌱\nthree\n", &note.version).unwrap();
            assert_eq!(
                fs::read(&file).unwrap(),
                encode("é 🌱\r\nthree\r\n"),
                "{name}"
            );
            assert_eq!(read(&folder, name).unwrap().version, saved.version);
        }
        assert_eq!(names(&dir.0), ["be.md", "bom.md", "le.md", "plain.md"]);
    }

    #[test]
    fn unknown_encoding_is_read_only() {
        let (dir, folder) = open("encoding");
        for (name, bytes) in [
            ("latin1.md", b"caf\xE9".as_slice()),
            ("bare-utf16.md", b"a\0b\0"),
            ("utf32.md", b"\xFF\xFE\0\0a\0\0\0"),
            ("odd.md", b"\xFF\xFEa"),
        ] {
            let file = put(&dir, name, bytes);
            let note = read(&folder, name).unwrap();
            assert_eq!(note.read_only, Some(ReadOnlyReason::Encoding), "{name}");
            assert_eq!(
                save(&folder, name, "new", &note.version).map(|s| s.version),
                Err(EngineError::ReadOnly),
                "{name}"
            );
            assert_eq!(fs::read(&file).unwrap(), bytes, "{name}");
        }

        let file = put(&dir, "locked.md", b"old");
        let mut permissions = fs::metadata(&file).unwrap().permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&file, permissions.clone()).unwrap();
        let note = read(&folder, "locked.md").unwrap();
        let refused = save(&folder, "locked.md", "new", &note.version).map(|s| s.version);
        #[allow(clippy::permissions_set_readonly_false)]
        permissions.set_readonly(false);
        fs::set_permissions(&file, permissions).unwrap();
        assert_eq!(note.read_only, Some(ReadOnlyReason::Attribute));
        assert_eq!(refused, Err(EngineError::ReadOnly));
        assert_eq!(contents(file), "old");
    }

    #[test]
    fn keeps_endings_outside_edit() {
        let (dir, folder) = open("endings");
        for (name, before, edited, after) in [
            (
                "mixed.md",
                "a\r\nb\nc\r\nd\re\r\n",
                "a\nb\nC\nnew\nd\ne\n",
                "a\r\nb\nC\r\nnew\r\nd\re\r\n",
            ),
            ("append.md", "x\r\ny", "x\ny\nz", "x\r\ny\r\nz"),
            ("remove.md", "x\ny\r\nz\r\n", "x\nz\n", "x\nz\r\n"),
            ("one-line.md", "x", "x\ny", "x\ny"),
        ] {
            let file = put(&dir, name, before.as_bytes());
            let note = read(&folder, name).unwrap();
            save(&folder, name, edited, &note.version).unwrap();
            assert_eq!(contents(file), after, "{name}");
        }
    }

    #[test]
    fn stale_version_conflicts() {
        let (dir, folder) = open("stale");
        let file = put(&dir, "a.md", b"one");
        let note = read(&folder, "a.md").unwrap();
        fs::write(&file, "theirs").unwrap();
        let theirs = read(&folder, "a.md").unwrap().version;

        assert_eq!(
            save(&folder, "a.md", "mine", &note.version).map(|s| s.version),
            Err(EngineError::Conflict {
                version: theirs,
                their_copy: None
            })
        );
        assert_eq!(contents(file), "theirs");
    }

    #[test]
    fn keeps_text_written_during_the_save() {
        let (dir, _folder) = open("between");
        let file = put(&dir, "a.md", b"theirs");
        put(&dir, "a (their copy).md", b"earlier");

        let kept = replace(&file, b"mine", "not the version of theirs").unwrap();

        assert_eq!(kept.as_deref(), Some("a (their copy 2).md"));
        assert_eq!(contents(file), "mine");
        assert_eq!(contents(dir.0.join("a (their copy 2).md")), "theirs");
        assert_eq!(contents(dir.0.join("a (their copy).md")), "earlier");
    }

    #[test]
    fn save_to_missing_path_fails() {
        let (dir, folder) = open("missing");
        let file = put(&dir, "a.md", b"one");
        let note = read(&folder, "a.md").unwrap();
        fs::remove_file(file).unwrap();

        assert_eq!(
            save(&folder, "a.md", "mine", &note.version).map(|s| s.version),
            Err(EngineError::NotFound)
        );
        assert_eq!(names(&dir.0), Vec::<String>::new());
    }

    #[test]
    fn locked_file_keeps_old_text() {
        let (dir, folder) = open("held");
        let file = put(&dir, "a.md", b"one");
        let note = read(&folder, "a.md").unwrap();
        // Others may read, but not replace: what a sync tool or antivirus does.
        let hold = || {
            fs::OpenOptions::new()
                .read(true)
                .share_mode(1)
                .open(&file)
                .unwrap()
        };

        let held = hold();
        let failed = save(&folder, "a.md", "two", &note.version).map(|s| s.version);
        drop(held);
        assert!(
            matches!(failed, Err(EngineError::Other { .. })),
            "{failed:?}"
        );
        assert_eq!(contents(file.clone()), "one");
        assert_eq!(names(&dir.0), ["a.md"]);

        let held = hold();
        let release = thread::spawn(move || {
            thread::sleep(Duration::from_millis(120));
            drop(held);
        });
        save(&folder, "a.md", "two", &note.version).unwrap();
        release.join().unwrap();
        assert_eq!(contents(file), "two");
    }

    #[test]
    fn long_path_saves() {
        let (_dir, folder) = open("long");
        let deep = format!("{}/{}/a.md", "d".repeat(150), "e".repeat(150));
        // The longest name Windows takes: the temporary names must fit too.
        let wide = format!("{}.md", "n".repeat(252));
        for path in [deep, wide] {
            let made = create(&folder, &path, "one").unwrap();
            let saved = save(&folder, &path, "two", &made.version).unwrap();
            let note = read(&folder, &path).unwrap();
            assert_eq!((note.text.as_str(), note.version), ("two", saved.version));
        }
    }

    #[test]
    fn leftovers_never_lose_a_note() {
        let (dir, folder) = open("leftovers");
        fs::create_dir_all(dir.0.join("sub")).unwrap();
        // Note there: the backup is kept beside it, the temporary file goes.
        put(&dir, "a.md", b"a now");
        put(&dir, ".a\u{E000}b", b"a before");
        put(&dir, ".a\u{E000}t", b"a half");
        // Note gone: the backup comes back.
        put(&dir, "sub/.b\u{E000}b", b"b before");
        put(&dir, "sub/.b\u{E000}t", b"b after");
        // Only a temporary file: it is all there is.
        put(&dir, ".c.d\u{E000}t", b"c");
        // Not ours.
        put(&dir, ".a~t", b"user file");

        sweep(&folder);

        assert_eq!(
            names(&dir.0),
            [".a~t", "a (recovered copy).md", "a.md", "c.d.md", "sub"]
        );
        assert_eq!(names(&dir.0.join("sub")), ["b.md"]);
        assert_eq!(contents(dir.0.join("a.md")), "a now");
        assert_eq!(contents(dir.0.join("a (recovered copy).md")), "a before");
        assert_eq!(contents(dir.0.join("sub/b.md")), "b before");
        assert_eq!(contents(dir.0.join("c.d.md")), "c");
    }

    #[test]
    fn a_save_keeps_an_earlier_backup() {
        let (dir, folder) = open("earlier-backup");
        put(&dir, "a.md", b"one");
        put(&dir, ".a\u{E000}b", b"not saved anywhere else");
        let note = read(&folder, "a.md").unwrap();

        save(&folder, "a.md", "two", &note.version).unwrap();

        assert_eq!(names(&dir.0), ["a (recovered copy).md", "a.md"]);
        assert_eq!(
            contents(dir.0.join("a (recovered copy).md")),
            "not saved anywhere else"
        );
    }

    #[test]
    fn creating_never_overwrites() {
        let (dir, folder) = open("create");
        put(&dir, "a.md", b"one");
        fs::create_dir_all(dir.0.join("C#")).unwrap();
        let made = |path: &str| create(&folder, path, "x\r\ny").map(|n| n.path);
        let invalid = |reason| Err(EngineError::InvalidName { reason });
        let character = |c: &str| NameError::Character {
            character: c.to_owned(),
        };

        assert_eq!(made("new/b.md"), Ok("new/b.md".to_owned()));
        assert_eq!(contents(dir.0.join("new").join("b.md")), "x\ny");
        // An existing folder keeps a name we would not give a new one.
        assert_eq!(made("C#/b.md"), Ok("C#/b.md".to_owned()));
        assert_eq!(made("A.md"), Err(EngineError::AlreadyExists));
        assert_eq!(made("what?.md"), invalid(character("?")));
        assert_eq!(made("D#/b.md"), invalid(character("#")));
        assert_eq!(made("CON.md"), invalid(NameError::Reserved));
        assert_eq!(made(".md"), invalid(NameError::Empty));
        assert_eq!(made("../out.md"), Err(EngineError::OutsideFolder));
        assert_eq!(contents(dir.0.join("a.md")), "one");
    }

    #[test]
    fn a_copy_gets_a_free_name() {
        let (dir, folder) = open("copy");
        put(&dir, "a.md", b"one");
        let copy = || save_copy(&folder, "a.md", "mine").unwrap();

        assert_eq!(copy().path, "a (my copy).md");
        let second = copy();
        assert_eq!(second.path, "a (my copy 2).md");
        assert_eq!(read(&folder, &second.path).unwrap().version, second.version);
        assert_eq!(contents(dir.0.join("a.md")), "one");

        let long = format!("{}.md", "n".repeat(252));
        let copied = save_copy(&folder, &long, "mine").unwrap().path;
        assert_eq!(copied, format!("{} (my copy).md", "n".repeat(242)));
    }

    #[test]
    fn a_text_file_shares_nothing_with_the_note_of_the_same_name() {
        let dir = TestDir::new("write-text-file");
        let (note, other) = (dir.0.join("a.md"), dir.0.join("a.txt"));
        assert_ne!(leftover(&note, BACKUP), leftover(&other, BACKUP));
        assert_eq!(numbered_name(&other, "their copy", 1), "a (their copy).txt");

        // The sweep of the folder takes a note's leftovers only.
        fs::write(leftover(&other, BACKUP), "other").unwrap();
        sweep(&Folder::open(&dir.0).unwrap());
        assert!(!note.exists());
        settle(&other).unwrap();
        assert_eq!(fs::read_to_string(&other).unwrap(), "other");
    }
}
