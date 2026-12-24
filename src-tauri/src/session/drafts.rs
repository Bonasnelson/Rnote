//! Notes that have no file yet. Unlike the settings, this is the only copy of their text.

use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

#[cfg(test)]
#[path = "drafts_tests.rs"]
mod tests;

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Draft {
    pub id: u32,
    pub text: String,
    /// Caret position as the editor counts it, in UTF-16 code units.
    pub cursor: u32,
}

pub struct Drafts {
    file: PathBuf,
    /// One read or write at a time.
    lock: Mutex<()>,
}

impl Drafts {
    pub fn new(file: PathBuf) -> Self {
        Drafts {
            file,
            lock: Mutex::new(()),
        }
    }

    pub fn load(&self) -> Result<Vec<Draft>, String> {
        let _held = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        self.read().map_err(|error| error.to_string())
    }

    /// Writes the whole list beside the file, then renames it over.
    pub fn save(&self, drafts: &[Draft]) -> Result<(), String> {
        let _held = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let write = || -> io::Result<()> {
            // Moves a damaged file away first; a file that cannot be read stays untouched.
            self.read()?;
            if let Some(parent) = self.file.parent() {
                fs::create_dir_all(parent)?;
            }
            let partial = self.file.with_extension("tmp");
            let mut out = File::create(&partial)?;
            out.write_all(&serde_json::to_vec(drafts)?)?;
            out.sync_all()?;
            drop(out);
            fs::rename(&partial, &self.file)
        };
        write().map_err(|error| error.to_string())
    }

    /// The drafts on disk. A file that is not a list of drafts is renamed aside.
    fn read(&self) -> io::Result<Vec<Draft>> {
        let bytes = match fs::read(&self.file) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };
        if let Ok(drafts) = serde_json::from_slice(&bytes) {
            return Ok(drafts);
        }
        let mut number = 1;
        let aside = loop {
            let name = self.file.with_extension(format!("damaged-{number}.json"));
            if !name.try_exists()? {
                break name;
            }
            number += 1;
        };
        fs::rename(&self.file, aside)?;
        Ok(Vec::new())
    }
}
