//! Kills the app in the middle of writing, then opens it again.
//!
//! The process that is killed is this test binary running `writer`. It takes
//! minutes, so it only runs when asked:
//! `cargo test --release -p rnotes-engine --test crash -- --ignored`

#[path = "../src/test_dir.rs"]
mod test_dir;

use rnotes_engine::engine::Engine;
use std::{
    env, fs,
    io::{BufRead, BufReader},
    path::Path,
    process::{Command, Stdio},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use test_dir::TestDir;

const RUNS: u32 = 1000;
const NOTES: [&str; 3] = ["a.md", "b.md", "c.md"];
/// The most a recovery copy may be behind: the 1 s target, less the 300 ms the
/// interface waits between two copies.
const BEHIND: u128 = 700;

fn now() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis()
}

/// About 60 KB, so a mix of two saves or a cut one does not match any number.
fn saved_text(number: u32) -> String {
    format!("save {number:06}\n").repeat(5000)
}

/// About 1 MB.
fn typed_text(number: u32, at: u128) -> String {
    format!("{number} {at}\n{}", "typed\n".repeat(170_000))
}

#[test]
#[ignore = "run and killed by the other tests"]
fn writer() {
    let Ok(job) = env::var("CRASH_JOB") else {
        return;
    };
    let mut engine = Engine::new(env::var("CRASH_DATA").unwrap().into(), || {});
    engine
        .open_folder(&env::var("CRASH_NOTES").unwrap())
        .unwrap();
    let mut versions = NOTES.map(|note| engine.read_note(note).unwrap().version);
    for number in 1..=u32::MAX {
        if job == "save" {
            let at = number as usize % NOTES.len();
            versions[at] = engine
                .save_note(NOTES[at], &saved_text(number), &versions[at], number)
                .unwrap()
                .version;
        } else {
            let text = typed_text(number, now());
            engine
                .keep_unsaved(NOTES[0], &text, &versions[0], number)
                .unwrap();
        }
        eprintln!("@{number}");
    }
}

/// Kills a writer some time after its first write. Returns the number of the last
/// write it reported and when it was killed.
fn kill_writer(job: &str, notes: &TestDir, data: &TestDir, run: u32) -> (u32, u128) {
    let mut child = Command::new(env::current_exe().unwrap())
        .args(["writer", "--exact", "--ignored", "--nocapture"])
        .env("CRASH_JOB", job)
        .env("CRASH_NOTES", &notes.0)
        .env("CRASH_DATA", &data.0)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut numbers = BufReader::new(child.stderr.take().unwrap())
        .lines()
        .filter_map(|line| {
            let line = line.unwrap();
            let number = line.strip_prefix('@').and_then(|n| n.parse::<u32>().ok());
            if number.is_none() {
                eprintln!("{line}");
            }
            number
        });
    let first = numbers.next().expect("the writer stopped before writing");
    // Spread over 30 ms, so kills land all through a write.
    thread::sleep(Duration::from_micros(u64::from(run) * 7919 % 30_000));
    assert!(child.try_wait().unwrap().is_none(), "the writer stopped");
    let killed = now();
    child.kill().unwrap();
    child.wait().unwrap();
    (numbers.last().unwrap_or(first), killed)
}

fn names(directory: &Path) -> Vec<String> {
    fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect()
}

/// The app started again on the same folder.
fn reopen(notes: &TestDir, data: &TestDir) -> Engine {
    let mut engine = Engine::new(data.0.clone(), || {});
    engine.open_folder(notes.0.to_str().unwrap()).unwrap();
    engine
}

#[test]
#[ignore = "slow"]
fn a_killed_save_leaves_old_or_new_text() {
    let notes = TestDir::new("crash-save-notes");
    let data = TestDir::new("crash-save-data");
    let mut interrupted = 0;
    for run in 0..RUNS {
        for note in NOTES {
            notes.write(note, &saved_text(0));
        }
        let (last, _) = kill_writer("save", &notes, &data, run);
        interrupted += u32::from(names(&notes.0).len() > NOTES.len());

        reopen(&notes, &data);

        for (at, note) in NOTES.into_iter().enumerate() {
            let text = fs::read_to_string(notes.0.join(note))
                .unwrap_or_else(|error| panic!("run {run}: {note} is gone: {error}"));
            // The last reported save of this note, or the one after `last`,
            // which may have been done without being reported.
            let done = (1..=last).rev().find(|n| *n as usize % NOTES.len() == at);
            let next = (last as usize + 1) % NOTES.len() == at;
            assert!(
                text == saved_text(done.unwrap_or(0)) || next && text == saved_text(last + 1),
                "run {run}: {note} is neither old nor new after save {last}: {} bytes, {:?}",
                text.len(),
                text.lines().next()
            );
        }
        // All else is a whole earlier text under a visible name.
        for name in names(&notes.0) {
            if NOTES.contains(&name.as_str()) {
                continue;
            }
            assert!(name.ends_with(" (recovered copy).md"), "run {run}: {name}");
            let text = fs::read_to_string(notes.0.join(&name)).unwrap();
            assert!(
                (0..=last).any(|n| text == saved_text(n)),
                "run {run}: {name} is damaged"
            );
            fs::remove_file(notes.0.join(name)).unwrap();
        }
    }
    println!("{interrupted} of {RUNS} kills left a write half done");
    assert!(interrupted > 0, "no kill landed during a write");
}

#[test]
#[ignore = "slow"]
fn a_killed_recovery_write_leaves_recent_text() {
    let notes = TestDir::new("crash-recovery-notes");
    let data = TestDir::new("crash-recovery-data");
    for note in NOTES {
        notes.write(note, "saved\n");
    }
    let mut interrupted = 0;
    for run in 0..RUNS {
        let (last, killed) = kill_writer("recovery", &notes, &data, run);
        let folder = fs::read_dir(&data.0).unwrap().next().unwrap().unwrap();
        let copies = folder.path().join("recovery");
        // The temporary file of the interrupted write.
        for name in names(&copies) {
            if !name.ends_with(".json") {
                interrupted += 1;
                fs::remove_file(copies.join(name)).unwrap();
            }
        }

        let mut engine = reopen(&notes, &data);

        let found = engine.list_recovery().unwrap();
        assert_eq!(found.len(), 1, "run {run}: the copy is gone or damaged");
        let text = &found[0].text;
        let mut first = text.lines().next().unwrap().split(' ');
        let number: u32 = first.next().unwrap().parse().unwrap();
        let at: u128 = first.next().unwrap().parse().unwrap();
        assert!(*text == typed_text(number, at), "run {run}: damaged text");
        assert!(
            number == last || number == last + 1,
            "run {run}: copy {number} after write {last}"
        );
        let behind = killed.saturating_sub(at);
        assert!(behind <= BEHIND, "run {run}: {behind} ms behind");
        assert_eq!(
            fs::read_to_string(notes.0.join(NOTES[0])).unwrap(),
            "saved\n"
        );
        engine.discard_recovery(NOTES[0]).unwrap();
    }
    println!("{interrupted} of {RUNS} kills left a write half done");
    assert!(interrupted > 0, "no kill landed during a write");
}
