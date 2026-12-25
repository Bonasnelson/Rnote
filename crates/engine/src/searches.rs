//! Saved searches, kept in `.rnotes/searches.json`.

use serde::{Deserialize, Serialize};

use crate::{
    contract::{EngineError, SavedSearch, SearchList},
    folder::Folder,
    store::{self, other},
    types,
};

const FILE: &str = "searches.json";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stored {
    searches: Vec<SavedSearch>,
}

fn check(searches: &[SavedSearch]) -> Result<(), String> {
    types::names(searches.iter().map(|search| search.name.as_str()))
}

pub(crate) fn load(folder: &Folder) -> Result<SearchList, EngineError> {
    let read = store::read::<Stored>(folder, FILE)?;
    let stored = match read.value {
        None => Ok(Vec::new()),
        Some(stored) => stored.and_then(|stored| check(&stored.searches).map(|()| stored.searches)),
    };
    let (searches, problem) = match stored {
        Ok(searches) => (searches, None),
        Err(problem) => (Vec::new(), Some(problem)),
    };
    Ok(SearchList {
        searches,
        version: read.version,
        problem,
    })
}

/// Writes over the file only if it still is version `base`.
pub(crate) fn save(
    folder: &Folder,
    searches: &[SavedSearch],
    base: &str,
) -> Result<SearchList, EngineError> {
    check(searches).map_err(other)?;
    let stored = Stored {
        searches: searches.to_vec(),
    };
    let version = store::save(folder, FILE, &stored, base)?;
    Ok(SearchList {
        searches: stored.searches,
        version,
        problem: None,
    })
}
