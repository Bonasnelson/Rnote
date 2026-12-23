//! Thin adapter from contract calls to the engine.

use tauri::{Wry, ipc::Invoke};

pub fn handler() -> impl Fn(Invoke<Wry>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![]
}
