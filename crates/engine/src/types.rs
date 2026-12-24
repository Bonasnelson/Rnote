//! The note types of a folder, kept in `.rnotes/types.json` beside the notes,
//! and whether a property's value fits its kind.

use std::{
    collections::HashSet,
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{
    contract::{EngineError, NoteType, PropertyDef, PropertyKind, PropertyValue, Record, TypeList},
    folder::{Folder, io_error, unavailable},
    index::Properties,
    note::version,
    write,
};

/// More than this is not a list of types anyone wrote.
const LIMIT: u64 = 1 << 20;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stored {
    types: Vec<NoteType>,
}

pub(crate) fn load(folder: &Folder) -> Result<TypeList, EngineError> {
    let (version, read) = read(&file(folder)?)?;
    let (types, problem) = match read {
        Ok(types) => (types, None),
        Err(problem) => (Vec::new(), Some(problem)),
    };
    Ok(TypeList {
        types,
        version,
        problem,
    })
}

/// Writes over the file only if it still is version `base`.
pub(crate) fn save(
    folder: &Folder,
    types: &[NoteType],
    base: &str,
) -> Result<TypeList, EngineError> {
    check(types).map_err(other)?;
    let file = file(folder)?;
    let (found, _) = read(&file)?;
    if found != base {
        return Err(EngineError::Conflict {
            version: found,
            their_copy: None,
        });
    }
    let stored = Stored {
        types: types.to_vec(),
    };
    let bytes = serde_json::to_vec_pretty(&stored).map_err(|error| other(error.to_string()))?;
    if bytes.len() as u64 > LIMIT {
        return Err(other("too many types to keep".to_owned()));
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
    Ok(TypeList {
        types: stored.types,
        version: version(&bytes),
        problem: None,
    })
}

fn other(message: String) -> EngineError {
    EngineError::Other { message }
}

/// Where the definitions are, refused if a link stands on the way.
fn file(folder: &Folder) -> Result<PathBuf, EngineError> {
    // A folder that is gone must not look like one with no file, or be made again.
    fs::read_dir(folder.root()).map_err(unavailable)?;
    let directory = folder.root().join(".rnotes");
    let file = directory.join("types.json");
    for path in [&directory, &file] {
        match fs::symlink_metadata(path) {
            Ok(found) if found.file_type().is_symlink() => {
                return Err(EngineError::OutsideFolder);
            }
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(io_error(error)),
            _ => {}
        }
    }
    Ok(file)
}

/// The file's version, empty if there is none, and its types or why not.
fn read(file: &Path) -> Result<(String, Result<Vec<NoteType>, String>), EngineError> {
    write::settle(file).map_err(io_error)?;
    let mut bytes = Vec::new();
    match File::open(file) {
        Ok(open) => open
            .take(LIMIT + 1)
            .read_to_end(&mut bytes)
            .map_err(io_error)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok((String::new(), Ok(starters())));
        }
        Err(error) => return Err(io_error(error)),
    };
    // Not all of it was read, so no version of it is given to write over.
    if bytes.len() as u64 > LIMIT {
        return Ok((
            String::new(),
            Err("the file is larger than 1 MB".to_owned()),
        ));
    }
    let types = serde_json::from_slice::<Stored>(&bytes)
        .map_err(|error| error.to_string())
        .and_then(|stored| check(&stored.types).map(|()| stored.types));
    Ok((version(&bytes), types))
}

fn check(types: &[NoteType]) -> Result<(), String> {
    names(types.iter().map(|kind| kind.name.as_str()))?;
    for kind in types {
        names(
            kind.properties
                .iter()
                .map(|property| property.name.as_str()),
        )?;
        for property in &kind.properties {
            let name = &property.name;
            if ["type", "tags"].contains(&name.to_lowercase().as_str()) {
                return Err(format!("\"{name}\" cannot be the name of a property"));
            }
            let listed = matches!(property.kind, PropertyKind::Status | PropertyKind::Select);
            if listed == property.options.is_empty() {
                return Err(format!(
                    "\"{name}\": a status or a select needs options, another kind none"
                ));
            }
            let mut seen = HashSet::new();
            for option in &property.options {
                let odd = option.is_empty()
                    || option.trim() != option
                    || option.chars().any(char::is_control);
                if odd || !seen.insert(option.to_lowercase()) {
                    return Err(format!(
                        "\"{name}\": the option \"{option}\" cannot be used"
                    ));
                }
            }
        }
    }
    Ok(())
}

/// Each a name a front matter line can hold, and once whatever its case.
fn names<'a>(all: impl Iterator<Item = &'a str>) -> Result<(), String> {
    let mut seen = HashSet::new();
    for name in all {
        let usable = name.starts_with(char::is_alphanumeric)
            && !name.ends_with(' ')
            && (name.chars()).all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'));
        if !usable {
            return Err(format!("\"{name}\" cannot be used as a name"));
        }
        if !seen.insert(name.to_lowercase()) {
            return Err(format!("\"{name}\" is there twice"));
        }
    }
    Ok(())
}

/// What a folder has until its own are saved.
fn starters() -> Vec<NoteType> {
    use PropertyKind::{Date, Number, Select, Status, Text, Url};
    let kind = |name: &str, properties: &[(&str, PropertyKind, &[&str])]| NoteType {
        name: name.to_owned(),
        properties: (properties.iter())
            .map(|&(name, kind, options)| PropertyDef {
                name: name.to_owned(),
                kind,
                options: options.iter().map(|&option| option.to_owned()).collect(),
            })
            .collect(),
    };
    let progress: &[&str] = &["not started", "active", "on hold", "done"];
    vec![
        kind(
            "project",
            &[
                ("status", Status, progress),
                ("start", Date, &[]),
                ("due", Date, &[]),
            ],
        ),
        kind("meeting", &[("date", Date, &[]), ("attendees", Text, &[])]),
        kind("research", &[("source", Url, &[])]),
        kind(
            "idea",
            &[("status", Status, &["new", "exploring", "kept", "dropped"])],
        ),
        kind("person", &[("email", Text, &[]), ("company", Text, &[])]),
        kind(
            "book",
            &[
                ("author", Text, &[]),
                ("status", Status, &["to read", "reading", "done"]),
                ("rating", Number, &[]),
            ],
        ),
        kind(
            "task",
            &[
                ("status", Status, &["to do", "doing", "done"]),
                ("due", Date, &[]),
                ("priority", Select, &["low", "medium", "high"]),
            ],
        ),
    ]
}

/// The note as a record, if the type it names is one of `types`.
pub(crate) fn record(types: &[NoteType], path: String, properties: Properties) -> Option<Record> {
    let written = |name: &str| {
        let name = name.to_lowercase();
        (properties.iter()).find(|(key, _)| key.to_lowercase() == name)
    };
    let named = written("type")?.1.as_ref()?.to_lowercase();
    let kind = types
        .iter()
        .find(|kind| kind.name.to_lowercase() == named)?;
    let values = (kind.properties.iter())
        .filter_map(|property| {
            let value = written(&property.name)?.1.clone();
            Some(PropertyValue {
                name: property.name.clone(),
                valid: value.as_deref().is_some_and(|value| fits(property, value)),
                value,
            })
        })
        .collect();
    Some(Record {
        path,
        note_type: kind.name.clone(),
        values,
    })
}

/// Whether a written value is one the property's kind takes.
pub(crate) fn fits(property: &PropertyDef, value: &str) -> bool {
    match property.kind {
        PropertyKind::Text => true,
        PropertyKind::Number => value.parse().is_ok_and(f64::is_finite),
        PropertyKind::Date => is_date(value),
        PropertyKind::Url => {
            let value = value.to_ascii_lowercase();
            ["http://", "https://", "mailto:"]
                .iter()
                .any(|start| value.len() > start.len() && value.starts_with(start))
        }
        PropertyKind::Checkbox => {
            value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("false")
        }
        PropertyKind::Status | PropertyKind::Select => {
            let value = value.to_lowercase();
            (property.options.iter()).any(|option| option.to_lowercase() == value)
        }
    }
}

/// `YYYY-MM-DD`, a day the calendar has.
fn is_date(value: &str) -> bool {
    let shaped = value.len() == 10
        && (value.bytes().enumerate()).all(|(at, byte)| match at {
            4 | 7 => byte == b'-',
            _ => byte.is_ascii_digit(),
        });
    if !shaped {
        return false;
    }
    let part = |from: usize, to: usize| value[from..to].parse::<u32>().unwrap_or(0);
    let (year, month, day) = (part(0, 4), part(5, 7), part(8, 10));
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => 28 + u32::from(leap),
        _ => 0,
    };
    (1..=days).contains(&day)
}

#[cfg(test)]
mod tests {
    use std::{fs, process::Command};

    use super::{fits, load, save};
    use crate::{
        contract::{EngineError, NoteType, PropertyDef, PropertyKind},
        folder::Folder,
        test_dir::TestDir,
    };

    fn setup(name: &str) -> (TestDir, Folder) {
        let dir = TestDir::new(&format!("types-{name}"));
        let folder = Folder::open(&dir.0).unwrap();
        (dir, folder)
    }

    fn property(name: &str, kind: PropertyKind, options: &[&str]) -> PropertyDef {
        PropertyDef {
            name: name.to_owned(),
            kind,
            options: options.iter().map(|&option| option.to_owned()).collect(),
        }
    }

    fn kind(name: &str, properties: Vec<PropertyDef>) -> NoteType {
        NoteType {
            name: name.to_owned(),
            properties,
        }
    }

    #[test]
    fn a_folder_with_no_file_has_the_starters_and_is_not_written() {
        let (dir, folder) = setup("starters");
        let list = load(&folder).unwrap();
        let names: Vec<&str> = list.types.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "project", "meeting", "research", "idea", "person", "book", "task"
            ]
        );
        assert_eq!((list.version.as_str(), list.problem), ("", None));
        assert!(!dir.0.join(".rnotes").exists());
    }

    #[test]
    fn the_starters_can_be_saved_and_read_back() {
        let (_dir, folder) = setup("save");
        let mut types = load(&folder).unwrap().types;
        let first = save(&folder, &types, "").unwrap();
        assert_eq!(first.types, types);
        types.push(kind(
            "Film",
            vec![property("seen", PropertyKind::Checkbox, &[])],
        ));
        let second = save(&folder, &types, &first.version).unwrap();
        let read = load(&folder).unwrap();
        assert_eq!((read.types, read.version), (types, second.version));
    }

    #[test]
    fn a_save_over_a_file_that_changed_is_a_conflict() {
        let (dir, folder) = setup("stale");
        let first = save(&folder, &[kind("a", Vec::new())], "").unwrap();
        let other = r#"{"types":[{"name":"theirs","properties":[]}]}"#;
        dir.write(".rnotes/types.json", other);
        for base in ["", &first.version] {
            let refused = save(&folder, &[kind("b", Vec::new())], base);
            assert!(
                matches!(refused, Err(EngineError::Conflict { .. })),
                "{base}"
            );
        }
        assert_eq!(
            fs::read_to_string(dir.0.join(".rnotes/types.json")).unwrap(),
            other
        );
    }

    #[test]
    fn a_damaged_file_is_reported_and_kept() {
        let too_big = " ".repeat((1 << 20) + 1);
        for (name, text) in [
            ("not-json", "{"),
            ("bad-name", r#"{"types":[{"name":"a:b","properties":[]}]}"#),
            ("unknown", r#"{"types":[],"views":[]}"#),
            ("too-big", &too_big),
        ] {
            let (dir, folder) = setup(name);
            dir.write(".rnotes/types.json", text);
            let list = load(&folder).unwrap();
            assert!(list.types.is_empty() && list.problem.is_some(), "{name}");
            assert!(save(&folder, &[], "").is_err(), "{name}");
            assert_eq!(
                fs::read_to_string(dir.0.join(".rnotes/types.json")).unwrap(),
                text
            );
        }
        // Knowing what it holds is enough to write over it.
        let (dir, folder) = setup("replaced");
        dir.write(".rnotes/types.json", "{");
        let version = load(&folder).unwrap().version;
        save(&folder, &[kind("a", Vec::new())], &version).unwrap();
        assert_eq!(load(&folder).unwrap().types.len(), 1);
    }

    #[test]
    fn a_lost_folder_is_not_answered_for_or_made_again() {
        let (dir, folder) = setup("lost");
        fs::remove_dir_all(&dir.0).unwrap();
        let lost = |error| matches!(error, EngineError::FolderUnavailable { .. });
        assert!(lost(load(&folder).unwrap_err()));
        assert!(lost(save(&folder, &[], "").unwrap_err()));
        assert!(!dir.0.exists());
    }

    #[test]
    fn a_junction_is_refused() {
        let (dir, folder) = setup("junction");
        let (outside, _) = setup("junction-outside");
        let made = Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .args([dir.0.join(".rnotes"), outside.0.clone()])
            .output()
            .unwrap();
        assert!(made.status.success(), "{made:?}");
        assert_eq!(load(&folder).unwrap_err(), EngineError::OutsideFolder);
        assert_eq!(
            save(&folder, &[], "").unwrap_err(),
            EngineError::OutsideFolder
        );
        assert!(!outside.0.join("types.json").exists());
    }

    #[test]
    fn refuses_names_and_options_that_would_not_work() {
        let (dir, folder) = setup("names");
        let text = |name: &str| property(name, PropertyKind::Text, &[]);
        let status = |options: &[&str]| property("s", PropertyKind::Status, options);
        let one = |p: PropertyDef| vec![kind("a", vec![p])];
        for types in [
            vec![kind("", Vec::new())],
            vec![kind(" a", Vec::new())],
            vec![kind("-a", Vec::new())],
            vec![kind("a: b", Vec::new())],
            vec![kind("a", Vec::new()), kind("A", Vec::new())],
            one(text("Type")),
            one(text("tags")),
            vec![kind("a", vec![text("x"), text("X")])],
            one(status(&[])),
            one(status(&["a", "A"])),
            one(status(&[" a"])),
            one(property("t", PropertyKind::Text, &["a"])),
        ] {
            assert!(save(&folder, &types, "").is_err(), "{types:?}");
        }
        assert!(!dir.0.join(".rnotes").exists());
        save(&folder, &one(text("Été start_date-2")), "").unwrap();
    }

    #[test]
    fn a_value_fits_its_kind_or_not() {
        use PropertyKind::*;
        for (kind, good, bad) in [
            (Text, "anything", None),
            (Number, "-2.5", Some("two")),
            (Number, "1e3", Some("inf")),
            (Date, "2024-02-29", Some("2026-02-29")),
            (Date, "2026-12-31", Some("2026-13-01")),
            (Date, "2000-01-01", Some("2026-1-1")),
            (Url, "HTTPS://a.example", Some("file:///c:/x")),
            (Url, "mailto:a@b.example", Some("https://")),
            (Checkbox, "True", Some("yes")),
        ] {
            let property = property("p", kind, &[]);
            assert!(fits(&property, good), "{kind:?} {good}");
            if let Some(bad) = bad {
                assert!(!fits(&property, bad), "{kind:?} {bad}");
            }
        }
        for kind in [Status, Select] {
            let property = property("p", kind, &["To read"]);
            assert!(fits(&property, "to read") && !fits(&property, "read"));
        }
    }
}
