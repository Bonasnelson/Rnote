use super::*;
use std::path::PathBuf;

/// A new, empty folder for one test.
fn dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rnotes-drafts-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn draft(id: u32, text: &str) -> Draft {
    Draft {
        id,
        text: text.into(),
        cursor: 2,
    }
}

#[test]
fn no_drafts_file_gives_no_drafts() {
    let drafts = Drafts::new(dir("none").join("drafts.json"));
    assert_eq!(drafts.load(), Ok(Vec::new()));
}

#[test]
fn drafts_come_back_after_a_restart() {
    let file = dir("restart").join("sub").join("drafts.json");
    let kept = vec![draft(1, "first\r\nsecond é"), draft(3, "")];
    Drafts::new(file.clone()).save(&kept).unwrap();
    assert_eq!(Drafts::new(file).load(), Ok(kept));
}

#[test]
fn a_damaged_drafts_file_is_set_aside() {
    let folder = dir("damaged");
    let file = folder.join("drafts.json");
    std::fs::write(&file, "[{half").unwrap();
    assert_eq!(Drafts::new(file.clone()).load(), Ok(Vec::new()));
    // A second damaged file, met by a write, keeps the first one.
    std::fs::write(&file, "also bad").unwrap();
    Drafts::new(file.clone()).save(&[draft(1, "new")]).unwrap();
    let aside = |name: &str| std::fs::read_to_string(folder.join(name)).unwrap();
    assert_eq!(aside("drafts.damaged-1.json"), "[{half");
    assert_eq!(aside("drafts.damaged-2.json"), "also bad");
    assert_eq!(Drafts::new(file).load(), Ok(vec![draft(1, "new")]));
}
