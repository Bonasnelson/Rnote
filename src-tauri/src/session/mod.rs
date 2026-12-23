//! Settings, open tabs, window and recent folders.
//! Command names here start with `session_`; `main.rs` routes by that prefix.

use tauri::{App, Window, WindowEvent, Wry, ipc::Invoke};

pub fn handler() -> impl Fn(Invoke<Wry>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![]
}

pub fn setup(_app: &mut App) -> tauri::Result<()> {
    Ok(())
}

pub fn on_window_event(_window: &Window, _event: &WindowEvent) {}
