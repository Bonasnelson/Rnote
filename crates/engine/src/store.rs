//! The definition files of a folder, JSON kept in `.rnotes` beside the notes.

use std::{
    fs::{self, File},
    io::{self, Read},
    path::PathBuf,
};

use serde::{Serialize, de::DeserializeOwned};

use crate::{
    contract::EngineError,
    folder::{Folder, io_error, unavailable},
    note::version,
    write,
};

/// More than this is not a file of definitions anyone wrote.
const LIMIT: u64 = 1 << 20;

/// What a definition file holds. `None`: there is no file yet.
pub(crate) struct Read1<T> {
    /// Empty if there is no file, or none of it can be written over.
    pub version: String,
    pub value: Option<Result<T, String>>,
}

pub(crate) fn other(message: String) -> EngineError {
    EngineError::Other { message }
}

/// Where the file is, refused if a link stands on the way.
fn file(folder: &Folder, name: &str) -> Result<PathBuf, EngineError> {
    // A folder that is gone must not look like one with no file, or be made again.
    fs::read_dir(folder.root()).map_err(unavailable)?;
    let directory = folder.root().join(".rnotes");
    let file = directory.join(name);
    for (path, is_directory) in [(&directory, true), (&file, false)] {
        match fs::symlink_metadata(path) {
            Ok(found) if found.file_type().is_symlink() => {
                return Err(EngineError::OutsideFolder);
            }
            Ok(found) if is_directory && !found.is_dir() => {
                return Err(other(".rnotes is a file, not a folder".to_owned()));
            }
            Ok(_) => {}
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(io_error(error)),
            Err(_) => {}
        }
    }
    Ok(file)
}

pub(crate) fn read<T: DeserializeOwned>(
    folder: &Folder,
    name: &str,
) -> Result<Read1<T>, EngineError> {
    let file = file(folder, name)?;
    write::settle(&file).map_err(io_error)?;
    let mut bytes = Vec::new();
    match File::open(&file) {
        Ok(open) => open
            .take(LIMIT + 1)
            .read_to_end(&mut bytes)
            .map_err(io_error)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(Read1 {
                version: String::new(),
                value: None,
            });
        }
        Err(error) => return Err(io_error(error)),
    };
    // Not all of it was read, so no version of it is given to write over.
    if bytes.len() as u64 > LIMIT {
        return Ok(Read1 {
            version: String::new(),
            value: Some(Err("the file is larger than 1 MB".to_owned())),
        });
    }
    // Some Windows editors start a file with a byte order mark.
    let json = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
    Ok(Read1 {
        version: version(&bytes),
        value: Some(serde_json::from_slice(json).map_err(|error| error.to_string())),
    })
}

/// Writes `value` if the file still is version `base`, and answers its new version.
pub(crate) fn save<T: Serialize>(
    folder: &Folder,
    name: &str,
    value: &T,
    base: &str,
) -> Result<String, EngineError> {
    let found = read::<serde_json::Value>(folder, name)?.version;
    if found != base {
        return Err(EngineError::Conflict {
            version: found,
            their_copy: None,
        });
    }
    let file = file(folder, name)?;
    let bytes = serde_json::to_vec_pretty(value).map_err(|error| other(error.to_string()))?;
    if bytes.len() as u64 > LIMIT {
        return Err(other("too much to keep in one file".to_owned()));
    }
    if found.is_empty() {
        if let Some(directory) = file.parent() {
            fs::create_dir_all(directory).map_err(io_error)?;
        }
        write::create(&file, &bytes).map_err(io_error)?;
    } else if let Some(copy) = write::replace(&file, &bytes, base).map_err(io_error)? {
        return Err(EngineError::Conflict {
            version: version(&bytes),
            their_copy: Some(copy),
        });
    }
    Ok(version(&bytes))
}
