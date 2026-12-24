//! Filtering, sorting and grouping the records of one type.

use std::{cmp::Ordering, mem::discriminant};

use crate::{
    contract::{
        Filter, Group, NoteType, Op, PropertyDef, PropertyKind, Query, QueryResult, Record,
    },
    date, types,
};

/// What a value is compared as.
#[derive(Debug, PartialEq, PartialOrd)]
enum Key {
    Number(f64),
    Text(String),
}

fn lower(text: &str) -> String {
    text.to_lowercase()
}

/// A written value as its kind compares it; `None` if it does not fit the kind.
fn key(property: &PropertyDef, value: &str) -> Option<Key> {
    if !types::fits(property, value) {
        return None;
    }
    let value = lower(value);
    Some(match property.kind {
        PropertyKind::Number => Key::Number(value.parse().ok()?),
        PropertyKind::Checkbox => Key::Number(f64::from(u8::from(value == "true"))),
        // In the order the options are listed.
        PropertyKind::Status | PropertyKind::Select => Key::Number(
            property
                .options
                .iter()
                .position(|option| lower(option) == value)? as f64,
        ),
        // What is worked out is a number or a text, value by value.
        PropertyKind::Rollup | PropertyKind::Formula => match value.parse() {
            Ok(number) => Key::Number(number),
            Err(_) => Key::Text(value),
        },
        _ => Key::Text(value),
    })
}

pub(crate) fn value_of<'a>(record: &'a Record, name: &str) -> Option<&'a str> {
    let name = lower(name);
    (record.values.iter())
        .find(|value| value.valid && lower(&value.name) == name)
        .and_then(|value| value.value.as_deref())
}

/// The note's name: its file name without `.md`.
fn note_name(path: &str) -> &str {
    let file = path.rsplit('/').next().unwrap_or(path);
    file.rsplit_once('.').map_or(file, |(name, _)| name)
}

/// The property called `name`, or the note's name under that word.
enum Field<'a> {
    Property(&'a PropertyDef),
    Name,
}

fn field<'a>(kind: &'a NoteType, name: &str) -> Result<Field<'a>, String> {
    let wanted = lower(name);
    match (kind.properties.iter()).find(|property| lower(&property.name) == wanted) {
        Some(property) => Ok(Field::Property(property)),
        None if wanted == "name" => Ok(Field::Name),
        None => Err(format!("{} has no property {name:?}", kind.name)),
    }
}

impl Field<'_> {
    fn text<'r>(&self, record: &'r Record) -> Option<&'r str> {
        match self {
            Field::Property(property) => value_of(record, &property.name),
            Field::Name => Some(note_name(&record.path)),
        }
    }

    fn key(&self, record: &Record) -> Option<Key> {
        match self {
            Field::Property(property) => key(property, value_of(record, &property.name)?),
            Field::Name => Some(Key::Text(lower(note_name(&record.path)))),
        }
    }
}

/// A filter with its wanted values already read.
enum Test<'a> {
    All(Vec<Test<'a>>),
    Any(Vec<Test<'a>>),
    Not(Box<Test<'a>>),
    Empty(Field<'a>),
    Contains(Field<'a>, String),
    Compare(Field<'a>, Op, Key),
}

fn prepare<'a>(filter: &Filter, kind: &'a NoteType, today: &str) -> Result<Test<'a>, String> {
    let all = |filters: &[Filter]| {
        (filters.iter())
            .map(|filter| prepare(filter, kind, today))
            .collect::<Result<Vec<_>, _>>()
    };
    Ok(match filter {
        Filter::All { filters } => Test::All(all(filters)?),
        Filter::Any { filters } => Test::Any(all(filters)?),
        Filter::Not { filter } => Test::Not(Box::new(prepare(filter, kind, today)?)),
        Filter::Is {
            property,
            op,
            value,
        } => {
            let field = field(kind, property)?;
            match op {
                Op::Empty => Test::Empty(field),
                Op::Contains => Test::Contains(field, lower(value)),
                _ => {
                    let wanted = match &field {
                        Field::Name => Some(Key::Text(lower(value))),
                        Field::Property(found) if found.kind == PropertyKind::Date => {
                            date::resolve(value, today).map(Key::Text)
                        }
                        Field::Property(found) => key(found, value),
                    };
                    let wanted = wanted
                        .ok_or_else(|| format!("{value:?} is not a value of {property:?}"))?;
                    Test::Compare(field, *op, wanted)
                }
            }
        }
    })
}

fn passes(test: &Test, record: &Record) -> bool {
    match test {
        Test::All(tests) => tests.iter().all(|test| passes(test, record)),
        Test::Any(tests) => tests.iter().any(|test| passes(test, record)),
        Test::Not(test) => !passes(test, record),
        Test::Empty(field) => field.text(record).is_none(),
        Test::Contains(field, part) => field
            .text(record)
            .is_some_and(|text| lower(text).contains(part)),
        Test::Compare(field, op, wanted) => {
            // A number is neither before nor after a text.
            let key = (field.key(record)).filter(|key| discriminant(key) == discriminant(wanted));
            let Some(order) = key.and_then(|key| key.partial_cmp(wanted)) else {
                return false;
            };
            match op {
                Op::Equals => order == Ordering::Equal,
                Op::Less => order == Ordering::Less,
                Op::AtMost => order != Ordering::Greater,
                Op::Greater => order == Ordering::Greater,
                Op::AtLeast => order != Ordering::Less,
                Op::Contains | Op::Empty => false,
            }
        }
    }
}

/// A missing value sorts last, whichever way the others run.
fn order(one: &Option<Key>, two: &Option<Key>, descending: bool) -> Ordering {
    match (one, two) {
        (Some(one), Some(two)) => {
            let order = one.partial_cmp(two).unwrap_or(Ordering::Equal);
            if descending { order.reverse() } else { order }
        }
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

fn group(rows: &[Record], kind: &NoteType, name: &str) -> Result<Vec<Group>, String> {
    let field = field(kind, name)?;
    // Every option is a group, so a board has its columns while they are empty.
    let fixed: Vec<String> = match &field {
        Field::Property(found) if found.kind == PropertyKind::Checkbox => {
            vec!["false".to_owned(), "true".to_owned()]
        }
        Field::Property(found) => found.options.clone(),
        Field::Name => Vec::new(),
    };
    let mut groups: Vec<(Option<Key>, Group)> = (fixed.into_iter().enumerate())
        .map(|(at, value)| {
            let group = Group {
                value,
                paths: Vec::new(),
            };
            (Some(Key::Number(at as f64)), group)
        })
        .collect();
    let mut without = Vec::new();
    for record in rows {
        let (Some(key), Some(text)) = (field.key(record), field.text(record)) else {
            without.push(record.path.clone());
            continue;
        };
        let found = (groups.iter_mut()).find(|(_, group)| lower(&group.value) == lower(text));
        match found {
            Some((_, group)) => group.paths.push(record.path.clone()),
            None => groups.push((
                Some(key),
                Group {
                    value: text.to_owned(),
                    paths: vec![record.path.clone()],
                },
            )),
        }
    }
    groups.sort_by(|(one, _), (two, _)| order(one, two, false));
    let mut groups: Vec<Group> = groups.into_iter().map(|(_, group)| group).collect();
    if !without.is_empty() {
        groups.push(Group {
            value: String::new(),
            paths: without,
        });
    }
    Ok(groups)
}

/// The records of the query's type that pass, in its order.
pub(crate) fn run(
    all_types: &[NoteType],
    records: Vec<Record>,
    query: &Query,
    today: &str,
) -> Result<QueryResult, String> {
    let wanted = lower(&query.note_type);
    let kind = (all_types.iter())
        .find(|kind| lower(&kind.name) == wanted)
        .ok_or_else(|| format!("there is no type {:?}", query.note_type))?;
    let test = (query.filter.as_ref())
        .map(|filter| prepare(filter, kind, today))
        .transpose()?;
    let sorts = (query.sort.iter())
        .map(|sort| Ok((field(kind, &sort.property)?, sort.descending)))
        .collect::<Result<Vec<_>, String>>()?;

    let mut rows: Vec<Record> = (records.into_iter())
        .filter(|record| record.note_type == kind.name)
        .filter(|record| test.as_ref().is_none_or(|test| passes(test, record)))
        .collect();
    // Stable, so records that compare equal stay in path order.
    rows.sort_by(|one, two| {
        (sorts.iter()).fold(Ordering::Equal, |found, (field, descending)| {
            found.then_with(|| order(&field.key(one), &field.key(two), *descending))
        })
    });
    let groups = match &query.group {
        Some(name) => group(&rows, kind, name)?,
        None => Vec::new(),
    };
    Ok(QueryResult {
        note_type: kind.clone(),
        rows,
        groups,
    })
}

#[cfg(test)]
mod tests {
    use super::run;
    use crate::contract::{
        Filter, NoteType, Op, PropertyDef, PropertyKind, PropertyValue, Query, Record, Sort,
    };

    fn task() -> NoteType {
        let property = |name: &str, kind, options: &[&str]| PropertyDef {
            name: name.to_owned(),
            kind,
            options: options.iter().map(|&o| o.to_owned()).collect(),
            ..PropertyDef::default()
        };
        NoteType {
            name: "task".to_owned(),
            template: String::new(),
            properties: vec![
                property("status", PropertyKind::Status, &["to do", "doing", "done"]),
                property("due", PropertyKind::Date, &[]),
                property("points", PropertyKind::Number, &[]),
            ],
        }
    }

    fn record(path: &str, values: &[(&str, &str)]) -> Record {
        Record {
            path: path.to_owned(),
            note_type: "task".to_owned(),
            values: (values.iter())
                .map(|&(name, value)| PropertyValue {
                    name: name.to_owned(),
                    value: Some(value.to_owned()),
                    valid: true,
                })
                .collect(),
            links: Vec::new(),
            blocked_by: Vec::new(),
            cycle: false,
        }
    }

    fn records() -> Vec<Record> {
        vec![
            record(
                "a.md",
                &[("status", "done"), ("points", "10"), ("due", "2026-12-01")],
            ),
            record(
                "b.md",
                &[("status", "To Do"), ("points", "9"), ("due", "2026-12-30")],
            ),
            record("c.md", &[("status", "doing")]),
        ]
    }

    fn query(filter: Option<Filter>, sort: &[(&str, bool)], group: Option<&str>) -> Query {
        Query {
            note_type: "Task".to_owned(),
            filter,
            sort: (sort.iter())
                .map(|&(property, descending)| Sort {
                    property: property.to_owned(),
                    descending,
                })
                .collect(),
            group: group.map(str::to_owned),
        }
    }

    fn is(property: &str, op: Op, value: &str) -> Filter {
        Filter::Is {
            property: property.to_owned(),
            op,
            value: value.to_owned(),
        }
    }

    fn paths(query: &Query) -> Vec<String> {
        let result = run(&[task()], records(), query, "2026-12-24").unwrap();
        result.rows.into_iter().map(|row| row.path).collect()
    }

    #[test]
    fn filters_combine_and_dates_are_relative_to_today() {
        let overdue = Filter::All {
            filters: vec![
                is("due", Op::Less, "today"),
                Filter::Not {
                    filter: Box::new(is("name", Op::Equals, "z")),
                },
            ],
        };
        assert_eq!(paths(&query(Some(overdue), &[], None)), ["a.md"]);
        let either = Filter::Any {
            filters: vec![is("points", Op::AtLeast, "10"), is("due", Op::Empty, "")],
        };
        assert_eq!(paths(&query(Some(either), &[], None)), ["a.md", "c.md"]);
        let before_done = is("status", Op::Less, "done");
        assert_eq!(
            paths(&query(Some(before_done), &[], None)),
            ["b.md", "c.md"]
        );
    }

    #[test]
    fn sorting_reads_numbers_as_numbers_and_puts_the_missing_last() {
        assert_eq!(
            paths(&query(None, &[("points", false)], None)),
            ["b.md", "a.md", "c.md"]
        );
        assert_eq!(
            paths(&query(None, &[("points", true)], None)),
            ["a.md", "b.md", "c.md"]
        );
        assert_eq!(
            paths(&query(None, &[("status", false)], None)),
            ["b.md", "c.md", "a.md"]
        );
    }

    #[test]
    fn every_option_is_a_group_and_the_rest_come_after() {
        let result = run(&[task()], records(), &query(None, &[], Some("status")), "").unwrap();
        let found: Vec<(&str, usize)> = (result.groups.iter())
            .map(|group| (group.value.as_str(), group.paths.len()))
            .collect();
        assert_eq!(found, [("to do", 1), ("doing", 1), ("done", 1)]);
        let result = run(&[task()], records(), &query(None, &[], Some("points")), "").unwrap();
        let found: Vec<&str> = result.groups.iter().map(|g| g.value.as_str()).collect();
        assert_eq!(found, ["9", "10", ""]);
    }

    #[test]
    fn what_cannot_be_asked_is_said() {
        for bad in [
            query(Some(is("colour", Op::Equals, "red")), &[], None),
            query(Some(is("points", Op::Less, "many")), &[], None),
            query(None, &[("colour", false)], None),
            query(None, &[], Some("colour")),
        ] {
            assert!(
                run(&[task()], records(), &bad, "2026-12-24").is_err(),
                "{bad:?}"
            );
        }
        let mut unknown = query(None, &[], None);
        unknown.note_type = "cat".to_owned();
        assert!(run(&[task()], records(), &unknown, "").is_err());
    }
}
