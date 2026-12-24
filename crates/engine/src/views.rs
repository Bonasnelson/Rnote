//! Saved views and the dashboards made of them, kept in `.rnotes/views.json`.

use serde::{Deserialize, Serialize};

use crate::{
    contract::{Dashboard, EngineError, View, ViewList},
    folder::Folder,
    store::{self, other},
    types,
};

const FILE: &str = "views.json";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stored {
    views: Vec<View>,
    #[serde(default)]
    dashboards: Vec<Dashboard>,
}

// A widget may name a view that is gone: deleting a view must not be refused.
fn check(views: &[View], dashboards: &[Dashboard]) -> Result<(), String> {
    types::names(views.iter().map(|view| view.name.as_str()))?;
    types::names(dashboards.iter().map(|board| board.name.as_str()))
}

pub(crate) fn load(folder: &Folder) -> Result<ViewList, EngineError> {
    let read = store::read::<Stored>(folder, FILE)?;
    let stored = match read.value {
        None => Ok(None),
        Some(stored) => stored
            .and_then(|stored| check(&stored.views, &stored.dashboards).map(|()| Some(stored))),
    };
    let (views, dashboards, problem) = match stored {
        Ok(Some(stored)) => (stored.views, stored.dashboards, None),
        Ok(None) => (Vec::new(), Vec::new(), None),
        Err(problem) => (Vec::new(), Vec::new(), Some(problem)),
    };
    Ok(ViewList {
        views,
        dashboards,
        version: read.version,
        problem,
    })
}

/// Writes over the file only if it still is version `base`. Without
/// `dashboards` those in the file stay.
pub(crate) fn save(
    folder: &Folder,
    views: &[View],
    dashboards: Option<&[Dashboard]>,
    base: &str,
) -> Result<ViewList, EngineError> {
    let dashboards = match dashboards {
        Some(dashboards) => dashboards.to_vec(),
        None => load(folder)?.dashboards,
    };
    check(views, &dashboards).map_err(other)?;
    let stored = Stored {
        views: views.to_vec(),
        dashboards,
    };
    let version = store::save(folder, FILE, &stored, base)?;
    Ok(ViewList {
        views: stored.views,
        dashboards: stored.dashboards,
        version,
        problem: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        contract::{Widget, WidgetKind},
        test_dir::TestDir,
    };

    fn board(name: &str) -> Dashboard {
        Dashboard {
            name: name.into(),
            widgets: vec![Widget {
                view: "Open".into(),
                kind: WidgetKind::Count,
            }],
        }
    }

    #[test]
    fn saving_views_keeps_the_dashboards_unless_new_ones_are_given() {
        let dir = TestDir::new("views-dashboards");
        let folder = Folder::open(&dir.0).unwrap();

        let first = save(&folder, &[], Some(&[board("Week")]), "").unwrap();
        let second = save(&folder, &[], None, &first.version).unwrap();
        assert_eq!(second.dashboards, [board("Week")]);
        assert_eq!(load(&folder).unwrap().dashboards, [board("Week")]);

        let twice = [board("Week"), board("week")];
        assert!(save(&folder, &[], Some(&twice), &second.version).is_err());
        assert_eq!(load(&folder).unwrap().dashboards, [board("Week")]);

        let cleared = save(&folder, &[], Some(&[]), &second.version).unwrap();
        assert!(load(&folder).unwrap().dashboards.is_empty());
        assert_ne!(cleared.version, first.version);
        assert!(save(&folder, &[], None, &first.version).is_err(), "stale");
    }
}
