//! The linked calendar, read only. Its private link lets anyone who has it read
//! the calendar: it is kept in Windows Credential Manager, never answered back
//! and never written to a log. The last feed read stays on this PC.

use std::{
    fs,
    path::PathBuf,
    time::{Duration, SystemTime},
};

use rnotes_engine::{contract::*, ical};
use tauri::{AppHandle, Manager};

use super::{ai_key, fetch};

const CACHE: &str = "calendar.ics";
const LIMIT: usize = 5 << 20;
const FRESH: Duration = Duration::from_secs(15 * 60);

fn other(message: impl Into<String>) -> EngineError {
    EngineError::Other {
        message: message.into(),
    }
}

/// A test run keeps its own entry, so that it never reaches the real link.
fn target() -> &'static str {
    if cfg!(debug_assertions) && std::env::var_os("RNOTES_DATA_DIR").is_some() {
        "RNotes test run: calendar link"
    } else {
        "RNotes: calendar link"
    }
}

fn cache(app: &AppHandle) -> Result<PathBuf, EngineError> {
    let data = app
        .path()
        .local_data_dir()
        .map_err(|error| other(error.to_string()))?;
    Ok(crate::data_dir(std::env::var_os("RNOTES_DATA_DIR"), data).join(CACHE))
}

/// Only an encrypted address: the link is the secret. `webcal` is how calendar
/// programs write the same thing.
fn address(link: &str) -> Option<String> {
    let link = link.trim();
    let rest = ["https://", "webcal://"].iter().find_map(|scheme| {
        let start = link.get(..scheme.len())?;
        start
            .eq_ignore_ascii_case(scheme)
            .then(|| &link[scheme.len()..])
    })?;
    (!rest.is_empty() && link.len() <= 1000 && link.chars().all(|c| c.is_ascii_graphic()))
        .then(|| format!("https://{rest}"))
}

/// The feed at `address`, only if it is a calendar.
async fn download(address: &str) -> Result<String, String> {
    let bytes = fetch::private_file(address, LIMIT).await?;
    let feed = String::from_utf8_lossy(&bytes);
    let feed = feed.trim_start_matches('\u{feff}').to_owned();
    ical::events(&feed, "2000-01-01", "2000-01-01")?;
    Ok(feed)
}

fn keep(path: &PathBuf, feed: &str) -> Result<(), EngineError> {
    let failed = |error: std::io::Error| other(format!("The calendar could not be kept: {error}"));
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory).map_err(failed)?;
    }
    let temporary = path.with_extension("ics.tmp");
    fs::write(&temporary, feed).map_err(failed)?;
    fs::rename(&temporary, path).map_err(failed)
}

/// Saves a link once it has answered with a calendar, or removes it and what
/// was read from it when `link` is empty.
pub async fn link(app: &AppHandle, link: &str) -> Result<Calendar, EngineError> {
    let path = cache(app)?;
    if link.trim().is_empty() {
        ai_key::delete(target()).map_err(other)?;
        if path.exists() {
            fs::remove_file(&path).map_err(|error| other(error.to_string()))?;
        }
    } else {
        let address = address(link).ok_or_else(|| {
            other("Paste the private calendar address. It starts with https:// or webcal://.")
        })?;
        let feed = download(&address)
            .await
            .map_err(|message| other(format!("The calendar could not be read. {message}")))?;
        keep(&path, &feed)?;
        ai_key::write(target(), &address).map_err(other)?;
    }
    Ok(Calendar {
        linked: ai_key::read(target()).is_some(),
        events: Vec::new(),
        problem: None,
    })
}

/// Reads the link again when asked or when what is kept is old. A calendar that
/// cannot be read leaves the last events and says why.
pub async fn events(
    app: &AppHandle,
    from: &str,
    to: &str,
    refresh: bool,
) -> Result<Calendar, EngineError> {
    let Some(address) = ai_key::read(target()) else {
        return Ok(Calendar {
            linked: false,
            events: Vec::new(),
            problem: None,
        });
    };
    let path = cache(app)?;
    let mut feed = fs::read_to_string(&path).ok();
    let old = fs::metadata(&path)
        .and_then(|found| found.modified())
        .ok()
        .and_then(|at| SystemTime::now().duration_since(at).ok())
        .is_none_or(|age| age > FRESH);
    let mut problem = None;
    if refresh || old || feed.is_none() {
        match download(&address).await {
            Ok(read) => {
                keep(&path, &read)?;
                feed = Some(read);
            }
            Err(message) => problem = Some(message),
        }
    }
    let events = match feed {
        Some(feed) => ical::events(&feed, from, to).map_err(other)?,
        None => Vec::new(),
    };
    Ok(Calendar {
        linked: true,
        events,
        problem,
    })
}

#[cfg(test)]
mod tests {
    use super::address;

    #[test]
    fn only_encrypted_links_are_taken() {
        assert_eq!(
            address(" webcal://example.com/a.ics ").as_deref(),
            Some("https://example.com/a.ics")
        );
        assert!(address("HTTPS://example.com/private-abc/basic.ics").is_some());
        for link in [
            "http://example.com/a.ics",
            "https://",
            "file:///c:/x.ics",
            "",
        ] {
            assert!(address(link).is_none(), "{link}");
        }
    }
}
