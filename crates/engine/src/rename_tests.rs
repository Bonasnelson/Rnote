use std::{
    fs,
    panic::{AssertUnwindSafe, catch_unwind},
    time::{Duration, Instant},
};

use crate::{contract::*, engine::Engine, test_dir::TestDir};

fn setup(name: &str, files: &[(&str, &str)]) -> (TestDir, TestDir) {
    let notes = TestDir::new(&format!("rename-{name}-notes"));
    let data = TestDir::new(&format!("rename-{name}-data"));
    for (path, text) in files {
        notes.write(path, text);
    }
    (notes, data)
}

/// Opened and indexed, so that links are counted.
fn open(notes: &TestDir, data: &TestDir) -> Engine {
    let mut engine = Engine::new(data.0.clone(), || {});
    engine.open_folder(notes.0.to_str().unwrap()).unwrap();
    while engine.indexing() {
        engine.index();
    }
    engine
}

fn text(notes: &TestDir, path: &str) -> String {
    fs::read_to_string(notes.0.join(path)).unwrap()
}

/// Renames `old.md` and stops dead when `done` notes have been dealt with, as a
/// closed app would.
fn cut_short(engine: &mut Engine, done: u32) {
    let cut = catch_unwind(AssertUnwindSafe(|| {
        engine.rename_note("old.md", "new.md", |progress| {
            assert!(progress.done != done, "cut short");
        })
    }));
    assert!(cut.is_err());
}

const LINKED: [(&str, &str); 4] = [
    ("old.md", "one\n"),
    ("a.md", "[[old]]\n"),
    ("b.md", "[[old]]\n"),
    ("c.md", "[[old]]\n"),
];

#[test]
fn a_rename_cut_short_is_finished_at_the_next_start() {
    let (notes, data) = setup("cut", &LINKED);
    cut_short(&mut open(&notes, &data), 1);
    notes.write("c.md", "[[old]] and theirs\n");

    let mut engine = open(&notes, &data);

    let report = engine.take_rename_report().unwrap().unwrap();
    assert_eq!(report.path, "new.md");
    let updated: Vec<&str> = report.updated.iter().map(|note| &*note.path).collect();
    assert_eq!(updated, ["b.md"]);
    assert!(matches!(
        &report.failed[..],
        [Failure { path, reason: EngineError::Conflict { .. } }] if path == "c.md"
    ));
    assert_eq!(text(&notes, "a.md"), "[[new]]\n");
    assert_eq!(text(&notes, "b.md"), "[[new]]\n");
    assert_eq!(text(&notes, "c.md"), "[[old]] and theirs\n");
    assert!(engine.take_rename_report().unwrap().is_none());
    // Done with: nothing is left to finish.
    assert!(open(&notes, &data).take_rename_report().unwrap().is_none());
}

#[test]
fn a_rename_cut_short_before_the_file_moved_is_still_done() {
    let (notes, data) = setup("unmoved", &LINKED);
    cut_short(&mut open(&notes, &data), 0);
    assert!(notes.0.join("old.md").exists());

    let report = open(&notes, &data).take_rename_report().unwrap().unwrap();

    assert_eq!(report.updated.len(), 3);
    assert!(report.failed.is_empty());
    assert!(!notes.0.join("old.md").exists());
    assert_eq!(text(&notes, "new.md"), "one\n");
    assert_eq!(text(&notes, "c.md"), "[[new]]\n");
}

#[test]
fn a_read_only_note_is_reported_and_left_alone() {
    let (notes, data) = setup("locked", &LINKED);
    let file = notes.0.join("a.md");
    let mut permissions = fs::metadata(&file).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&file, permissions.clone()).unwrap();

    let renamed = open(&notes, &data).rename_note("old.md", "new.md", |_| {});

    #[allow(clippy::permissions_set_readonly_false)]
    permissions.set_readonly(false);
    fs::set_permissions(&file, permissions).unwrap();
    let renamed = renamed.unwrap();
    assert!(matches!(
        &renamed.failed[..],
        [Failure { path, reason: EngineError::ReadOnly }] if path == "a.md"
    ));
    assert_eq!(text(&notes, "a.md"), "[[old]]\n");
    assert_eq!(text(&notes, "b.md"), "[[new]]\n");
}

#[test]
fn a_rename_reports_progress_and_no_outside_change() {
    let (notes, data) = setup("quiet", &LINKED);
    let mut engine = open(&notes, &data);
    let version = engine.read_note("old.md").unwrap().version;
    engine.keep_unsaved("a.md", "kept\n", &version, 1).unwrap();
    let mut steps = Vec::new();

    engine
        .rename_note("old.md", "new.md", |progress| {
            steps.push((progress.done, progress.total));
        })
        .unwrap();

    assert_eq!(steps, [(0, 3), (1, 3), (2, 3), (3, 3)]);
    let mut now = Instant::now();
    for _ in 0..2 {
        now += Duration::from_millis(500);
        assert!(engine.scan(now).is_empty());
    }
}

#[test]
fn saving_after_the_preview_is_not_taken_for_another_programs_change() {
    let (notes, data) = setup("saved", &LINKED);
    let mut engine = open(&notes, &data);
    engine.rename_preview("old.md", "new.md").unwrap();
    let version = engine.read_note("a.md").unwrap().version;
    engine
        .save_note("a.md", "[[old]] more\n", &version, 1)
        .unwrap();

    let renamed = engine.rename_note("old.md", "new.md", |_| {}).unwrap();

    assert!(renamed.failed.is_empty());
    assert_eq!(text(&notes, "a.md"), "[[new]] more\n");
}

#[test]
fn a_rename_waits_for_links_to_be_counted() {
    let (notes, data) = setup("counting", &LINKED);
    let mut engine = Engine::new(data.0.clone(), || {});
    engine.open_folder(notes.0.to_str().unwrap()).unwrap();

    assert!(matches!(
        engine.rename_preview("old.md", "new.md"),
        Ok(Counted::Counting)
    ));
    assert!(engine.rename_note("old.md", "new.md", |_| {}).is_err());
    assert!(notes.0.join("old.md").exists());
}

#[test]
fn a_new_name_cannot_move_the_note() {
    let (notes, data) = setup("move", &[("old.md", ""), ("sub/x.md", "")]);
    let mut engine = open(&notes, &data);

    for new in [
        "sub/old.md",
        "none/old.md",
        "../old.md",
        ".old.md",
        "old.txt",
    ] {
        assert!(engine.rename_note("old.md", new, |_| {}).is_err(), "{new}");
    }
    assert!(notes.0.join("old.md").exists());
}

#[test]
fn links_in_front_matter_follow_a_rename() {
    let (notes, data) = setup(
        "relation",
        &[
            ("old.md", ""),
            (
                "a.md",
                "---\ntype: task\nparent: \"[[old|it]], [[b]]\"\nsaid: \"see [[old]]\"\n---\n",
            ),
            ("b.md", ""),
        ],
    );
    let mut engine = open(&notes, &data);
    engine.rename_note("old.md", "new.md", |_| {}).unwrap();
    assert_eq!(
        text(&notes, "a.md"),
        "---\ntype: task\nparent: \"[[new|it]], [[b]]\"\nsaid: \"see [[old]]\"\n---\n"
    );
}
