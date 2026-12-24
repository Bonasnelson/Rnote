//! Rules that set properties when a record is written through the app, kept
//! in `.rnotes/automations.json`. Rules do not set each other off.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::{
    contract::{Assignment, Automation, AutomationList, EngineError, NoteType, Trigger},
    folder::Folder,
    properties,
    store::{self, other},
    types,
};

const FILE: &str = "automations.json";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stored {
    rules: Vec<Automation>,
}

/// The rules as saved, with what is wrong with the file or the first bad rule.
pub(crate) fn load(folder: &Folder, types: &[NoteType]) -> Result<AutomationList, EngineError> {
    let read = store::read::<Stored>(folder, FILE)?;
    let (rules, problem) = match read.value {
        None => (Vec::new(), None),
        Some(Err(problem)) => (Vec::new(), Some(problem)),
        Some(Ok(stored)) => {
            let problem = check(types, &stored.rules).err();
            (stored.rules, problem)
        }
    };
    Ok(AutomationList {
        rules,
        version: read.version,
        problem,
    })
}

/// Writes over the file only if it still is version `base`.
pub(crate) fn save(
    folder: &Folder,
    types: &[NoteType],
    rules: &[Automation],
    base: &str,
) -> Result<AutomationList, EngineError> {
    check(types, rules).map_err(other)?;
    let stored = Stored {
        rules: rules.to_vec(),
    };
    let version = store::save(folder, FILE, &stored, base)?;
    Ok(AutomationList {
        rules: stored.rules,
        version,
        problem: None,
    })
}

/// The text of a record after the rules its writing sets off. `before` is
/// `None` for a record being created. A rule that does not fit its type any
/// more is left out: it must not stop the writing.
pub(crate) fn run(
    types: &[NoteType],
    rules: &[Automation],
    before: Option<&str>,
    after: String,
    today: &str,
) -> String {
    let written = values(&after);
    let Some(kind) = (written.get("type")).and_then(|name| types::named(types, name).ok()) else {
        return after;
    };
    let old = before.map(values).unwrap_or_default();
    let mut text = after;
    'rules: for rule in rules {
        if rule.note_type.to_lowercase() != kind.name.to_lowercase() || usable(kind, rule).is_err()
        {
            continue;
        }
        let fires = match &rule.trigger {
            Trigger::Created => before.is_none(),
            Trigger::Set { property, value } => types::checked(kind, property, value, today)
                .is_ok_and(|(found, wanted)| {
                    let (name, wanted) = (found.name.to_lowercase(), wanted.to_lowercase());
                    let is = |values: &HashMap<String, String>| {
                        (values.get(&name)).is_some_and(|value| value.to_lowercase() == wanted)
                    };
                    is(&written) && !is(&old)
                }),
        };
        if !fires {
            continue;
        }
        let mut next = text.clone();
        for Assignment { name, value } in &rule.set {
            // What the caller of a new record gave stays.
            if before.is_none() && written.contains_key(&name.to_lowercase()) {
                continue;
            }
            match types::assigned(types, &next, name, Some(value.as_str()), today) {
                Ok(changed) => next = changed,
                Err(_) => continue 'rules,
            }
        }
        text = next;
    }
    text
}

/// The understood front matter values, by name without case.
fn values(text: &str) -> HashMap<String, String> {
    (properties::read(text).into_iter())
        .filter_map(|(name, value)| Some((name.to_lowercase(), value?)))
        .collect()
}

fn usable(kind: &NoteType, rule: &Automation) -> Result<(), String> {
    // Any day: it only shows that `today+N` is one.
    const DAY: &str = "2000-01-01";
    if let Trigger::Set { property, value } = &rule.trigger {
        types::checked(kind, property, value, DAY)?;
    }
    if rule.set.is_empty() {
        return Err("it sets nothing".to_owned());
    }
    let mut seen = HashSet::new();
    for Assignment { name, value } in &rule.set {
        let wanted = name.to_lowercase();
        let property = (kind.properties.iter())
            .find(|property| property.name.to_lowercase() == wanted)
            .ok_or_else(|| format!("{} has no property {name:?}", kind.name))?;
        if types::computed(property.kind) {
            return Err(format!("{} is worked out, not written", property.name));
        }
        if !value.is_empty() {
            types::checked(kind, name, value, DAY)?;
        }
        if !seen.insert(wanted) {
            return Err(format!("{name} is set twice"));
        }
    }
    Ok(())
}

fn check(types: &[NoteType], rules: &[Automation]) -> Result<(), String> {
    types::names(rules.iter().map(|rule| rule.name.as_str()))?;
    for rule in rules {
        (types::named(types, &rule.note_type).and_then(|kind| usable(kind, rule)))
            .map_err(|problem| format!("{}: {problem}", rule.name))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::{PropertyDef, PropertyKind};

    fn types() -> Vec<NoteType> {
        let property = |name: &str, kind| PropertyDef {
            name: name.into(),
            kind,
            options: match kind {
                PropertyKind::Status => vec!["to do".into(), "done".into()],
                _ => Vec::new(),
            },
            ..PropertyDef::default()
        };
        vec![NoteType {
            name: "task".into(),
            template: String::new(),
            properties: vec![
                property("status", PropertyKind::Status),
                property("due", PropertyKind::Date),
                property("closed", PropertyKind::Date),
                property("score", PropertyKind::Formula),
            ],
        }]
    }

    fn rule(name: &str, trigger: Trigger, set: &[(&str, &str)]) -> Automation {
        Automation {
            name: name.into(),
            note_type: "task".into(),
            trigger,
            set: (set.iter())
                .map(|&(name, value)| Assignment {
                    name: name.into(),
                    value: value.into(),
                })
                .collect(),
        }
    }

    fn becomes(value: &str) -> Trigger {
        Trigger::Set {
            property: "Status".into(),
            value: value.into(),
        }
    }

    fn rules() -> Vec<Automation> {
        vec![
            rule(
                "New",
                Trigger::Created,
                &[("status", "to do"), ("due", "today+7")],
            ),
            rule(
                "Close",
                becomes("done"),
                &[("closed", "today"), ("due", "")],
            ),
        ]
    }

    const TODAY: &str = "2026-12-24";

    fn after(before: Option<&str>, text: &str) -> String {
        run(&types(), &rules(), before, text.into(), TODAY)
    }

    #[test]
    fn a_new_record_keeps_what_was_given() {
        assert_eq!(
            after(None, "---\ntype: task\ndue: 2027-01-01\n---\n"),
            "---\ntype: task\ndue: 2027-01-01\nstatus: to do\n---\n"
        );
        // Created done: both rules, and no rule over a given value.
        assert_eq!(
            after(None, "---\ntype: task\nstatus: done\n---\n"),
            "---\ntype: task\nstatus: done\nclosed: 2026-12-24\n---\n"
        );
    }

    #[test]
    fn a_value_sets_a_rule_off_only_when_it_is_new() {
        let open = "---\ntype: task\nstatus: to do\ndue: 2026-12-30\n---\nText.\n";
        let done = "---\ntype: task\nstatus: Done\ndue: 2026-12-30\n---\nText.\n";
        assert_eq!(
            after(Some(open), done),
            "---\ntype: task\nstatus: Done\nclosed: 2026-12-24\n---\nText.\n"
        );
        assert_eq!(after(Some(done), done), done);
        assert_eq!(after(Some(done), open), open);
    }

    #[test]
    fn a_rule_that_no_longer_fits_is_refused_on_save_and_skipped_when_run() {
        for (bad, problem) in [
            (rule("a", becomes("later"), &[("closed", "today")]), "value"),
            (rule("a", Trigger::Created, &[("gone", "x")]), "gone"),
            (rule("a", Trigger::Created, &[("score", "1")]), "worked out"),
            (rule("a", Trigger::Created, &[("due", "soon")]), "value"),
            (rule("a", Trigger::Created, &[]), "nothing"),
        ] {
            let found = check(&types(), std::slice::from_ref(&bad)).unwrap_err();
            assert!(found.contains(problem), "{found}");
            let text = "---\ntype: task\n---\n";
            let out = run(&types(), &[bad], None, text.into(), TODAY);
            assert_eq!(out, text);
        }
        check(&types(), &rules()).unwrap();
        assert!(check(&types(), &[rules().remove(0), rules().remove(0)]).is_err());
    }
}
