//! The note types of a folder, kept in `.rnotes/types.json` beside the notes,
//! and whether a property's value fits its kind.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::{
    contract::{
        Assignment, EngineError, NoteType, PropertyDef, PropertyKind, PropertyValue, Record,
        TypeList,
    },
    date,
    folder::Folder,
    index::Properties,
    properties, relate,
    store::{self, other},
};

const FILE: &str = "types.json";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stored {
    types: Vec<NoteType>,
}

pub(crate) fn load(folder: &Folder) -> Result<TypeList, EngineError> {
    let read = store::read::<Stored>(folder, FILE)?;
    let types = match read.value {
        None => Ok(starters()),
        Some(stored) => stored.and_then(|stored| check(&stored.types).map(|()| stored.types)),
    };
    let (types, problem) = match types {
        Ok(types) => (types, None),
        Err(problem) => (Vec::new(), Some(problem)),
    };
    Ok(TypeList {
        types,
        version: read.version,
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
    let stored = Stored {
        types: types.to_vec(),
    };
    let version = store::save(folder, FILE, &stored, base)?;
    Ok(TypeList {
        types: stored.types,
        version,
        problem: None,
    })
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
    relate::check(types)
}

/// Each a name a front matter line can hold, and once whatever its case.
pub(crate) fn names<'a>(all: impl Iterator<Item = &'a str>) -> Result<(), String> {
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
        template: String::new(),
        properties: (properties.iter())
            .map(|&(name, kind, options)| PropertyDef {
                name: name.to_owned(),
                kind,
                options: options.iter().map(|&option| option.to_owned()).collect(),
                ..PropertyDef::default()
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
        .filter(|property| !computed(property.kind))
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
        links: Vec::new(),
        blocked_by: Vec::new(),
        cycle: false,
    })
}

/// Whether the value is worked out and never written.
pub(crate) fn computed(kind: PropertyKind) -> bool {
    matches!(kind, PropertyKind::Rollup | PropertyKind::Formula)
}

fn written_by_hand(property: &PropertyDef) -> Result<(), String> {
    if computed(property.kind) {
        return Err(format!("{} is worked out, not written", property.name));
    }
    Ok(())
}

/// The type called `name`.
pub(crate) fn named<'a>(types: &'a [NoteType], name: &str) -> Result<&'a NoteType, String> {
    let wanted = name.to_lowercase();
    (types.iter())
        .find(|kind| kind.name.to_lowercase() == wanted)
        .ok_or_else(|| format!("there is no type {name:?}"))
}

/// The property of `kind` called `name`, and `value` as it is to be written.
pub(crate) fn checked<'a>(
    kind: &'a NoteType,
    name: &str,
    value: &str,
    today: &str,
) -> Result<(&'a PropertyDef, String), String> {
    let wanted = name.to_lowercase();
    let property = (kind.properties.iter())
        .find(|property| property.name.to_lowercase() == wanted)
        .ok_or_else(|| format!("{} has no property {name:?}", kind.name))?;
    written_by_hand(property)?;
    let value = match property.kind {
        PropertyKind::Date => date::resolve(value, today),
        _ => fits(property, value).then(|| value.to_owned()),
    };
    let value = value.ok_or_else(|| format!("the value does not fit {}", property.name))?;
    Ok((property, value))
}

/// The text of a new note of that type.
pub(crate) fn new_record(
    types: &[NoteType],
    note_type: &str,
    values: &[Assignment],
    today: &str,
) -> Result<String, String> {
    let kind = named(types, note_type)?;
    let mut front = properties::set("", "type", Some(&kind.name))?;
    let mut given = HashSet::new();
    for Assignment { name, value } in values {
        if value.is_empty() {
            continue;
        }
        let (property, value) = checked(kind, name, value, today)?;
        if !given.insert(&property.name) {
            return Err(format!("{} is given twice", property.name));
        }
        front = properties::set(&front, &property.name, Some(&value))?;
    }
    Ok(front + &kind.template)
}

/// The text of a record with one of its properties set or removed.
pub(crate) fn assigned(
    types: &[NoteType],
    text: &str,
    name: &str,
    value: Option<&str>,
    today: &str,
) -> Result<String, String> {
    let written = (properties::read(text).into_iter())
        .find(|(key, _)| key.to_lowercase() == "type")
        .and_then(|(_, value)| value)
        .ok_or("the note has no type")?;
    let kind = named(types, &written)?;
    let given = value.filter(|value| !value.is_empty());
    let (property, value) = match given {
        Some(value) => {
            let (property, value) = checked(kind, name, value, today)?;
            (property, Some(value))
        }
        None => {
            let wanted = name.to_lowercase();
            let property = (kind.properties.iter())
                .find(|property| property.name.to_lowercase() == wanted)
                .ok_or_else(|| format!("{} has no property {name:?}", kind.name))?;
            written_by_hand(property)?;
            (property, None)
        }
    };
    properties::set(text, &property.name, value.as_deref())
}

/// Whether a written value is one the property's kind takes.
pub(crate) fn fits(property: &PropertyDef, value: &str) -> bool {
    match property.kind {
        PropertyKind::Text => true,
        PropertyKind::Number => value.parse().is_ok_and(f64::is_finite),
        PropertyKind::Date => date::days(value).is_some(),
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
        PropertyKind::Relation => relate::link_names(value).is_some(),
        PropertyKind::Rollup | PropertyKind::Formula => true,
    }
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
            ..PropertyDef::default()
        }
    }

    fn kind(name: &str, properties: Vec<PropertyDef>) -> NoteType {
        NoteType {
            name: name.to_owned(),
            properties,
            template: String::new(),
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
