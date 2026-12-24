//! Settings, open tabs, window and recent folders.
//! Command names here start with `session_`; `main.rs` routes by that prefix.

mod drafts;
mod store;

use drafts::{Draft, Drafts};
use std::sync::atomic::{AtomicBool, Ordering};
use store::{Place, Session, Store, Tab, TagColor, Theme};
use tauri::{
    App, Emitter, LogicalSize, Manager, Monitor, PhysicalPosition, PhysicalSize, State,
    WebviewWindow, Window, WindowEvent, Wry, ipc::Invoke,
};

/// Set once the interface listens: from then on it decides when the window closes,
/// so that unsaved text can be saved or asked about first.
#[derive(Default)]
struct HoldClose(AtomicBool);

#[tauri::command]
fn session_hold_close(hold: State<'_, HoldClose>) {
    hold.0.store(true, Ordering::Relaxed);
}

#[tauri::command]
fn session_close(window: WebviewWindow) -> Result<(), String> {
    window.destroy().map_err(|error| error.to_string())
}

#[tauri::command]
fn session_set_title(window: WebviewWindow, title: String) -> Result<(), String> {
    window.set_title(&title).map_err(|error| error.to_string())
}

#[tauri::command(async)]
fn session_load(store: State<'_, Store>) -> Session {
    store.view()
}

#[tauri::command(async)]
fn session_open_folder(store: State<'_, Store>, path: String) -> Result<(), String> {
    store.change(|data| data.opened(&path))
}

#[tauri::command(async)]
fn session_forget_folder(store: State<'_, Store>, path: String) -> Result<(), String> {
    store.change(|data| data.forget(&path))
}

#[tauri::command(async)]
fn session_save_tabs(
    store: State<'_, Store>,
    path: String,
    tabs: Vec<Tab>,
    active: Option<String>,
) -> Result<(), String> {
    store.change(|data| data.set_tabs(&path, tabs, active))
}

#[tauri::command(async)]
fn session_save_look(
    window: WebviewWindow,
    store: State<'_, Store>,
    theme: Theme,
    zoom: f64,
) -> Result<(), String> {
    // The title bar follows a fixed theme too.
    window
        .set_theme(native(theme))
        .map_err(|error| error.to_string())?;
    store.change(|data| data.set_look(theme, zoom))
}

#[tauri::command(async)]
fn session_tag_color(store: State<'_, Store>, name: String, color: TagColor) -> Result<(), String> {
    store.change(|data| data.set_tag_color(&name, color))
}

#[tauri::command(async)]
fn session_load_drafts(files: State<'_, Drafts>) -> Result<Vec<Draft>, String> {
    files.load()
}

#[tauri::command(async)]
fn session_save_drafts(files: State<'_, Drafts>, drafts: Vec<Draft>) -> Result<(), String> {
    files.save(&drafts)
}

/// None lets the window follow Windows.
fn native(theme: Theme) -> Option<tauri::Theme> {
    match theme {
        Theme::Windows => None,
        Theme::Light => Some(tauri::Theme::Light),
        Theme::Dark => Some(tauri::Theme::Dark),
    }
}

pub fn handler() -> impl Fn(Invoke<Wry>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        session_load,
        session_set_title,
        session_open_folder,
        session_forget_folder,
        session_save_tabs,
        session_save_look,
        session_tag_color,
        session_load_drafts,
        session_save_drafts,
        session_hold_close,
        session_close
    ]
}

pub fn setup(app: &mut App) -> tauri::Result<()> {
    // %APPDATA%\RNotes, as the architecture names it.
    let data = crate::data_dir(
        std::env::var_os("RNOTES_DATA_DIR"),
        app.path().config_dir()?,
    );
    let store = Store::open(data.join("session.json"));
    app.manage(Drafts::new(data.join("drafts.json")));
    if let Some(window) = app.get_webview_window("main") {
        window.set_theme(native(store.data().theme))?;
        restore(&window, store.data().window)?;
    }
    app.manage(store);
    app.manage(HoldClose::default());
    Ok(())
}

/// The part of a screen that is not under the taskbar: x, y, width, height.
fn bounds(monitor: &Monitor) -> (i32, i32, u32, u32) {
    let area = monitor.work_area();
    (
        area.position.x,
        area.position.y,
        area.size.width,
        area.size.height,
    )
}

/// Sets the smallest size and puts the window back where it was, if that is still on a screen.
/// The first time it goes in the middle.
fn restore(window: &WebviewWindow, place: Option<Place>) -> tauri::Result<()> {
    let mut first = None;
    if let Some(monitor) = window.current_monitor()? {
        // 720 x 480, or the screen's work area if that is smaller (DESIGN.md).
        let area = monitor
            .work_area()
            .size
            .to_logical::<f64>(monitor.scale_factor());
        window.set_min_size(Some(LogicalSize::new(
            area.width.min(720.0),
            area.height.min(480.0),
        )))?;
        first = Some(Place::first(bounds(&monitor), monitor.scale_factor()));
    }
    let Some(place) = place.or(first) else {
        return Ok(());
    };
    let screens: Vec<_> = window.available_monitors()?.iter().map(bounds).collect();
    if place.reachable(&screens) {
        window.set_position(PhysicalPosition::new(place.x, place.y))?;
        window.set_size(PhysicalSize::new(place.width, place.height))?;
    }
    if place.maximized {
        window.maximize()?;
    }
    Ok(())
}

/// Where the window is now. A maximized or minimized window keeps the last normal bounds.
fn place(window: &Window, last: Option<Place>) -> tauri::Result<Option<Place>> {
    let maximized = window.is_maximized()?;
    if maximized || window.is_minimized()? {
        return Ok(last.map(|last| Place { maximized, ..last }));
    }
    let (position, size) = (window.outer_position()?, window.inner_size()?);
    Ok(Some(Place {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
        maximized,
    }))
}

pub fn on_window_event(window: &Window, event: &WindowEvent) {
    let WindowEvent::CloseRequested { api, .. } = event else {
        return;
    };
    let held = window.try_state::<HoldClose>();
    if held.is_some_and(|hold| hold.0.load(Ordering::Relaxed)) {
        api.prevent_close();
        if let Err(error) = window.emit("close_requested", ()) {
            eprintln!("could not ask to close: {error}");
        }
    }
    let Some(store) = window.try_state::<Store>() else {
        return;
    };
    let saved = place(window, store.data().window)
        .map_err(|error| error.to_string())
        .and_then(|now| store.change(|data| data.window = now.or(data.window)));
    if let Err(error) = saved {
        eprintln!("window position not saved: {error}");
    }
}
