use super::*;
use std::path::PathBuf;

/// A new, empty folder for one test.
fn dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rnotes-session-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn tab(path: &str, cursor: u32) -> Tab {
    Tab {
        path: path.into(),
        cursor,
    }
}

#[test]
fn damaged_settings_give_defaults() {
    let file = dir("damaged").join("session.json");
    assert_eq!(Store::open(file.clone()).data(), Data::default());
    assert_eq!(Data::default().theme, Theme::Dark);
    std::fs::write(&file, "{not json").unwrap();
    assert_eq!(Store::open(file.clone()).data(), Data::default());
    std::fs::write(&file, r#"{"theme":"windows","later":1}"#).unwrap();
    let data = Store::open(file).data();
    assert_eq!((data.theme, data.zoom), (Theme::Windows, 1.0));
}

#[test]
fn session_round_trips() {
    let file = dir("round-trip").join("sub").join("session.json");
    let store = Store::open(file.clone());
    store
        .change(|d| {
            d.opened("C:\\Notes");
            d.set_tabs(
                "C:\\Notes",
                vec![tab("a.md", 3), tab("sub/b.md", 0)],
                Some("sub/b.md".into()),
            );
            d.opened("C:\\Other");
            d.set_look(Theme::Light, 9.0);
            d.window = Some(Place {
                x: 10,
                y: 20,
                width: 900,
                height: 700,
                maximized: true,
            });
        })
        .unwrap();
    let again = Store::open(file);
    assert_eq!(again.data(), store.data());
    assert_eq!(again.data().zoom, 2.0);

    // Reopening moves a folder to the front with its tabs, whatever the letter case.
    again.change(|d| d.opened("c:\\notes")).unwrap();
    let data = again.data();
    assert_eq!(data.folders.len(), 2);
    assert_eq!(data.folders[0].path, "c:\\notes");
    assert_eq!(
        data.folders[0].tabs,
        vec![tab("a.md", 3), tab("sub/b.md", 0)]
    );
    assert_eq!(data.folders[0].active.as_deref(), Some("sub/b.md"));

    again
        .change(|d| (0..20).for_each(|n| d.opened(&format!("C:\\{n}"))))
        .unwrap();
    assert_eq!(again.data().folders.len(), 10);
}

#[test]
fn missing_folder_stays_listed() {
    let root = dir("missing");
    let here = root.to_str().unwrap().to_string();
    let gone = root.join("gone").to_str().unwrap().to_string();
    let store = Store::open(root.join("session.json"));
    store
        .change(|d| {
            d.opened(&gone);
            d.opened(&here);
        })
        .unwrap();
    let listed = |s: &Store| -> Vec<(String, bool)> {
        s.view()
            .folders
            .into_iter()
            .map(|f| (f.folder.path, f.available))
            .collect()
    };
    assert_eq!(
        listed(&store),
        vec![(here.clone(), true), (gone.clone(), false)]
    );
    store.change(|d| d.forget(&gone)).unwrap();
    assert_eq!(listed(&store), vec![(here, true)]);
}

#[test]
fn window_off_every_screen_is_ignored() {
    let screens = [(0, 0, 1920, 1040), (-1280, 0, 1280, 1000)];
    let at = |x, y| Place {
        x,
        y,
        width: 900,
        height: 700,
        maximized: false,
    };
    assert!(at(100, 100).reachable(&screens));
    assert!(at(-1200, 50).reachable(&screens));
    assert!(at(1800, 100).reachable(&screens));
    assert!(!at(1900, 100).reachable(&screens));
    assert!(!at(100, -40).reachable(&screens));
    assert!(!at(100, 1030).reachable(&screens));
    assert!(!at(5000, 5000).reachable(&screens));
}

#[test]
fn settings_from_before_tag_colours_keep_folders_and_tabs() {
    let file = dir("before-colours").join("session.json");
    std::fs::write(
        &file,
        r#"{"theme":"dark","zoom":1.2,"folders":[{"path":"C:\\Notes","tabs":[{"path":"a.md","cursor":3}],"active":"a.md"}],"window":null}"#,
    )
    .unwrap();
    let data = Store::open(file).data();
    assert_eq!((data.theme, data.zoom), (Theme::Dark, 1.2));
    assert_eq!(data.folders[0].path, "C:\\Notes");
    assert_eq!(data.folders[0].tabs, vec![tab("a.md", 3)]);
    assert!(data.tag_colors.is_empty());
}

#[test]
fn a_tag_colour_is_saved_by_name_in_any_case() {
    let file = dir("colours").join("session.json");
    let store = Store::open(file.clone());
    store
        .change(|d| d.set_tag_color("Work", TagColor::Green))
        .unwrap();
    store
        .change(|d| d.set_tag_color("Ideas", TagColor::Pink))
        .unwrap();
    store
        .change(|d| d.set_tag_color("WORK", TagColor::Red))
        .unwrap();
    let again = Store::open(file);
    let seen = serde_json::to_value(again.view()).unwrap();
    assert_eq!(
        seen["tagColors"],
        serde_json::json!({"ideas": "pink", "work": "red"})
    );
}

#[test]
fn an_unknown_tag_colour_is_refused() {
    assert_eq!(
        serde_json::from_str::<TagColor>("\"purple\"").unwrap(),
        TagColor::Purple
    );
    assert!(serde_json::from_str::<TagColor>("\"teal\"").is_err());
}

#[test]
fn the_first_window_is_centred_and_fits_the_screen() {
    let bounds = |place: Place| (place.x, place.y, place.width, place.height);
    // A taskbar of 40 at the bottom.
    assert_eq!(
        bounds(Place::first((0, 0, 1920, 1040), 1.0)),
        (320, 110, 1280, 820)
    );
    // At 150% the same window takes more pixels.
    assert_eq!(
        bounds(Place::first((0, 0, 2560, 1540), 1.5)),
        (320, 155, 1920, 1230)
    );
    // A small screen left of the main one, with the taskbar on top.
    assert_eq!(
        bounds(Place::first((-1200, 40, 1200, 700), 1.0)),
        (-1200, 40, 1200, 700)
    );
    assert!(!Place::first((0, 0, 1920, 1040), 1.0).maximized);
}
