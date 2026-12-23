#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod session;

use tauri::{Manager, WebviewWindow};

fn main() {
    let engine_commands = commands::handler();
    let session_commands = session::handler();
    tauri::Builder::default()
        // Registered first so a second start does nothing but focus this window.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                disable_browser_shortcuts(&window)?;
            }
            session::setup(app)?;
            Ok(())
        })
        .on_window_event(session::on_window_event)
        .invoke_handler(move |invoke| {
            if invoke.message.command().starts_with("session_") {
                session_commands(invoke)
            } else {
                engine_commands(invoke)
            }
        })
        .run(tauri::generate_context!())
        .expect("the window could not start");
}

/// Print, find, zoom and reload in WebView2 would collide with the app's keys.
fn disable_browser_shortcuts(window: &WebviewWindow) -> tauri::Result<()> {
    window.with_webview(|webview| {
        use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Settings3;
        use windows_core::Interface;
        let result = unsafe {
            webview
                .controller()
                .CoreWebView2()
                .and_then(|core| core.Settings())
                .and_then(|settings| settings.cast::<ICoreWebView2Settings3>())
                .and_then(|settings| settings.SetAreBrowserAcceleratorKeysEnabled(false))
        };
        if let Err(error) = result {
            eprintln!("browser shortcuts stay on: {error}");
        }
    })
}
