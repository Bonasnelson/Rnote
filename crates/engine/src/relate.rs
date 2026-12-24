//! What the records of a folder are to each other: the links of their
//! relations, both ways, and what is worked out from them.

use std::{
    collections::{BTreeMap, HashMap},
    ops::Range,
};

use crate::{
    contract::{
        Aggregate, LinkStatus, NoteType, PropertyDef, PropertyKind, PropertyValue, Record,
        RecordLinks,
    },
    formula::{self, Formula, Value},
    index::Properties,
    links::{self, Names},
    properties,
    query::value_of,
    types,
};

/// Where the names are in a value that is only wiki links: `[[A]], [[B|b]]`.
pub(crate) fn link_names(value: &str) -> Option<Vec<Range<usize>>> {
    let mut found = Vec::new();
    let mut rest = value.trim();
    loop {
        let inner = rest.strip_prefix("[[")?;
        let length = inner.find(['[', ']'])?;
        let after = inner[length..].strip_prefix("]]")?;
        let written = &inner[..length];
        let target = written
            .split_once('|')
            .map_or(written, |(target, _)| target);
        let name = links::split(target).0.trim();
        if name.is_empty() {
            return None;
        }
        // `name` is a part of `value`.
        let at = name.as_ptr() as usize - value.as_ptr() as usize;
        found.push(at..at + name.len());
        rest = after.trim_start();
        if rest.is_empty() {
            return Some(found);
        }
        rest = rest.strip_prefix(',')?.trim_start();
    }
}

/// Where the names of the links are in the quoted front matter values that
/// are only links, so that a rename can change them.
pub(crate) fn front_names(text: &str) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    for line in text[..links::body_start(text)].lines() {
        let Some((_, written)) = properties::entry(line) else {
            continue;
        };
        let quote = |mark| written.strip_prefix(mark)?.strip_suffix(mark);
        let inner = quote('"')
            .filter(|inner| !inner.contains(['"', '\\']))
            .or_else(|| quote('\'').filter(|inner| !inner.contains('\'')));
        let Some(inner) = inner else {
            continue;
        };
        let start = inner.as_ptr() as usize - text.as_ptr() as usize;
        let names = link_names(inner).unwrap_or_default();
        found.extend(names.into_iter().map(|at| start + at.start..start + at.end));
    }
    found
}

fn kind_at(types: &[NoteType], name: &str) -> Option<usize> {
    let name = name.to_lowercase();
    (types.iter()).position(|kind| kind.name.to_lowercase() == name)
}

fn find<'a>(kind: &'a NoteType, name: &str) -> Option<(usize, &'a PropertyDef)> {
    let name = name.to_lowercase();
    (kind.properties.iter().enumerate()).find(|(_, property)| property.name.to_lowercase() == name)
}

/// What a rollup's `via` follows from the type at `kind`: the type it reads,
/// the relation, and whether that relation is the other type's, leading here.
fn followed(types: &[NoteType], kind: usize, via: &str) -> Option<(usize, usize, bool)> {
    match via.split_once('.') {
        Some((other, name)) => {
            let other = kind_at(types, other)?;
            let (which, relation) = find(&types[other], name)?;
            let here = kind_at(types, relation.target.as_deref()?)?;
            (here == kind).then_some((other, which, true))
        }
        None => {
            let (which, relation) = find(&types[kind], via)?;
            let other = kind_at(types, relation.target.as_deref()?)?;
            Some((other, which, false))
        }
    }
}

/// Whether the settings of relations, rollups and formulas lead somewhere.
/// The names of the types and properties are checked already.
pub(crate) fn check(types: &[NoteType]) -> Result<(), String> {
    for (at_kind, kind) in types.iter().enumerate() {
        for (at, property) in kind.properties.iter().enumerate() {
            let wrong = |what: &str| format!("\"{}\": {what}", property.name);
            let stray = (property.kind != PropertyKind::Relation
                && (property.target.is_some() || property.depends.is_some()))
                || (property.kind != PropertyKind::Rollup
                    && (property.via.is_some()
                        || property.of.is_some()
                        || property.aggregate.is_some()))
                || (property.kind != PropertyKind::Formula && property.formula.is_some());
            if stray {
                return Err(wrong("has a setting its kind does not take"));
            }
            match property.kind {
                PropertyKind::Relation => {
                    check_relation(types, property).map_err(wrong_of(property))?
                }
                PropertyKind::Rollup => {
                    check_rollup(types, at_kind, property).map_err(wrong_of(property))?
                }
                PropertyKind::Formula => {
                    let source = property
                        .formula
                        .as_deref()
                        .ok_or_else(|| wrong("has no formula"))?;
                    let parsed = formula::parse(source).map_err(|error| wrong(&error))?;
                    for used in parsed.names() {
                        match find(kind, used) {
                            Some((other, found))
                                if found.kind != PropertyKind::Formula || other < at => {}
                            _ => return Err(wrong(&format!("{used:?} cannot be used"))),
                        }
                    }
                }
                _ => {}
            }
        }
    }
    Ok(())
}

fn wrong_of(property: &PropertyDef) -> impl Fn(&str) -> String + '_ {
    move |what| format!("\"{}\": {what}", property.name)
}

fn check_relation(types: &[NoteType], property: &PropertyDef) -> Result<(), &'static str> {
    let target = property
        .target
        .as_deref()
        .and_then(|name| kind_at(types, name))
        .ok_or("a relation names a type to link to")?;
    let Some(depends) = &property.depends else {
        return Ok(());
    };
    let (_, other) = find(&types[target], &depends.property)
        .filter(|(_, other)| !types::computed(other.kind))
        .ok_or("what it depends on is not a property of that type")?;
    if depends.done.is_empty() || !types::fits(other, &depends.done) {
        return Err("the value that means done does not fit");
    }
    Ok(())
}

fn check_rollup(
    types: &[NoteType],
    kind: usize,
    property: &PropertyDef,
) -> Result<(), &'static str> {
    let (other, ..) = property
        .via
        .as_deref()
        .and_then(|via| followed(types, kind, via))
        .ok_or("a rollup names a relation to follow")?;
    let aggregate = property
        .aggregate
        .ok_or("a rollup names what to work out")?;
    if aggregate == Aggregate::Count {
        return (property.of.is_none())
            .then_some(())
            .ok_or("a count takes no property");
    }
    let (_, of) = property
        .of
        .as_deref()
        .and_then(|name| find(&types[other], name))
        .ok_or("a rollup names a property of the linked records")?;
    let fitting = match aggregate {
        Aggregate::Sum | Aggregate::Average => of.kind == PropertyKind::Number,
        Aggregate::Min | Aggregate::Max => {
            matches!(of.kind, PropertyKind::Number | PropertyKind::Date)
        }
        Aggregate::Checked | Aggregate::PercentChecked => of.kind == PropertyKind::Checkbox,
        Aggregate::Count => true,
    };
    fitting
        .then_some(())
        .ok_or("that property cannot be worked out this way")
}

/// Which nodes are on a cycle: Tarjan's components, without recursion.
fn on_cycle(edges: &[Vec<usize>]) -> Vec<bool> {
    let count = edges.len();
    let (mut order, mut low) = (vec![usize::MAX; count], vec![0; count]);
    let (mut stack, mut stacked) = (Vec::new(), vec![false; count]);
    let mut found = vec![false; count];
    let mut next = 0;
    for start in 0..count {
        if order[start] != usize::MAX {
            continue;
        }
        let mut walk = vec![(start, 0)];
        while let Some((node, edge)) = walk.pop() {
            if edge == 0 {
                (order[node], low[node], stacked[node]) = (next, next, true);
                next += 1;
                stack.push(node);
            }
            if let Some(&to) = edges[node].get(edge) {
                walk.push((node, edge + 1));
                if order[to] == usize::MAX {
                    walk.push((to, 0));
                } else if stacked[to] {
                    low[node] = low[node].min(order[to]);
                }
                continue;
            }
            if let Some(&(parent, _)) = walk.last() {
                low[parent] = low[parent].min(low[node]);
            }
            if low[node] == order[node] {
                let from = stack.iter().rposition(|&one| one == node).unwrap_or(0);
                let alone = from + 1 == stack.len();
                for member in stack.split_off(from) {
                    stacked[member] = false;
                    found[member] = !alone || edges[member].contains(&member);
                }
            }
        }
    }
    found
}

/// A stored value as a formula sees it.
fn typed_value(property: &PropertyDef, value: &str) -> Value {
    match property.kind {
        PropertyKind::Number => value.parse().map_or(Value::Empty, Value::Number),
        PropertyKind::Checkbox => Value::Bool(value.eq_ignore_ascii_case("true")),
        _ => Value::Text(value.to_owned()),
    }
}

fn rolled(aggregate: Aggregate, of: Option<&PropertyDef>, linked: &[&Record]) -> Value {
    if aggregate == Aggregate::Count {
        return Value::Number(linked.len() as f64);
    }
    let Some(of) = of else {
        return Value::Empty;
    };
    let values: Vec<&str> = (linked.iter())
        .filter_map(|record| value_of(record, &of.name))
        .collect();
    let numbers = || values.iter().filter_map(|value| value.parse::<f64>().ok());
    let checked = (values.iter())
        .filter(|value| value.eq_ignore_ascii_case("true"))
        .count() as f64;
    let found = match aggregate {
        Aggregate::Sum => Some(numbers().sum()),
        Aggregate::Average => {
            (!values.is_empty()).then(|| numbers().sum::<f64>() / values.len() as f64)
        }
        // Dates are written so that their text order is their order.
        Aggregate::Min | Aggregate::Max if of.kind == PropertyKind::Date => {
            let found = if aggregate == Aggregate::Min {
                values.iter().min()
            } else {
                values.iter().max()
            };
            return found.map_or(Value::Empty, |day| Value::Text((*day).to_owned()));
        }
        Aggregate::Min => numbers().reduce(f64::min),
        Aggregate::Max => numbers().reduce(f64::max),
        Aggregate::Checked => Some(checked),
        Aggregate::PercentChecked => {
            (!linked.is_empty()).then(|| (checked * 10_000.0 / linked.len() as f64).round() / 100.0)
        }
        Aggregate::Count => None,
    };
    found.map_or(Value::Empty, Value::Number)
}

/// The notes of a defined type, with their links, what blocks them and what
/// is worked out from them. `today` may be empty when the call has none.
pub(crate) fn records(
    types: &[NoteType],
    typed: Vec<(String, Properties)>,
    notes: &Names,
    today: &str,
) -> Vec<Record> {
    let (kinds, mut records): (Vec<usize>, Vec<Record>) = (typed.into_iter())
        .filter_map(|(path, properties)| {
            let record = types::record(types, path, properties)?;
            Some((kind_at(types, &record.note_type)?, record))
        })
        .unzip();
    let at: HashMap<&str, usize> = (records.iter().enumerate())
        .map(|(number, record)| (record.path.as_str(), number))
        .collect();

    // By record: each relation it has written, and the records that leads to.
    let forward: Vec<Vec<(usize, Vec<usize>)>> = (records.iter().zip(&kinds))
        .map(|(record, &kind)| {
            (types[kind].properties.iter().enumerate())
                .filter_map(|(which, property)| {
                    let target = kind_at(types, property.target.as_deref()?)?;
                    let value = value_of(record, &property.name)?;
                    let mut to = Vec::new();
                    for name in link_names(value)? {
                        let led = notes.resolve(&record.path, &value[name]);
                        if led.status == LinkStatus::Found
                            && let Some(&other) = at.get(led.path.as_str())
                            && kinds[other] == target
                            && !to.contains(&other)
                        {
                            to.push(other);
                        }
                    }
                    Some((which, to))
                })
                .collect()
        })
        .collect();
    // By record: the records that lead to it, by their type and relation.
    let mut back: Vec<BTreeMap<(usize, usize), Vec<usize>>> = vec![BTreeMap::new(); records.len()];
    for (from, relations) in forward.iter().enumerate() {
        for (which, to) in relations {
            for &other in to {
                back[other]
                    .entry((kinds[from], *which))
                    .or_default()
                    .push(from);
            }
        }
    }

    let paths = |numbers: &[usize]| -> Vec<String> {
        (numbers.iter())
            .map(|&number| records[number].path.clone())
            .collect()
    };
    let mut needs = vec![Vec::new(); records.len()];
    let mut blocked: Vec<Vec<String>> = vec![Vec::new(); records.len()];
    let mut links: Vec<Vec<RecordLinks>> = Vec::with_capacity(records.len());
    for (number, &kind) in kinds.iter().enumerate() {
        let mut found = Vec::new();
        for (which, to) in &forward[number] {
            let property = &types[kind].properties[*which];
            found.push(RecordLinks {
                name: property.name.clone(),
                paths: paths(to),
            });
            let Some(depends) = &property.depends else {
                continue;
            };
            needs[number].extend_from_slice(to);
            let done = depends.done.to_lowercase();
            for &other in to {
                let finished = value_of(&records[other], &depends.property)
                    .is_some_and(|value| value.to_lowercase() == done);
                let path = &records[other].path;
                if !finished && !blocked[number].contains(path) {
                    blocked[number].push(path.clone());
                }
            }
        }
        found.extend(back[number].iter().map(|(&(other, which), from)| {
            let other = &types[other];
            RecordLinks {
                name: format!("{}.{}", other.name, other.properties[which].name),
                paths: paths(from),
            }
        }));
        links.push(found);
    }
    let cycles = on_cycle(&needs);

    let formulas: Vec<Vec<Option<Formula>>> = (types.iter())
        .map(|kind| {
            (kind.properties.iter())
                .map(|property| formula::parse(property.formula.as_deref()?).ok())
                .collect()
        })
        .collect();
    let values: Vec<Vec<PropertyValue>> = (records.iter().zip(&kinds).enumerate())
        .map(|(number, (record, &kind))| {
            let properties = &types[kind].properties;
            // What formulas may read, by lowercased name.
            let mut known: HashMap<String, Value> = (properties.iter())
                .filter_map(|property| {
                    let value = value_of(record, &property.name)?;
                    Some((property.name.to_lowercase(), typed_value(property, value)))
                })
                .collect();
            for property in properties {
                let (Some(via), Some(aggregate)) = (&property.via, property.aggregate) else {
                    continue;
                };
                let Some((other, which, backwards)) = followed(types, kind, via) else {
                    continue;
                };
                let to: &[usize] = if backwards {
                    back[number].get(&(other, which)).map_or(&[], Vec::as_slice)
                } else {
                    (forward[number].iter())
                        .find(|(found, _)| *found == which)
                        .map_or(&[], |(_, to)| to.as_slice())
                };
                let linked: Vec<&Record> = to.iter().map(|&other| &records[other]).collect();
                let of = property
                    .of
                    .as_deref()
                    .and_then(|name| Some(find(&types[other], name)?.1));
                let value = rolled(aggregate, of, &linked);
                known.insert(property.name.to_lowercase(), value);
            }
            for (property, formula) in properties.iter().zip(&formulas[kind]) {
                let Some(formula) = formula else {
                    continue;
                };
                let get = |name: &str| {
                    let found = known.get(&name.to_lowercase());
                    found.cloned().unwrap_or(Value::Empty)
                };
                let value = formula.value(&get, today).unwrap_or(Value::Empty);
                known.insert(property.name.to_lowercase(), value);
            }
            (properties.iter())
                .filter_map(|property| {
                    if !types::computed(property.kind) {
                        return (record.values.iter())
                            .find(|value| value.name == property.name)
                            .cloned();
                    }
                    let value = known
                        .get(&property.name.to_lowercase())
                        .and_then(|value| formula::shown(value.clone()));
                    // A rollup of nothing has no value; a formula that gives
                    // none could not be worked out.
                    if value.is_none() && property.kind == PropertyKind::Rollup {
                        return None;
                    }
                    Some(PropertyValue {
                        name: property.name.clone(),
                        valid: value.is_some(),
                        value,
                    })
                })
                .collect()
        })
        .collect();

    let worked_out = values.into_iter().zip(links).zip(blocked).zip(cycles);
    for (record, (((values, links), blocked_by), cycle)) in records.iter_mut().zip(worked_out) {
        record.values = values;
        record.links = links;
        record.blocked_by = blocked_by;
        record.cycle = cycle;
    }
    records
}

#[cfg(test)]
mod tests {
    use super::{check, front_names, link_names, records};
    use crate::{
        contract::{Aggregate, Depends, NoteType, PropertyDef, PropertyKind, Record, RecordLinks},
        links::Names,
        properties,
    };

    fn named(value: &str) -> Option<Vec<&str>> {
        Some(
            link_names(value)?
                .into_iter()
                .map(|at| &value[at])
                .collect(),
        )
    }

    #[test]
    fn a_relation_value_is_links_and_nothing_else() {
        assert_eq!(named("[[A]]"), Some(vec!["A"]));
        assert_eq!(
            named("[[ work/Plan ]], [[B#part|bee]],[[C]]"),
            Some(vec!["work/Plan", "B", "C"])
        );
        for value in [
            "",
            "A",
            "[[A]] and [[B]]",
            "[[A]],",
            "[[]]",
            "[[A",
            "[[A]]]",
            "[[a[b]]",
            "[[#part]]",
        ] {
            assert_eq!(named(value), None, "{value:?}");
        }
    }

    #[test]
    fn finds_the_links_of_quoted_front_matter_values() {
        let text = "---\ntype: task\nparent: \"[[A]]\"\nother: '[[B|b]], [[C]]'\n\
                    said: \"see [[D]]\"\nbare: [[E]]\n---\n[[F]]\n";
        let found: Vec<&str> = front_names(text).into_iter().map(|at| &text[at]).collect();
        assert_eq!(found, ["A", "B", "C"]);
    }

    fn property(name: &str, kind: PropertyKind) -> PropertyDef {
        PropertyDef {
            name: name.to_owned(),
            kind,
            ..PropertyDef::default()
        }
    }

    fn relation(name: &str, target: &str) -> PropertyDef {
        PropertyDef {
            target: Some(target.to_owned()),
            ..property(name, PropertyKind::Relation)
        }
    }

    fn rollup(name: &str, via: &str, of: &str, aggregate: Aggregate) -> PropertyDef {
        PropertyDef {
            via: Some(via.to_owned()),
            of: (!of.is_empty()).then(|| of.to_owned()),
            aggregate: Some(aggregate),
            ..property(name, PropertyKind::Rollup)
        }
    }

    fn formula(name: &str, source: &str) -> PropertyDef {
        PropertyDef {
            formula: Some(source.to_owned()),
            ..property(name, PropertyKind::Formula)
        }
    }

    fn kind(name: &str, properties: Vec<PropertyDef>) -> NoteType {
        NoteType {
            name: name.to_owned(),
            properties,
            template: String::new(),
        }
    }

    fn types() -> Vec<NoteType> {
        use Aggregate::*;
        let needs = PropertyDef {
            depends: Some(Depends {
                property: "done".to_owned(),
                done: "true".to_owned(),
            }),
            ..relation("needs", "task")
        };
        vec![
            kind(
                "project",
                vec![
                    rollup("tasks", "task.project", "", Count),
                    rollup("points", "Task.Project", "points", Sum),
                    rollup("mean", "task.project", "points", Average),
                    rollup("first", "task.project", "due", Min),
                    rollup("finished", "task.project", "done", PercentChecked),
                    formula("late", "{first} < today and {finished} < 100"),
                    formula("label", "concat({points}, ' points')"),
                ],
            ),
            kind(
                "task",
                vec![
                    relation("project", "project"),
                    needs,
                    property("done", PropertyKind::Checkbox),
                    property("points", PropertyKind::Number),
                    property("due", PropertyKind::Date),
                    relation("parent", "task"),
                    rollup("subtasks", "task.parent", "", Count),
                    rollup("after", "needs", "points", Max),
                    formula("double", "{points} * 2"),
                    formula("more", "{double} + {after}"),
                ],
            ),
        ]
    }

    fn all(notes: &[(&str, &str)]) -> Vec<Record> {
        let typed = (notes.iter())
            .map(|&(path, front)| {
                let text = format!("---\n{front}\n---\n");
                (path.to_owned(), properties::read(&text))
            })
            .collect();
        let names = Names::new(notes.iter().map(|note| note.0));
        records(&types(), typed, &names, "2026-12-24")
    }

    fn value<'a>(records: &'a [Record], path: &str, name: &str) -> Option<(&'a str, bool)> {
        let record = records.iter().find(|record| record.path == path)?;
        let found = record.values.iter().find(|value| value.name == name)?;
        Some((found.value.as_deref().unwrap_or("-"), found.valid))
    }

    fn links<'a>(records: &'a [Record], path: &str) -> Vec<(&'a str, Vec<&'a str>)> {
        let record = records.iter().find(|record| record.path == path).unwrap();
        (record.links.iter())
            .map(|RecordLinks { name, paths }| {
                (name.as_str(), paths.iter().map(String::as_str).collect())
            })
            .collect()
    }

    fn workspace() -> Vec<Record> {
        all(&[
            ("P.md", "type: project"),
            (
                "A.md",
                "type: task\nproject: \"[[P]]\"\ndone: true\npoints: 3\ndue: 2026-12-01",
            ),
            (
                "B.md",
                "type: task\nproject: \"[[P|the project]]\"\nneeds: \"[[A]], [[C]], [[Gone]], [[P]]\"\n\
                 points: 5\nparent: \"[[A]]\"",
            ),
            ("C.md", "type: task\nneeds: \"[[D]]\"\npoints: 8"),
            ("D.md", "type: task\nneeds: \"[[C]]\"\nparent: \"[[D]]\""),
        ])
    }

    #[test]
    fn links_go_both_ways_to_records_of_the_target_type() {
        let records = workspace();
        assert_eq!(
            links(&records, "B.md"),
            [
                ("project", vec!["P.md"]),
                ("needs", vec!["A.md", "C.md"]),
                ("parent", vec!["A.md"]),
            ]
        );
        assert_eq!(
            links(&records, "P.md"),
            [("task.project", vec!["A.md", "B.md"])]
        );
        assert_eq!(
            links(&records, "A.md"),
            [
                ("project", vec!["P.md"]),
                ("task.needs", vec!["B.md"]),
                ("task.parent", vec!["B.md"]),
            ]
        );
    }

    #[test]
    fn rollups_count_the_linked_records() {
        let records = workspace();
        let at = |path, name| value(&records, path, name);
        assert_eq!(at("P.md", "tasks"), Some(("2", true)));
        assert_eq!(at("P.md", "points"), Some(("8", true)));
        assert_eq!(at("P.md", "mean"), Some(("4", true)));
        assert_eq!(at("P.md", "first"), Some(("2026-12-01", true)));
        assert_eq!(at("P.md", "finished"), Some(("50", true)));
        assert_eq!(at("A.md", "subtasks"), Some(("1", true)));
        assert_eq!(at("B.md", "after"), Some(("8", true)));
        // Nothing to take the largest of.
        assert_eq!(at("A.md", "after"), None);
    }

    #[test]
    fn formulas_use_values_rollups_and_earlier_formulas() {
        let records = workspace();
        let at = |path, name| value(&records, path, name);
        assert_eq!(at("P.md", "late"), Some(("true", true)));
        assert_eq!(at("P.md", "label"), Some(("8 points", true)));
        assert_eq!(at("B.md", "more"), Some(("18", true)));
        assert_eq!(at("A.md", "more"), Some(("-", false)));
        assert_eq!(at("D.md", "double"), Some(("-", false)));
    }

    #[test]
    fn a_record_is_blocked_until_what_it_needs_is_done() {
        let records = workspace();
        let state = |path: &str| {
            let record = records.iter().find(|record| record.path == path).unwrap();
            (record.blocked_by.join(" "), record.cycle)
        };
        assert_eq!(state("B.md"), ("C.md".to_owned(), false));
        assert_eq!(state("C.md"), ("D.md".to_owned(), true));
        assert_eq!(state("D.md"), ("C.md".to_owned(), true));
        assert_eq!(state("A.md"), (String::new(), false));
    }

    #[test]
    fn refuses_definitions_that_lead_nowhere() {
        assert_eq!(check(&types()), Ok(()));
        let number = property("n", PropertyKind::Number);
        let text = property("t", PropertyKind::Text);
        let to_self = relation("r", "a");
        let count = rollup("c", "r", "", Aggregate::Count);
        let depends = |property: &str, done: &str| PropertyDef {
            depends: Some(Depends {
                property: property.to_owned(),
                done: done.to_owned(),
            }),
            ..relation("d", "a")
        };
        for properties in [
            vec![property("r", PropertyKind::Relation)],
            vec![relation("r", "nothing")],
            vec![PropertyDef {
                target: Some("a".to_owned()),
                ..text.clone()
            }],
            vec![PropertyDef {
                formula: Some("1".to_owned()),
                ..number.clone()
            }],
            vec![depends("nothing", "x")],
            vec![depends("n", "x"), number.clone()],
            vec![depends("t", ""), text.clone()],
            vec![property("x", PropertyKind::Rollup)],
            vec![rollup("x", "nothing", "", Aggregate::Count)],
            vec![rollup("x", "a.nothing", "", Aggregate::Count)],
            vec![rollup("x", "nothing.r", "", Aggregate::Count)],
            vec![
                to_self.clone(),
                rollup("x", "r", "n", Aggregate::Count),
                number.clone(),
            ],
            vec![to_self.clone(), rollup("x", "r", "", Aggregate::Sum)],
            vec![
                to_self.clone(),
                rollup("x", "r", "t", Aggregate::Sum),
                text.clone(),
            ],
            vec![
                to_self.clone(),
                rollup("x", "r", "n", Aggregate::Checked),
                number.clone(),
            ],
            vec![
                to_self.clone(),
                count.clone(),
                rollup("x", "r", "c", Aggregate::Sum),
            ],
            vec![property("x", PropertyKind::Formula)],
            vec![formula("x", "1 +")],
            vec![formula("x", "{nothing}")],
            vec![formula("x", "{x}")],
            vec![formula("x", "{y}"), formula("y", "1")],
        ] {
            let types = [kind("a", properties)];
            assert!(check(&types).is_err(), "{:?}", types[0].properties);
        }
    }
}
