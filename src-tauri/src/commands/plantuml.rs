//! PlantUML: draws a diagram with the jar the person chose and their own Java,
//! in PlantUML's sandbox, so a note can read no file and reach no address.

use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use tauri::{AppHandle, Manager, WebviewWindow, Wry, ipc::Invoke};
use tauri_plugin_dialog::DialogExt;

const SOURCE: usize = 50_000;
const DRAWING: u64 = 4 << 20;
const PATIENCE: Duration = Duration::from_secs(20);

/// Runs `command` with `source` on its input and answers the SVG it writes.
fn run(mut command: Command, source: &str, patience: Duration) -> Result<String, String> {
    if source.len() > SOURCE {
        return Err("The diagram is too long to draw.".into());
    }
    #[cfg(windows)]
    {
        // No console window.
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "Java was not found. PlantUML needs it.".to_owned())?;
    let input = child.stdin.take();
    let output = child.stdout.take();
    let source = source.to_owned();
    // Both on their own threads, so that neither pipe filling up can hang this one.
    thread::spawn(move || {
        if let Some(mut input) = input {
            let _ = input.write_all(source.as_bytes());
        }
    });
    let reader = thread::spawn(move || {
        let mut drawn = Vec::new();
        if let Some(output) = output {
            let _ = output.take(DRAWING).read_to_end(&mut drawn);
        }
        drawn
    });
    let started = Instant::now();
    while !matches!(child.try_wait(), Ok(Some(_))) {
        if started.elapsed() > patience {
            let _ = child.kill();
            let _ = child.wait();
            return Err("The diagram took too long to draw.".into());
        }
        thread::sleep(Duration::from_millis(20));
    }
    let drawn = String::from_utf8_lossy(&reader.join().unwrap_or_default()).into_owned();
    // A mistake in the diagram comes back as a drawing that says so.
    if drawn.contains("<svg") {
        Ok(drawn)
    } else {
        Err("PlantUML drew nothing.".into())
    }
}

/// The file that remembers which jar was chosen. Only the dialog writes it.
fn choice(app: &AppHandle) -> Option<PathBuf> {
    let data = app.path().local_data_dir().ok()?;
    Some(crate::data_dir(std::env::var_os("RNOTES_DATA_DIR"), data).join("plantuml.txt"))
}

fn jar(app: &AppHandle) -> Option<PathBuf> {
    let written = std::fs::read_to_string(choice(app)?).ok()?;
    Some(PathBuf::from(written.trim())).filter(|jar| is_jar(jar))
}

fn is_jar(path: &Path) -> bool {
    path.extension()
        .is_some_and(|end| end.eq_ignore_ascii_case("jar"))
        && path.is_file()
}

#[tauri::command]
async fn plantuml_jar(app: AppHandle) -> Option<String> {
    jar(&app).map(|jar| jar.display().to_string())
}

/// Asks for the jar with the system's own dialog, so that no page can name a
/// program to run. Answers the jar now remembered.
#[tauri::command]
async fn plantuml_choose(app: AppHandle, window: WebviewWindow) -> Result<Option<String>, String> {
    let chosen = app
        .dialog()
        .file()
        .set_parent(&window)
        .add_filter("plantuml.jar", &["jar"])
        .blocking_pick_file();
    if let Some(chosen) = chosen {
        let path = chosen.into_path().map_err(|error| error.to_string())?;
        if !is_jar(&path) {
            return Err("That is not a jar file.".into());
        }
        let file = choice(&app).ok_or("There is nowhere to remember it.")?;
        if let Some(folder) = file.parent() {
            std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
        }
        std::fs::write(file, path.display().to_string()).map_err(|error| error.to_string())?;
    }
    Ok(plantuml_jar(app).await)
}

#[tauri::command]
async fn plantuml_render(app: AppHandle, source: String) -> Result<String, String> {
    let jar = jar(&app).ok_or("Choose plantuml.jar first.")?;
    let mut java = Command::new("java");
    java.env("PLANTUML_SECURITY_PROFILE", "SANDBOX")
        .args([
            "-Djava.awt.headless=true",
            "-DPLANTUML_SECURITY_PROFILE=SANDBOX",
        ])
        .arg("-jar")
        .arg(jar)
        .args(["-tsvg", "-pipe", "-charset", "UTF-8"]);
    run(java, &source, PATIENCE)
}

pub(crate) fn handler() -> impl Fn(Invoke<Wry>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![plantuml_jar, plantuml_choose, plantuml_render]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell(line: &str) -> Command {
        let mut command = Command::new("cmd");
        command.args(["/c", line]);
        command
    }

    #[test]
    fn a_drawing_is_returned_even_when_the_program_reports_an_error_in_it() {
        let drawn = run(shell("echo ^<svg^>ok^</svg^>& exit 1"), "a -> b", PATIENCE);
        assert!(drawn.unwrap().starts_with("<svg>ok</svg>"));
    }

    #[test]
    fn what_is_no_drawing_is_a_problem() {
        let drawn = run(shell("echo broken"), "a -> b", PATIENCE);
        assert_eq!(drawn, Err("PlantUML drew nothing.".into()));
    }

    #[test]
    fn a_long_diagram_is_not_started() {
        let long = "a".repeat(SOURCE + 1);
        let drawn = run(shell("echo ^<svg/^>"), &long, PATIENCE);
        assert_eq!(drawn, Err("The diagram is too long to draw.".into()));
    }

    #[test]
    fn a_program_that_does_not_finish_is_stopped() {
        let mut waits = Command::new("ping");
        waits.args(["-n", "20", "127.0.0.1"]);
        let started = Instant::now();
        let drawn = run(waits, "a -> b", Duration::from_millis(300));
        assert_eq!(drawn, Err("The diagram took too long to draw.".into()));
        assert!(started.elapsed() < Duration::from_secs(10));
    }

    #[test]
    fn a_missing_program_is_a_problem() {
        let drawn = run(Command::new("rnotes-no-such-java"), "a -> b", PATIENCE);
        assert_eq!(drawn, Err("Java was not found. PlantUML needs it.".into()));
    }
}
