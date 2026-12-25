//! Thin adapter from contract calls to the engine.
//! Commands are async so they run off the window's main thread.

mod ai;
mod ai_key;
mod calendar;
mod clipper;
mod fetch;
mod media;
pub(crate) mod plantuml;
mod remind;
mod words;

pub use media::serve as serve_media;
use rnotes_engine::{contract::*, engine::Engine};
use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        mpsc::{self, Receiver, RecvTimeoutError},
    },
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow, Wry, ipc::Invoke};
use tauri_plugin_dialog::{DialogExt, FilePath};

/// One lock for all commands and scans, so writes never overlap.
type Shared = Arc<Mutex<Engine>>;

pub fn handler() -> impl Fn(Invoke<Wry>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        open_folder,
        list_entries,
        excerpts,
        rescan,
        pending_recovery,
        read_note,
        save_note,
        create_note,
        save_copy,
        keep_unsaved,
        list_recovery,
        discard_recovery,
        history,
        read_history,
        keep_history,
        canvases,
        read_canvas,
        create_canvas,
        save_canvas,
        rename_preview,
        rename_note,
        delete_preview,
        delete_note,
        take_rename_report,
        resolve_links,
        backlinks,
        outgoing_links,
        graph,
        full_graph,
        render,
        export_html,
        save_image,
        attach,
        save_recording,
        save_annotated,
        scan,
        save_drawing,
        read_handwriting,
        import_email,
        clip_page,
        ai_settings,
        ai_configure,
        ai_models,
        ai_edit,
        ai_suggest,
        ai_ask,
        open_file,
        read_file,
        save_file,
        keep_file_unsaved,
        note_names,
        note_tags,
        note_types,
        save_note_types,
        records,
        query,
        views,
        save_views,
        searches,
        save_searches,
        calendar_link,
        calendar_events,
        reminders,
        set_reminders,
        automations,
        save_automations,
        create_record,
        set_property,
        tasks,
        set_task,
        logs,
        log,
        search,
        index_state,
        rebuild_index,
    ]
}

/// Sends an engine event to the interface.
fn emit(app: &AppHandle, event: &Event) {
    let (name, payload) = event.parts();
    if let Err(error) = app.emit(&name, payload) {
        eprintln!("event {name} was not sent: {error}");
    }
}

fn lock(engine: &Shared) -> MutexGuard<'_, Engine> {
    engine.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The engine, made on first use together with the thread that reports what
/// other programs do.
fn engine(app: &AppHandle) -> Result<Shared, EngineError> {
    if let Some(found) = app.try_state::<Shared>() {
        return Ok(found.inner().clone());
    }
    let data = app
        .path()
        .local_data_dir()
        .map_err(|error| EngineError::Other {
            message: error.to_string(),
        })?;
    let (send, receive) = mpsc::channel();
    let data = crate::data_dir(std::env::var_os("RNOTES_DATA_DIR"), data);
    let made = Arc::new(Mutex::new(Engine::new(data, move || {
        let _ = send.send(());
    })));
    // False if another command got there first; this one is then dropped.
    if app.manage(made.clone()) {
        let reader = made.clone();
        thread::spawn(move || words::run(&reader));
        let app = app.clone();
        thread::spawn(move || report(&app, &made, &receive));
    }
    Ok(app.state::<Shared>().inner().clone())
}

fn report(app: &AppHandle, engine: &Shared, changed: &Receiver<()>) {
    loop {
        // Indexing goes in short turns, and a change being settled is looked at
        // again without a notification.
        let (indexing, waiting) = {
            let engine = lock(engine);
            (engine.indexing(), engine.waiting())
        };
        // With nothing left to read, the reminders are brought up to date.
        if !indexing && !waiting {
            remind::sync(app, engine);
        }
        let signal = match (indexing, waiting) {
            // The pause lets a command that is waiting take the lock.
            (true, _) => changed.recv_timeout(Duration::from_millis(5)),
            (false, true) => changed.recv_timeout(Duration::from_millis(250)),
            (false, false) => changed.recv().map_err(RecvTimeoutError::from),
        };
        match signal {
            Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) if indexing => {
                let event = lock(engine).index();
                if let Some(event) = event {
                    emit(app, &event);
                }
                // A change being settled must not wait for the whole index.
                if !waiting {
                    continue;
                }
            }
            _ => {}
        }
        // Notifications come in bursts; one scan answers all of them.
        thread::sleep(Duration::from_millis(100));
        while changed.try_recv().is_ok() {}
        let events = lock(engine).scan(Instant::now());
        for event in &events {
            emit(app, event);
        }
    }
}

#[tauri::command]
async fn open_folder(app: AppHandle, path: String) -> Result<FolderInfo, EngineError> {
    lock(&engine(&app)?).open_folder(&path)
}

#[tauri::command]
async fn list_entries(app: AppHandle) -> Result<Vec<Entry>, EngineError> {
    lock(&engine(&app)?).list_entries()
}

#[tauri::command]
async fn excerpts(app: AppHandle, paths: Vec<String>) -> Result<Vec<String>, EngineError> {
    lock(&engine(&app)?).excerpts(&paths)
}

#[tauri::command]
async fn rescan(app: AppHandle) -> Result<(), EngineError> {
    lock(&engine(&app)?).rescan()
}

#[tauri::command]
async fn pending_recovery(app: AppHandle) -> Result<Vec<PendingRecovery>, EngineError> {
    lock(&engine(&app)?).pending_recovery()
}

#[tauri::command]
async fn read_note(app: AppHandle, path: String) -> Result<Note, EngineError> {
    lock(&engine(&app)?).read_note(&path)
}

#[tauri::command]
async fn save_note(
    app: AppHandle,
    path: String,
    text: String,
    base_version: String,
    edit: u32,
) -> Result<Saved, EngineError> {
    lock(&engine(&app)?).save_note(&path, &text, &base_version, edit)
}

#[tauri::command]
async fn create_note(
    app: AppHandle,
    path: String,
    text: Option<String>,
) -> Result<NoteVersion, EngineError> {
    lock(&engine(&app)?).create_note(&path, &text.unwrap_or_default())
}

#[tauri::command]
async fn save_copy(app: AppHandle, path: String, text: String) -> Result<NoteVersion, EngineError> {
    lock(&engine(&app)?).save_copy(&path, &text)
}

#[tauri::command]
async fn keep_unsaved(
    app: AppHandle,
    path: String,
    text: String,
    base_version: String,
    edit: u32,
) -> Result<(), EngineError> {
    lock(&engine(&app)?).keep_unsaved(&path, &text, &base_version, edit)
}

#[tauri::command]
async fn list_recovery(app: AppHandle) -> Result<Vec<Recovered>, EngineError> {
    lock(&engine(&app)?).list_recovery()
}

#[tauri::command]
async fn discard_recovery(app: AppHandle, path: String) -> Result<(), EngineError> {
    lock(&engine(&app)?).discard_recovery(&path)
}

#[tauri::command]
async fn history(app: AppHandle, path: String) -> Result<Vec<HistoryEntry>, EngineError> {
    lock(&engine(&app)?).history(&path)
}

#[tauri::command]
async fn read_history(
    app: AppHandle,
    path: String,
    id: String,
) -> Result<HistoryText, EngineError> {
    lock(&engine(&app)?).read_history(&path, &id)
}

#[tauri::command]
async fn keep_history(app: AppHandle, path: String) -> Result<(), EngineError> {
    lock(&engine(&app)?).keep_history(&path)
}

#[tauri::command]
async fn canvases(app: AppHandle) -> Result<Vec<String>, EngineError> {
    lock(&engine(&app)?).canvases()
}

#[tauri::command]
async fn read_canvas(app: AppHandle, path: String) -> Result<Note, EngineError> {
    lock(&engine(&app)?).read_canvas(&path)
}

#[tauri::command]
async fn create_canvas(app: AppHandle, path: String) -> Result<NoteVersion, EngineError> {
    lock(&engine(&app)?).create_canvas(&path)
}

#[tauri::command]
async fn save_canvas(
    app: AppHandle,
    path: String,
    text: String,
    base_version: String,
) -> Result<Saved, EngineError> {
    lock(&engine(&app)?).save_canvas(&path, &text, &base_version)
}

#[tauri::command]
async fn rename_preview(
    app: AppHandle,
    path: String,
    new_path: String,
) -> Result<Counted<Vec<String>>, EngineError> {
    lock(&engine(&app)?).rename_preview(&path, &new_path)
}

#[tauri::command]
async fn rename_note(
    app: AppHandle,
    path: String,
    new_path: String,
) -> Result<Renamed, EngineError> {
    lock(&engine(&app)?).rename_note(&path, &new_path, |progress| {
        emit(&app, &Event::RenameProgress(progress));
    })
}

#[tauri::command]
async fn delete_preview(app: AppHandle, path: String) -> Result<Counted<Vec<String>>, EngineError> {
    lock(&engine(&app)?).delete_preview(&path)
}

#[tauri::command]
async fn delete_note(app: AppHandle, path: String) -> Result<(), EngineError> {
    lock(&engine(&app)?).delete_note(&path)
}

#[tauri::command]
async fn take_rename_report(app: AppHandle) -> Result<Option<Renamed>, EngineError> {
    lock(&engine(&app)?).take_rename_report()
}

#[tauri::command]
async fn resolve_links(
    app: AppHandle,
    from: String,
    targets: Vec<String>,
) -> Result<Counted<Vec<Resolved>>, EngineError> {
    lock(&engine(&app)?).resolve_links(&from, &targets)
}

#[tauri::command]
async fn note_tags(app: AppHandle) -> Result<Counted<Vec<NoteTags>>, EngineError> {
    lock(&engine(&app)?).note_tags()
}

#[tauri::command]
async fn note_types(app: AppHandle) -> Result<TypeList, EngineError> {
    lock(&engine(&app)?).note_types()
}

#[tauri::command]
async fn save_note_types(
    app: AppHandle,
    types: Vec<NoteType>,
    base_version: String,
) -> Result<TypeList, EngineError> {
    lock(&engine(&app)?).save_note_types(&types, &base_version)
}

#[tauri::command]
async fn records(app: AppHandle) -> Result<Counted<Vec<Record>>, EngineError> {
    lock(&engine(&app)?).records()
}

#[tauri::command]
async fn query(
    app: AppHandle,
    query: Query,
    today: String,
) -> Result<Counted<QueryResult>, EngineError> {
    lock(&engine(&app)?).query(&query, &today)
}

#[tauri::command]
async fn views(app: AppHandle) -> Result<ViewList, EngineError> {
    lock(&engine(&app)?).views()
}

#[tauri::command]
async fn searches(app: AppHandle) -> Result<SearchList, EngineError> {
    lock(&engine(&app)?).searches()
}

#[tauri::command]
async fn save_searches(
    app: AppHandle,
    searches: Vec<SavedSearch>,
    base_version: String,
) -> Result<SearchList, EngineError> {
    lock(&engine(&app)?).save_searches(&searches, &base_version)
}

#[tauri::command]
async fn calendar_link(app: AppHandle, link: String) -> Result<Calendar, EngineError> {
    calendar::link(&app, &link).await
}

#[tauri::command]
async fn calendar_events(
    app: AppHandle,
    from: String,
    to: String,
    refresh: bool,
) -> Result<Calendar, EngineError> {
    calendar::events(&app, &from, &to, refresh).await
}

#[tauri::command]
async fn save_views(
    app: AppHandle,
    views: Vec<View>,
    dashboards: Option<Vec<Dashboard>>,
    base_version: String,
) -> Result<ViewList, EngineError> {
    lock(&engine(&app)?).save_views(&views, dashboards.as_deref(), &base_version)
}

#[tauri::command]
async fn automations(app: AppHandle) -> Result<AutomationList, EngineError> {
    lock(&engine(&app)?).automations()
}

#[tauri::command]
async fn save_automations(
    app: AppHandle,
    rules: Vec<Automation>,
    base_version: String,
) -> Result<AutomationList, EngineError> {
    lock(&engine(&app)?).save_automations(&rules, &base_version)
}

#[tauri::command]
async fn create_record(
    app: AppHandle,
    note_type: String,
    path: String,
    values: Vec<Assignment>,
    today: String,
) -> Result<NoteVersion, EngineError> {
    lock(&engine(&app)?).create_record(&note_type, &path, &values, &today)
}

#[tauri::command]
async fn set_property(
    app: AppHandle,
    path: String,
    name: String,
    value: Option<String>,
    base_version: Option<String>,
    today: String,
) -> Result<Note, EngineError> {
    lock(&engine(&app)?).set_property(
        &path,
        &name,
        value.as_deref(),
        base_version.as_deref(),
        &today,
    )
}

#[tauri::command]
async fn tasks(app: AppHandle) -> Result<Counted<Vec<Task>>, EngineError> {
    lock(&engine(&app)?).tasks()
}

#[tauri::command]
async fn set_task(
    app: AppHandle,
    path: String,
    line: u32,
    raw: String,
    change: TaskChange,
    today: String,
) -> Result<Note, EngineError> {
    lock(&engine(&app)?).set_task(&path, line, &raw, &change, &today)
}

#[tauri::command]
async fn reminders(app: AppHandle) -> Result<Reminders, EngineError> {
    Ok(remind::sync(&app, &engine(&app)?))
}

#[tauri::command]
async fn set_reminders(app: AppHandle, on: bool, time: String) -> Result<Reminders, EngineError> {
    remind::choose(&app, on, &time)?;
    Ok(remind::sync(&app, &engine(&app)?))
}

#[tauri::command]
async fn logs(app: AppHandle, from: String, to: String) -> Result<Logs, EngineError> {
    lock(&engine(&app)?).logs(&from, &to)
}

#[tauri::command]
async fn log(app: AppHandle, date: String, change: LogChange) -> Result<Note, EngineError> {
    lock(&engine(&app)?).log(&date, &change)
}

/// A note saved while the window closes can change the reminders.
pub fn at_exit(app: &AppHandle) {
    if let Some(engine) = app.try_state::<Shared>() {
        remind::sync(app, engine.inner());
    }
}

#[tauri::command]
async fn backlinks(app: AppHandle, path: String) -> Result<Counted<Vec<Backlink>>, EngineError> {
    lock(&engine(&app)?).backlinks(&path)
}

#[tauri::command]
async fn outgoing_links(
    app: AppHandle,
    path: String,
) -> Result<Counted<Vec<Resolved>>, EngineError> {
    lock(&engine(&app)?).outgoing_links(&path)
}

#[tauri::command]
async fn graph(app: AppHandle, path: String, depth: u8) -> Result<Counted<Graph>, EngineError> {
    lock(&engine(&app)?).graph(&path, depth)
}

#[tauri::command]
async fn full_graph(app: AppHandle) -> Result<Counted<Graph>, EngineError> {
    lock(&engine(&app)?).full_graph()
}

#[tauri::command]
async fn render(app: AppHandle, path: String, text: String) -> Result<String, EngineError> {
    lock(&engine(&app)?).render(&path, &text)
}

#[tauri::command]
async fn save_image(app: AppHandle, data: String) -> Result<String, EngineError> {
    lock(&engine(&app)?).save_image(&data)
}

#[tauri::command]
async fn clip_page(
    app: AppHandle,
    url: String,
    whole_page: bool,
) -> Result<NoteVersion, EngineError> {
    clipper::clip(app, url, whole_page).await
}

#[tauri::command]
async fn ai_settings(app: AppHandle) -> Result<AiSettings, EngineError> {
    ai::settings(&app)
}

#[tauri::command]
async fn ai_configure(
    app: AppHandle,
    provider: AiProvider,
    local_model: String,
    cloud_model: String,
    key: Option<String>,
) -> Result<AiSettings, EngineError> {
    ai::configure(&app, provider, &local_model, &cloud_model, key)
}

#[tauri::command]
async fn ai_models() -> Result<Vec<String>, EngineError> {
    ai::models().await
}

#[tauri::command]
async fn ai_edit(app: AppHandle, action: AiAction, text: String) -> Result<AiText, EngineError> {
    ai::edit(app, action, text).await
}

#[tauri::command]
async fn ai_suggest(
    app: AppHandle,
    path: String,
    text: String,
) -> Result<AiSuggestions, EngineError> {
    ai::suggest(app, path, text).await
}

#[tauri::command]
async fn ai_ask(app: AppHandle, question: String) -> Result<AiAnswer, EngineError> {
    ai::answer(app, question).await
}

#[tauri::command]
async fn attach(
    app: AppHandle,
    window: WebviewWindow,
    paths: Vec<String>,
) -> Result<Vec<String>, EngineError> {
    media::attach(app, window, paths)
}

#[tauri::command]
async fn import_email(
    app: AppHandle,
    window: WebviewWindow,
    paths: Vec<String>,
) -> Result<Vec<String>, EngineError> {
    media::import_email(app, window, paths)
}

#[tauri::command]
async fn save_recording(app: AppHandle, data: String) -> Result<String, EngineError> {
    lock(&engine(&app)?).save_recording(&data)
}

#[tauri::command]
async fn save_annotated(app: AppHandle, path: String, data: String) -> Result<String, EngineError> {
    lock(&engine(&app)?).save_annotated(&path, &data)
}

#[tauri::command]
async fn save_drawing(app: AppHandle, strokes: Vec<Vec<[f32; 2]>>) -> Result<String, EngineError> {
    lock(&engine(&app)?).save_drawing(&strokes)
}

#[tauri::command]
async fn read_handwriting(strokes: Vec<Vec<[f32; 2]>>) -> Result<String, EngineError> {
    rnotes_engine::ink::read(&strokes)
}

#[tauri::command]
async fn scan(app: AppHandle) -> Result<Vec<String>, EngineError> {
    let engine = engine(&app)?;
    let folder = lock(&engine).folder_root()?;
    // The lock is not held while the scanner works.
    let pages = rnotes_engine::scan::pages()?;
    let mut engine = lock(&engine);
    if engine.folder_root()? != folder {
        return Err(EngineError::Other {
            message: "Another folder was opened during the scan.".into(),
        });
    }
    pages.iter().map(|page| engine.keep_scan(page)).collect()
}

#[tauri::command]
async fn open_file(app: AppHandle, window: WebviewWindow) -> Result<Option<Chosen>, EngineError> {
    let engine = engine(&app)?;
    // The engine is not locked while the dialog waits, so saving goes on.
    let chosen = app
        .dialog()
        .file()
        .set_parent(&window)
        .add_filter("Markdown and text", &["md", "markdown", "txt"])
        .blocking_pick_file();
    let Some(chosen) = chosen else {
        return Ok(None);
    };
    lock(&engine).open_file(&on_disk(chosen)?).map(Some)
}

#[tauri::command]
async fn read_file(app: AppHandle, path: String) -> Result<OpenedFile, EngineError> {
    lock(&engine(&app)?).read_file(&path)
}

#[tauri::command]
async fn save_file(
    app: AppHandle,
    path: String,
    text: String,
    base_version: String,
    edit: u32,
) -> Result<Saved, EngineError> {
    lock(&engine(&app)?).save_file(&path, &text, &base_version, edit)
}

#[tauri::command]
async fn keep_file_unsaved(
    app: AppHandle,
    path: String,
    text: String,
    base_version: String,
    edit: u32,
) -> Result<(), EngineError> {
    lock(&engine(&app)?).keep_file_unsaved(&path, &text, &base_version, edit)
}

/// The path of what a file dialog answered with.
fn on_disk(chosen: FilePath) -> Result<PathBuf, EngineError> {
    chosen.into_path().map_err(|error| EngineError::Other {
        message: error.to_string(),
    })
}

#[tauri::command]
async fn export_html(
    app: AppHandle,
    window: WebviewWindow,
    path: String,
    text: String,
) -> Result<Option<String>, EngineError> {
    let engine = engine(&app)?;
    let page = lock(&engine).export_page(&path, &text)?;
    let name = std::path::Path::new(&path).file_stem().unwrap_or_default();
    // The engine is not locked while the dialog waits, so saving goes on.
    let Some(chosen) = app
        .dialog()
        .file()
        .set_parent(&window)
        .set_file_name(format!("{}.html", name.to_string_lossy()))
        .add_filter("Web page", &["html"])
        .blocking_save_file()
    else {
        return Ok(None);
    };
    let to = on_disk(chosen)?;
    lock(&engine).write_export(&page, &to)?;
    Ok(Some(to.to_string_lossy().into_owned()))
}

#[tauri::command]
async fn note_names(app: AppHandle) -> Result<Vec<NoteName>, EngineError> {
    lock(&engine(&app)?).note_names()
}

#[tauri::command]
async fn search(app: AppHandle, query: String, limit: u32) -> Result<SearchResults, EngineError> {
    lock(&engine(&app)?).search(&query, limit)
}

#[tauri::command]
async fn index_state(app: AppHandle) -> Result<IndexState, EngineError> {
    lock(&engine(&app)?).index_state()
}

#[tauri::command]
async fn rebuild_index(app: AppHandle) -> Result<(), EngineError> {
    lock(&engine(&app)?).rebuild_index()
}
