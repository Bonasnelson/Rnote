//! What the shell remembers between runs, in one small JSON file.
//! Losing the file loses no note text, so a damaged one gives defaults.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};

#[cfg(test)]
#[path = "store_tests.rs"]
mod tests;

const RECENT: usize = 10;

#[derive(Serialize, Deserialize, Default, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Theme {
    Windows,
    Light,
    #[default]
    Dark,
}

/// The colours `DESIGN.md` allows for a tag.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum TagColor {
    Blue,
    Green,
    Orange,
    Red,
    Pink,
    Purple,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Tab {
    pub path: String,
    /// Caret position as the editor counts it, in UTF-16 code units.
    pub cursor: u32,
}

#[derive(Serialize, Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Folder {
    pub path: String,
    pub tabs: Vec<Tab>,
    pub active: Option<String>,
}

/// The window's outer position and inner size in physical pixels.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub struct Place {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
}

impl Place {
    /// Where the window opens the first time: 1280 x 820, or as much of that as the work area
    /// `(x, y, width, height)` has, in its middle.
    pub fn first((x, y, width, height): (i32, i32, u32, u32), scale: f64) -> Self {
        let fit = |size: f64, room: u32| ((size * scale).round() as u32).min(room);
        let (wide, high) = (fit(1280.0, width), fit(820.0, height));
        Place {
            x: x + ((width - wide) / 2) as i32,
            y: y + ((height - high) / 2) as i32,
            width: wide,
            height: high,
            maximized: false,
        }
    }

    /// Whether enough of the title bar is on a screen `(x, y, width, height)` to drag it.
    pub fn reachable(&self, screens: &[(i32, i32, u32, u32)]) -> bool {
        screens.iter().any(|&(x, y, width, height)| {
            let left = i64::from(self.x.max(x));
            let right =
                (i64::from(self.x) + i64::from(self.width)).min(i64::from(x) + i64::from(width));
            let low = i64::from(y) + i64::from(height) - 32;
            right - left >= 100 && self.y >= y && i64::from(self.y) <= low
        })
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Data {
    pub theme: Theme,
    pub zoom: f64,
    /// Recent folders, newest first.
    pub folders: Vec<Folder>,
    pub window: Option<Place>,
    /// Keyed by the tag's name in lower case: `Work` and `work` are one tag.
    pub tag_colors: BTreeMap<String, TagColor>,
}

impl Default for Data {
    fn default() -> Self {
        Data {
            theme: Theme::default(),
            zoom: 1.0,
            folders: Vec::new(),
            window: None,
            tag_colors: BTreeMap::new(),
        }
    }
}

/// Windows ignores letter case in paths.
fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

impl Data {
    pub fn opened(&mut self, path: &str) {
        let mut folder = match self.folders.iter().position(|f| same(&f.path, path)) {
            Some(at) => self.folders.remove(at),
            None => Folder::default(),
        };
        folder.path = path.into();
        self.folders.insert(0, folder);
        self.folders.truncate(RECENT);
    }

    pub fn forget(&mut self, path: &str) {
        self.folders.retain(|f| !same(&f.path, path));
    }

    pub fn set_tabs(&mut self, path: &str, tabs: Vec<Tab>, active: Option<String>) {
        if let Some(folder) = self.folders.iter_mut().find(|f| same(&f.path, path)) {
            folder.tabs = tabs;
            folder.active = active;
        }
    }

    pub fn set_look(&mut self, theme: Theme, zoom: f64) {
        self.theme = theme;
        self.zoom = zoom.clamp(0.7, 2.0);
    }

    pub fn set_tag_color(&mut self, name: &str, color: TagColor) {
        self.tag_colors.insert(name.to_lowercase(), color);
    }
}

#[derive(Serialize)]
pub struct Recent {
    #[serde(flatten)]
    pub folder: Folder,
    /// False while the folder is missing or cannot be reached. It stays listed.
    pub available: bool,
}

#[derive(Serialize)]
pub struct Session {
    pub theme: Theme,
    pub zoom: f64,
    pub folders: Vec<Recent>,
    #[serde(rename = "tagColors")]
    pub tag_colors: BTreeMap<String, TagColor>,
}

pub struct Store {
    file: PathBuf,
    data: Mutex<Data>,
}

impl Store {
    pub fn open(file: PathBuf) -> Self {
        let data = fs::read(&file)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Store {
            file,
            data: Mutex::new(data),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Data> {
        self.data.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn data(&self) -> Data {
        self.lock().clone()
    }

    pub fn view(&self) -> Session {
        // Cloned first: a slow network drive must not hold the lock.
        let data = self.data();
        let folders = data.folders.into_iter().map(|folder| Recent {
            available: Path::new(&folder.path).is_dir(),
            folder,
        });
        Session {
            theme: data.theme,
            zoom: data.zoom,
            folders: folders.collect(),
            tag_colors: data.tag_colors,
        }
    }

    /// Applies `edit` and writes the file, replacing it in one step.
    pub fn change(&self, edit: impl FnOnce(&mut Data)) -> Result<(), String> {
        let mut data = self.lock();
        edit(&mut data);
        let write = || -> std::io::Result<()> {
            if let Some(parent) = self.file.parent() {
                fs::create_dir_all(parent)?;
            }
            let partial = self.file.with_extension("tmp");
            fs::write(&partial, serde_json::to_vec(&*data)?)?;
            fs::rename(&partial, &self.file)
        };
        write().map_err(|error| error.to_string())
    }
}
