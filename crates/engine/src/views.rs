//! Saved views, kept in `.rnotes/views.json`.

use serde::{Deserialize, Serialize};

use crate::{
    contract::{EngineError, View, ViewList},
    folder::Folder,
    store::{self, other},
    types,
};

const FILE: &str = "views.json";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stored {
    views: Vec<View>,
}

fn check(views: &[View]) -> Result<(), String> {
    types::names(views.iter().map(|view| view.name.as_str()))
}

pub(crate) fn load(folder: &Folder) -> Result<ViewList, EngineError> {
    let read = store::read::<Stored>(folder, FILE)?;
    let views = match read.value {
        None => Ok(Vec::new()),
        Some(stored) => stored.and_then(|stored| check(&stored.views).map(|()| stored.views)),
    };
    let (views, problem) = match views {
        Ok(views) => (views, None),
        Err(problem) => (Vec::new(), Some(problem)),
    };
    Ok(ViewList {
        views,
        version: read.version,
        problem,
    })
}

/// Writes over the file only if it still is version `base`.
pub(crate) fn save(folder: &Folder, views: &[View], base: &str) -> Result<ViewList, EngineError> {
    check(views).map_err(other)?;
    let stored = Stored {
        views: views.to_vec(),
    };
    let version = store::save(folder, FILE, &stored, base)?;
    Ok(ViewList {
        views: stored.views,
        version,
        problem: None,
    })
}
