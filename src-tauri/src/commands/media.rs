//! Attaching files, and serving the folder's PDF, video and audio files to the
//! preview at `rnotes-file`, in ranges so that a long video can be searched.

use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    path::Path,
};

use rnotes_engine::{clip, contract::EngineError, email, engine::Engine, media};
use tauri::{
    AppHandle, UriSchemeContext, UriSchemeResponder, WebviewWindow, Wry,
    http::{Request, Response, StatusCode, header},
};
use tauri_plugin_dialog::DialogExt;

/// The most bytes of one ranged answer, and of a file asked for whole.
const PIECE: u64 = 4 << 20;
const WHOLE: u64 = 200 << 20;

pub(super) fn attach(
    app: AppHandle,
    window: WebviewWindow,
    paths: Vec<String>,
) -> Result<Vec<String>, EngineError> {
    let root = super::lock(&super::engine(&app)?).folder_root()?;
    let sources = if paths.is_empty() {
        let chosen = app
            .dialog()
            .file()
            .set_parent(&window)
            .blocking_pick_files();
        let chosen = chosen.unwrap_or_default().into_iter();
        chosen.map(super::on_disk).collect::<Result<_, _>>()?
    } else {
        paths.into_iter().map(Into::into).collect::<Vec<_>>()
    };
    // Copied without the engine lock, so saving goes on.
    sources
        .iter()
        .map(|source| media::attach(&root, source))
        .collect()
}

pub(super) fn import_email(
    app: AppHandle,
    window: WebviewWindow,
    paths: Vec<String>,
) -> Result<Vec<String>, EngineError> {
    let shared = super::engine(&app)?;
    let root = super::lock(&shared).folder_root()?;
    let sources = if paths.is_empty() {
        let chosen = app
            .dialog()
            .file()
            .set_parent(&window)
            .add_filter("Email", &["eml"])
            .blocking_pick_files();
        let chosen = chosen.unwrap_or_default().into_iter();
        chosen.map(super::on_disk).collect::<Result<_, _>>()?
    } else {
        paths.into_iter().map(Into::into).collect::<Vec<_>>()
    };
    let today = clip::today();
    let mut notes = Vec::new();
    for source in &sources {
        // Read and copied without the engine lock, so saving goes on.
        let mail = email::import(&root, source, &today)?;
        let mut engine = super::lock(&shared);
        if engine.folder_root()? != root {
            return Err(EngineError::Other {
                message: "Another folder was opened during the import.".into(),
            });
        }
        notes.push(new_note(&mut engine, &mail)?);
    }
    Ok(notes)
}

/// Writes the note under a name no other note has.
fn new_note(engine: &mut Engine, mail: &email::Mail) -> Result<String, EngineError> {
    for number in 1..1000 {
        let path = clip::file_name(&mail.title, number);
        match engine.create_note(&path, &mail.text) {
            Err(EngineError::AlreadyExists) => continue,
            result => return result.map(|_| path),
        }
    }
    Err(EngineError::AlreadyExists)
}

pub fn serve(
    context: UriSchemeContext<'_, Wry>,
    request: Request<Vec<u8>>,
    responder: UriSchemeResponder,
) {
    let app = context.app_handle().clone();
    let ours = context.webview_label() == "main";
    tauri::async_runtime::spawn_blocking(move || {
        let found = ours
            .then(|| {
                let shared = super::engine(&app).ok()?;
                let found = super::lock(&shared).media_file(request.uri().path());
                found.ok()
            })
            .flatten();
        let wanted = request
            .headers()
            .get(header::RANGE)
            .and_then(|value| value.to_str().ok());
        let answer = match found {
            Some((file, mime)) => {
                answer(&file, mime, wanted).unwrap_or_else(|_| empty(StatusCode::NOT_FOUND))
            }
            None => empty(StatusCode::NOT_FOUND),
        };
        responder.respond(answer);
    });
}

fn empty(status: StatusCode) -> Response<Vec<u8>> {
    let mut answer = Response::new(Vec::new());
    *answer.status_mut() = status;
    answer
}

fn answer(path: &Path, mime: &str, wanted: Option<&str>) -> io::Result<Response<Vec<u8>>> {
    let mut file = File::open(path)?;
    let length = file.metadata()?.len();
    let builder = Response::builder()
        .header(header::CONTENT_TYPE, mime)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        // The page reads PDFs with fetch, from another origin. Only the main
        // window is answered.
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*");
    let (builder, start, count) = match wanted {
        None if length > WHOLE => return Ok(empty(StatusCode::PAYLOAD_TOO_LARGE)),
        None => (builder, 0, length),
        Some(wanted) => match range(wanted, length) {
            Some((start, end)) => (
                builder.status(StatusCode::PARTIAL_CONTENT).header(
                    header::CONTENT_RANGE,
                    format!("bytes {start}-{end}/{length}"),
                ),
                start,
                end - start + 1,
            ),
            None => return Ok(empty(StatusCode::RANGE_NOT_SATISFIABLE)),
        },
    };
    file.seek(SeekFrom::Start(start))?;
    let mut body = Vec::new();
    file.take(count).read_to_end(&mut body)?;
    builder
        .header(header::CONTENT_LENGTH, body.len())
        .body(body)
        .map_err(io::Error::other)
}

/// The first and last byte a `Range` header asks for, at most `PIECE` of them.
fn range(wanted: &str, length: u64) -> Option<(u64, u64)> {
    let (from, to) = wanted.strip_prefix("bytes=")?.split_once('-')?;
    let last = length.checked_sub(1)?;
    let (start, end) = match (from, to) {
        ("", count) => (length.saturating_sub(count.parse().ok()?), last),
        (from, "") => (from.parse().ok()?, last),
        (from, to) => (from.parse().ok()?, to.parse().ok()?),
    };
    (start <= end && start <= last).then(|| (start, end.min(last).min(start + PIECE - 1)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_range_header() {
        assert_eq!(range("bytes=0-", 10), Some((0, 9)));
        assert_eq!(range("bytes=2-4", 10), Some((2, 4)));
        assert_eq!(range("bytes=8-99", 10), Some((8, 9)));
        assert_eq!(range("bytes=-3", 10), Some((7, 9)));
        assert_eq!(range("bytes=0-", PIECE * 3), Some((0, PIECE - 1)));
        for bad in [
            "bytes=10-",
            "bytes=5-4",
            "bytes=-0",
            "bytes=a-",
            "items=0-1",
            "bytes=0-1,3-4",
        ] {
            assert_eq!(range(bad, 10), None, "{bad}");
        }
        assert_eq!(range("bytes=0-", 0), None);
    }

    #[test]
    fn answers_with_the_bytes_asked_for() {
        let path = std::env::temp_dir().join(format!("rnotes-range-{}", std::process::id()));
        std::fs::write(&path, b"0123456789").unwrap();
        let part = answer(&path, "video/mp4", Some("bytes=2-4")).unwrap();
        assert_eq!(part.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(part.headers()[header::CONTENT_RANGE], "bytes 2-4/10");
        assert_eq!(part.body(), b"234");
        assert_eq!(part.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN], "*");
        let whole = answer(&path, "video/mp4", None).unwrap();
        assert_eq!((whole.status(), whole.body().len()), (StatusCode::OK, 10));
        let past = answer(&path, "video/mp4", Some("bytes=20-")).unwrap();
        assert_eq!(past.status(), StatusCode::RANGE_NOT_SATISFIABLE);
        let _ = std::fs::remove_file(path);
    }
}
