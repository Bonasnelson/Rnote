//! The web clipper. Everything is downloaded first, without the engine lock, so
//! saving goes on; a page that cannot be had writes nothing.

use std::{
    collections::HashMap,
    path::Path,
    time::{Duration, Instant},
};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use rnotes_engine::{
    clip,
    contract::{EngineError, NoteVersion},
    engine::Engine,
};
use tauri::AppHandle;

use super::{Shared, fetch};

const MOST_PICTURES: usize = 100;
const ONE_PICTURE: usize = 10 << 20;
const ALL_PICTURES: usize = 30 << 20;
/// No new picture is started after this long.
const PICTURE_TIME: Duration = Duration::from_secs(60);

pub(super) async fn clip(
    app: AppHandle,
    url: String,
    whole_page: bool,
) -> Result<NoteVersion, EngineError> {
    let shared = super::engine(&app)?;
    // No folder, no download.
    let root = super::lock(&shared).folder_root()?;
    let page = fetch::page(&url)
        .await
        .map_err(|message| EngineError::Other { message })?;
    let found = clip::note(&page.html, &page.address, whole_page, "", &HashMap::new())?;
    let mut pictures = Vec::new();
    let (started, mut size) = (Instant::now(), 0);
    for address in found.pictures.into_iter().take(MOST_PICTURES) {
        if started.elapsed() > PICTURE_TIME {
            break;
        }
        // One that cannot be had stays a link to the web.
        let room = ONE_PICTURE.min(ALL_PICTURES - size);
        if let Ok(bytes) = fetch::file(&address, room).await {
            size += bytes.len();
            pictures.push((address, bytes));
        }
    }
    keep(&shared, &root, &page, whole_page, pictures)
}

/// Writes the pictures and then the note into the folder the clip was asked in.
fn keep(
    shared: &Shared,
    root: &Path,
    page: &fetch::Page,
    whole_page: bool,
    pictures: Vec<(String, Vec<u8>)>,
) -> Result<NoteVersion, EngineError> {
    let same_folder = |engine: &mut Engine| {
        if engine.folder_root()? == root {
            Ok(())
        } else {
            Err(EngineError::Other {
                message: "The notes folder changed while the page was being clipped.".into(),
            })
        }
    };
    let mut local = HashMap::new();
    {
        let mut engine = super::lock(shared);
        same_folder(&mut engine)?;
        for (address, bytes) in pictures {
            // The engine refuses what is not a picture; it stays a link too.
            if let Ok(path) = engine.save_image(&STANDARD.encode(bytes)) {
                local.insert(address, path);
            }
        }
    }
    let note = clip::note(
        &page.html,
        &page.address,
        whole_page,
        &clip::today(),
        &local,
    )?;
    let mut engine = super::lock(shared);
    same_folder(&mut engine)?;
    for number in 1..1000 {
        match engine.create_note(&clip::file_name(&note.title, number), &note.text) {
            Err(EngineError::AlreadyExists) => continue,
            result => return result,
        }
    }
    Err(EngineError::AlreadyExists)
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        sync::{Arc, Mutex},
    };

    use super::*;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n0000";

    fn page() -> fetch::Page {
        fetch::Page {
            address: "https://example.org/post".into(),
            html: "<title>Herons</title><p>Text.</p><img src='/a.png'><img src='/b.png'>".into(),
        }
    }

    fn pictures() -> Vec<(String, Vec<u8>)> {
        vec![
            ("https://example.org/a.png".into(), PNG.to_vec()),
            // Not a picture, whatever its name says.
            ("https://example.org/b.png".into(), b"<html>".to_vec()),
        ]
    }

    /// An engine with an empty folder open, under a directory of its own.
    fn open(name: &str) -> (Arc<Mutex<Engine>>, std::path::PathBuf) {
        let base = std::env::temp_dir().join(format!("rnotes-clip-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("notes")).unwrap();
        let mut engine = Engine::new(base.join("data"), || {});
        engine
            .open_folder(&base.join("notes").to_string_lossy())
            .unwrap();
        (Arc::new(Mutex::new(engine)), base)
    }

    #[test]
    fn keeps_two_clips_of_one_page_apart() {
        let (engine, base) = open("twice");
        let root = engine.lock().unwrap().folder_root().unwrap();
        let first = keep(&engine, &root, &page(), true, pictures()).unwrap();
        let second = keep(&engine, &root, &page(), true, Vec::new()).unwrap();
        assert_eq!(
            (first.path.as_str(), second.path.as_str()),
            ("Herons.md", "Herons 2.md")
        );
        let text = fs::read_to_string(root.join(&first.path)).unwrap();
        assert!(text.contains("](attachments/pasted-"), "{text}");
        assert!(text.contains("(https://example.org/b.png)"), "{text}");
        assert!(text.contains("captured: '2"), "{text}");
        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn writes_nothing_into_another_folder() {
        let (engine, base) = open("moved");
        let before = engine.lock().unwrap().folder_root().unwrap();
        fs::create_dir_all(base.join("other")).unwrap();
        engine
            .lock()
            .unwrap()
            .open_folder(&base.join("other").to_string_lossy())
            .unwrap();
        assert!(keep(&engine, &before, &page(), true, pictures()).is_err());
        let after = engine.lock().unwrap().folder_root().unwrap();
        assert!(!after.join("Herons.md").exists() && !after.join("attachments").exists());
        let _ = fs::remove_dir_all(base);
    }
}
