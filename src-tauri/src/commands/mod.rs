//! Thin adapter from contract calls to the engine.
//! Commands are async so they run off the window's main thread.

use rnotes_engine::contract::*;
use tauri::{AppHandle, Emitter, Wry, ipc::Invoke};

pub fn handler() -> impl Fn(Invoke<Wry>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        open_folder,
        list_entries,
        rescan,
        pending_recovery,
        read_note,
        save_note,
        create_note,
        save_copy,
        keep_unsaved,
        list_recovery,
        discard_recovery,
        rename_preview,
        rename_note,
        delete_preview,
        delete_note,
        take_rename_report,
        resolve_links,
        backlinks,
        outgoing_links,
        graph,
        note_names,
        search,
        index_state,
        rebuild_index,
    ]
}

/// Sends an engine event to the interface.
#[allow(dead_code)] // used when the engine is connected
pub fn emit(app: &AppHandle, event: &Event) {
    let (name, payload) = event.parts();
    if let Err(error) = app.emit(&name, payload) {
        eprintln!("event {name} was not sent: {error}");
    }
}

#[tauri::command]
async fn open_folder(path: String) -> Result<FolderInfo, EngineError> {
    let _ = path;
    Err(EngineError::NotAvailableYet)
}

#[tauri::command]
async fn list_entries() -> Result<Vec<Entry>, EngineError> {
    Err(EngineError::NotAvailableYet)
}

#[tauri::command]
async fn rescan() -> Result<(), EngineError> {
    Err(EngineError::NotAvailableYet)
}

#[tauri::command]
async fn pending_recovery() -> Result<Vec<PendingRecovery>, EngineError> {
    Err(EngineError::NotAvailableYet)
}

#[tauri::command]
async fn read_note(path: String) -> Result<Note, EngineError> {
    let _ = path;
    Err(EngineError::NotAvailableYet)
}

#[tauri::command]
async fn save_note(
    path: String,
    text: String,
    base_version: String,
    edit: u32,
) -> Result<Saved, EngineError> {
    let _ = path;
    let _ = text;
    let _ = base_version;
    let _ = edit;
    Err(EngineError::NotAvailableYet)
}

#[tauri::command]
async fn create_note(path: String, text: Option<String>) -> Result<NoteVersion, EngineError> {
    let _ = path;
    let _ = text;
    Err(EngineError::NotAvailableYet)
}

#[tauri::command]
async fn save_copy(path: String, text: String) -> Result<NoteVersion, EngineError> {
    let _ = path;
    let _ = text;
    Err(EngineError::NotAvailableYet)
}

#[tauri::command]
async fn keep_unsaved(
    path: String,
    text: String,
    base_version: String,
    edit: u32,
) -> Result<(), EngineError> {
    let _ = path;
    let _ = text;
    let _ = base_version;
    let _ = edit;
    Err(EngineError::NotAvailableYet)
}

#[tauri::command]
async fn list_recovery() -> Result<Vec<Recovered>, EngineError> {
    Err(EngineError::NotAvailableYet)
}

#[tauri::command]
async fn discard_recovery(path: String) -> Result<(), EngineError> {
    let _ = path;
    Err(EngineError::NotAvailableYet)
}

#[tauri::command]
async fn rename_preview(
    path: String,
    new_path: String,
) -> Result<Counted<Vec<String>>, EngineError> {
    let _ = path;
    let _ = new_path;
    Err(EngineError::NotAvailableYet)
}

#[tauri::command]
async fn rename_note(path: String, new_path: String) -> Result<Renamed, EngineError> {
    let _ = path;
    let _ = new_path;
    Err(EngineError::NotAvailableYet)
}

#[tauri::command]
async fn delete_preview(path: String) -> Result<Counted<Vec<String>>, EngineError> {
    let _ = path;
    Err(EngineError::NotAvailableYet)
}

#[tauri::command]
async fn delete_note(path: String) -> Result<(), EngineError> {
    let _ = path;
    Err(EngineError::NotAvailableYet)
}

#[tauri::command]
async fn take_rename_report() -> Result<Option<Renamed>, EngineError> {
    Err(EngineError::NotAvailableYet)
}

#[tauri::command]
async fn resolve_links(
    from: String,
    targets: Vec<String>,
) -> Result<Counted<Vec<Resolved>>, EngineError> {
    let _ = from;
    let _ = targets;
    Err(EngineError::NotAvailableYet)
}

#[tauri::command]
async fn backlinks(path: String) -> Result<Counted<Vec<Backlink>>, EngineError> {
    let _ = path;
    Err(EngineError::NotAvailableYet)
}

#[tauri::command]
async fn outgoing_links(path: String) -> Result<Counted<Vec<Resolved>>, EngineError> {
    let _ = path;
    Err(EngineError::NotAvailableYet)
}

#[tauri::command]
async fn graph(path: String, depth: u8) -> Result<Counted<Graph>, EngineError> {
    let _ = path;
    let _ = depth;
    Err(EngineError::NotAvailableYet)
}

#[tauri::command]
async fn note_names() -> Result<Vec<NoteName>, EngineError> {
    Err(EngineError::NotAvailableYet)
}

#[tauri::command]
async fn search(query: String, limit: u32) -> Result<SearchResults, EngineError> {
    let _ = query;
    let _ = limit;
    Err(EngineError::NotAvailableYet)
}

#[tauri::command]
async fn index_state() -> Result<IndexState, EngineError> {
    Err(EngineError::NotAvailableYet)
}

#[tauri::command]
async fn rebuild_index() -> Result<(), EngineError> {
    Err(EngineError::NotAvailableYet)
}
