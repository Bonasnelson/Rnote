//! Tasks: checklist lines with the markers of the Obsidian Tasks plugin.

use crate::{
    contract::{Priority, Task, TaskChange},
    date, links,
};
use std::{collections::HashMap, ops::Range};

/// One task line, as far as it is understood. What is not understood stays in
/// `text` and in the line.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Line {
    pub done: bool,
    pub text: String,
    pub due: Option<String>,
    pub scheduled: Option<String>,
    pub done_on: Option<String>,
    pub priority: Priority,
    pub repeat: Option<String>,
    pub id: Option<String>,
    pub depends: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Due,
    Scheduled,
    Done,
    Priority(Priority),
    Repeat,
    Id,
    Depends,
}

const MARKERS: [(char, Kind); 11] = [
    ('📅', Kind::Due),
    ('⏳', Kind::Scheduled),
    ('✅', Kind::Done),
    ('🔺', Kind::Priority(Priority::Highest)),
    ('⏫', Kind::Priority(Priority::High)),
    ('🔼', Kind::Priority(Priority::Medium)),
    ('🔽', Kind::Priority(Priority::Low)),
    ('⏬', Kind::Priority(Priority::Lowest)),
    ('🔁', Kind::Repeat),
    ('🆔', Kind::Id),
    ('⛔', Kind::Depends),
];

struct Marker<'a> {
    kind: Kind,
    at: Range<usize>,
    value: &'a str,
}

/// Where the `x` or space of the checkbox is, if the line is a task.
fn checkbox(line: &str) -> Option<usize> {
    let mut rest = line.trim_start_matches([' ', '\t']);
    while let Some(quoted) = rest.strip_prefix('>') {
        rest = quoted.trim_start_matches([' ', '\t']);
    }
    let after = match rest.strip_prefix(['-', '*', '+']) {
        Some(after) => after,
        None => {
            let number = rest.trim_start_matches(|c: char| c.is_ascii_digit());
            (number.len() < rest.len())
                .then(|| number.strip_prefix(['.', ')']))
                .flatten()?
        }
    };
    let boxed = after
        .strip_prefix([' ', '\t'])?
        .trim_start_matches([' ', '\t']);
    let inside = boxed.strip_prefix('[')?;
    let tail = inside.strip_prefix([' ', 'x', 'X'])?.strip_prefix(']')?;
    (tail.is_empty() || tail.starts_with([' ', '\t'])).then(|| line.len() - inside.len())
}

/// The longest start of `text` made of `allowed` characters.
fn run(text: &str, allowed: impl Fn(char) -> bool) -> &str {
    &text[..text.find(|c| !allowed(c)).unwrap_or(text.len())]
}

fn markers(line: &str) -> Vec<Marker<'_>> {
    let Some(mark) = checkbox(line) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    let mut from = mark + 2;
    for (at, symbol) in line.char_indices() {
        if at < from {
            continue;
        }
        let Some(&(_, kind)) = MARKERS.iter().find(|(marker, _)| *marker == symbol) else {
            continue;
        };
        let mut after = &line[at + symbol.len_utf8()..];
        after = after.strip_prefix('\u{fe0f}').unwrap_or(after);
        let spaced = after.trim_start_matches(' ');
        let value = match kind {
            Kind::Priority(_) => &after[..0],
            Kind::Due | Kind::Scheduled | Kind::Done => {
                let day = spaced.get(..10).filter(|day| date::days(day).is_some());
                let Some(day) = day else { continue };
                day
            }
            Kind::Repeat => {
                run(spaced, |c| c.is_ascii_alphanumeric() || " ,!".contains(c)).trim_end()
            }
            Kind::Id => run(spaced, |c| c.is_ascii_alphanumeric() || "-_".contains(c)),
            Kind::Depends => {
                run(spaced, |c| c.is_ascii_alphanumeric() || "-_, ".contains(c)).trim_end()
            }
        };
        if value.is_empty() && !matches!(kind, Kind::Priority(_)) {
            continue;
        }
        // The value is a slice of `line`, so this is where it ends.
        let end = value.as_ptr() as usize - line.as_ptr() as usize + value.len();
        found.push(Marker {
            kind,
            at: at..end,
            value,
        });
        from = end;
    }
    found
}

pub(crate) fn parse(line: &str) -> Option<Line> {
    let mark = checkbox(line)?;
    let mut task = Line {
        done: &line[mark..=mark] != " ",
        ..Line::default()
    };
    let mut from = mark + 2;
    let mut text = String::new();
    for marker in markers(line) {
        text.push_str(&line[from..marker.at.start]);
        from = marker.at.end;
        let value = marker.value.to_owned();
        match marker.kind {
            Kind::Due => task.due = Some(value),
            Kind::Scheduled => task.scheduled = Some(value),
            Kind::Done => task.done_on = Some(value),
            Kind::Priority(priority) => task.priority = priority,
            Kind::Repeat => task.repeat = Some(value),
            Kind::Id => task.id = Some(value),
            Kind::Depends => {
                task.depends = value
                    .split([',', ' '])
                    .filter(|id| !id.is_empty())
                    .map(str::to_owned)
                    .collect();
            }
        }
    }
    text.push_str(&line[from..]);
    task.text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    Some(task)
}

/// The tasks of the lines the index holds, each with the open ones it waits for.
pub(crate) fn all(rows: Vec<(String, u32, String)>) -> Vec<Task> {
    let read: Vec<_> = rows
        .into_iter()
        .filter_map(|(path, line, raw)| Some((parse(&raw)?, path, line, raw)))
        .collect();
    let open: HashMap<String, String> = read
        .iter()
        .filter(|(task, ..)| !task.done)
        .filter_map(|(task, ..)| Some((task.id.clone()?, task.text.clone())))
        .collect();
    read.into_iter()
        .map(|(task, path, line, raw)| {
            let depends = task.depends.iter().filter(|_| !task.done);
            Task {
                path,
                line,
                raw,
                done: task.done,
                waiting: depends.filter_map(|id| open.get(id).cloned()).collect(),
                text: task.text,
                due: task.due,
                scheduled: task.scheduled,
                done_on: task.done_on,
                priority: task.priority,
                repeat: task.repeat,
            }
        })
        .collect()
}

/// The task lines of a note with their line numbers from 1, leaving out front
/// matter and code.
pub(crate) fn lines(text: &str) -> Vec<(u32, &str)> {
    let body = links::body_start(text);
    // Parsing the Markdown is only worth it for a note with a task.
    let mut code = None;
    let mut offset = 0;
    let mut found = Vec::new();
    for (number, ended) in (1..).zip(text.split_inclusive('\n')) {
        let start = offset;
        offset += ended.len();
        let line = ended.trim_end_matches('\n');
        let Some(mark) = checkbox(line).filter(|_| start >= body) else {
            continue;
        };
        let code = code.get_or_insert_with(|| links::code_ranges(text));
        if !code.iter().any(|range| range.contains(&(start + mark))) {
            found.push((number, line));
        }
    }
    found
}

/// `line` with the marker of this kind set to `written`, or taken out.
fn with(line: &str, kind: impl Fn(Kind) -> bool, written: Option<String>) -> String {
    let old = markers(line).into_iter().find(|m| kind(m.kind));
    let mut changed = line.to_owned();
    match (old, written) {
        (Some(old), Some(new)) => changed.replace_range(old.at, &new),
        (Some(old), None) => {
            let start = changed[..old.at.start].trim_end_matches(' ').len();
            changed.replace_range(start..old.at.end, "");
        }
        (None, Some(new)) => {
            // A block id has to stay last.
            let trimmed = changed.trim_end();
            let block = trimmed
                .rsplit_once(' ')
                .filter(|(_, last)| last.len() > 1 && last.starts_with('^'));
            let end = block.map_or(trimmed, |(before, _)| before.trim_end()).len();
            changed.insert_str(end, &format!(" {new}"));
        }
        (None, None) => {}
    }
    changed
}

fn symbol(kind: Kind) -> char {
    MARKERS
        .iter()
        .find(|(_, k)| *k == kind)
        .map_or(' ', |(c, _)| *c)
}

fn set(line: &str, kind: Kind, value: Option<&str>) -> String {
    with(
        line,
        |k| k == kind,
        value.map(|value| format!("{} {value}", symbol(kind))),
    )
}

fn checked(line: &str, done: bool) -> String {
    let mut changed = line.to_owned();
    if let Some(mark) = checkbox(line) {
        changed.replace_range(mark..=mark, if done { "x" } else { " " });
    }
    changed
}

pub(crate) fn with_id(line: &str, id: &str) -> String {
    set(line, Kind::Id, Some(id))
}

/// `line` waiting for the task with `id`, or for none.
pub(crate) fn after(line: &str, id: Option<&str>) -> String {
    set(line, Kind::Depends, id)
}

/// `days` moved on by one turn of `rule`, such as `every 2 weeks`.
fn next(rule: &str, from: i64) -> Option<i64> {
    let words: Vec<&str> = rule.strip_prefix("every ")?.split(' ').collect();
    let (count, unit) = match words[..] {
        [unit] => (1, unit),
        [count, unit] => (count.parse().ok().filter(|n| (1..=999).contains(n))?, unit),
        _ => return None,
    };
    match unit.strip_suffix('s').unwrap_or(unit) {
        "day" => from.checked_add(count),
        "week" => from.checked_add(count * 7),
        "month" => months_on(from, count),
        "year" => months_on(from, count * 12),
        _ => None,
    }
}

/// The same day of a later month, or its last day when it is shorter.
fn months_on(from: i64, months: i64) -> Option<i64> {
    let written = date::written(from)?;
    let part = |range: Range<usize>| written.get(range)?.parse::<i64>().ok();
    let (year, month, day) = (part(0..4)?, part(5..7)?, part(8..10)?);
    let total = year * 12 + month - 1 + months;
    (1..=day)
        .rev()
        .find_map(|day| date::days(&format!("{:04}-{:02}-{day:02}", total / 12, total % 12 + 1)))
}

/// The task after `line`, a repeating task done on `today`.
fn following(line: &str, task: &Line, rule: &str, today: &str) -> Result<String, String> {
    let unknown = || {
        format!("RNotes does not understand the repeat rule \"{rule}\". Change it or remove it.")
    };
    let (rule, when_done) = match rule.strip_suffix(" when done") {
        Some(rule) => (rule, true),
        None => (rule, false),
    };
    let old = task.due.as_deref().or(task.scheduled.as_deref());
    let base = old.filter(|_| !when_done).unwrap_or(today);
    let base = date::days(base).ok_or_else(unknown)?;
    let moved = next(rule, base).ok_or_else(unknown)? - old.and_then(date::days).unwrap_or(base);

    // Without its id: what waited for this one must not wait for the next.
    let mut new = set(&set(line, Kind::Done, None), Kind::Id, None);
    for (kind, day) in [(Kind::Due, &task.due), (Kind::Scheduled, &task.scheduled)] {
        if let Some(day) = day.as_deref().and_then(date::days) {
            let day = date::written(day + moved).ok_or_else(unknown)?;
            new = set(&new, kind, Some(&day));
        }
    }
    Ok(checked(&new, false))
}

/// The lines that take the place of `line`: two when a repeating task is done.
pub(crate) fn changed(line: &str, change: &TaskChange, today: &str) -> Result<Vec<String>, String> {
    let task = parse(line).ok_or("This line is not a task.")?;
    let day = |value: &str| {
        date::days(value)
            .map(|_| ())
            .ok_or_else(|| format!("\"{value}\" is not a date."))
    };
    Ok(match change {
        TaskChange::Done { done } if *done == task.done => vec![line.to_owned()],
        TaskChange::Done { done: false } => {
            vec![checked(&set(line, Kind::Done, None), false)]
        }
        TaskChange::Done { done: true } => {
            day(today)?;
            let done = checked(&set(line, Kind::Done, Some(today)), true);
            match &task.repeat {
                Some(rule) => vec![following(line, &task, rule, today)?, done],
                None => vec![done],
            }
        }
        TaskChange::Due { date } => {
            date.as_deref().map(day).transpose()?;
            vec![set(line, Kind::Due, date.as_deref())]
        }
        TaskChange::Priority { priority } => {
            let written = MARKERS
                .iter()
                .find(|(_, kind)| *kind == Kind::Priority(*priority))
                .map(|(symbol, _)| symbol.to_string());
            vec![with(line, |k| matches!(k, Kind::Priority(_)), written)]
        }
        TaskChange::Repeat { rule } => {
            if let Some(rule) = rule {
                let turn = rule.strip_suffix(" when done").unwrap_or(rule);
                next(turn, 0).ok_or_else(|| {
                    format!("RNotes does not understand the repeat rule \"{rule}\".")
                })?;
            }
            vec![set(line, Kind::Repeat, rule.as_deref())]
        }
        // Needs the other task, which only the engine has.
        TaskChange::After { .. } => return Err("This change needs the other task.".to_owned()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TODAY: &str = "2026-12-24";

    fn done(line: &str) -> Vec<String> {
        changed(line, &TaskChange::Done { done: true }, TODAY).unwrap()
    }

    #[test]
    fn reads_the_markers_and_keeps_the_rest_as_text() {
        let task = parse(
            "  - [ ] Call the bank ⏫ 🔁 every 2 weeks ⏳ 2026-12-28 📅 2026-12-30 🆔 ab1 ⛔ cd2, ef3",
        )
        .unwrap();
        assert_eq!(
            task,
            Line {
                done: false,
                text: "Call the bank".into(),
                due: Some("2026-12-30".into()),
                scheduled: Some("2026-12-28".into()),
                done_on: None,
                priority: Priority::High,
                repeat: Some("every 2 weeks".into()),
                id: Some("ab1".into()),
                depends: vec!["cd2".into(), "ef3".into()],
            }
        );
        let odd = parse("> 1. [X] Pay 📅 2026-02-30 🛫 soon ✅ 2026-01-02").unwrap();
        assert!(odd.done);
        assert_eq!(odd.due, None);
        assert_eq!(odd.text, "Pay 📅 2026-02-30 🛫 soon");
        for not in [
            "- [-] no",
            "-[ ] no",
            "[ ] no",
            "- [ ]no",
            "text - [ ] no",
            "",
        ] {
            assert_eq!(parse(not), None, "{not}");
        }
    }

    #[test]
    fn leaves_out_code_and_front_matter() {
        let text = "---\nx: |\n  - [ ] front\n---\n- [ ] one\n\n```\n- [ ] fenced\n```\n\n    - [ ] indented code\n\n- list\n    - [x] two\n";
        assert_eq!(lines(text), [(5, "- [ ] one"), (14, "    - [x] two")]);
    }

    #[test]
    fn a_tick_changes_the_box_and_adds_the_day() {
        assert_eq!(done("- [ ] a  b ^k1"), ["- [x] a  b ✅ 2026-12-24 ^k1"]);
        let back = changed(
            "* [x] a ✅ 2026-12-24 ^k1",
            &TaskChange::Done { done: false },
            TODAY,
        );
        assert_eq!(back.unwrap(), ["* [ ] a ^k1"]);
        assert_eq!(done("- [x] a"), ["- [x] a"]);
    }

    #[test]
    fn a_repeating_task_leaves_the_next_one_above() {
        assert_eq!(
            done("- [ ] rent 🔁 every month ⏳ 2027-01-29 📅 2027-01-31 🆔 r1"),
            [
                "- [ ] rent 🔁 every month ⏳ 2027-02-26 📅 2027-02-28",
                "- [x] rent 🔁 every month ⏳ 2027-01-29 📅 2027-01-31 🆔 r1 ✅ 2026-12-24",
            ]
        );
        assert_eq!(
            done("- [ ] run 🔁 every week when done 📅 2026-01-01")[0],
            "- [ ] run 🔁 every week when done 📅 2026-12-31"
        );
        assert_eq!(
            done("- [ ] water 🔁 every 3 days")[0],
            "- [ ] water 🔁 every 3 days"
        );
        assert_eq!(
            done("- [ ] tax 🔁 every year 📅 2028-02-29")[0],
            "- [ ] tax 🔁 every year 📅 2029-02-28"
        );
        let unknown = changed(
            "- [ ] x 🔁 every weekday",
            &TaskChange::Done { done: true },
            TODAY,
        );
        assert!(unknown.unwrap_err().contains("every weekday"));
    }

    #[test]
    fn due_priority_and_repeat_are_set_replaced_and_removed() {
        let one = |line: &str, change| changed(line, &change, TODAY).unwrap().remove(0);
        let due = |date: Option<&str>| TaskChange::Due {
            date: date.map(str::to_owned),
        };
        assert_eq!(one("- [ ] a", due(Some(TODAY))), "- [ ] a 📅 2026-12-24");
        assert_eq!(
            one("- [ ] a 📅 2026-01-01 b", due(Some(TODAY))),
            "- [ ] a 📅 2026-12-24 b"
        );
        assert_eq!(one("- [ ] a 📅 2026-01-01 b", due(None)), "- [ ] a b");
        let priority = |priority| TaskChange::Priority { priority };
        assert_eq!(one("- [ ] a ⏫", priority(Priority::Low)), "- [ ] a 🔽");
        assert_eq!(one("- [ ] a ⏫ b", priority(Priority::Normal)), "- [ ] a b");
        let rule = TaskChange::Repeat {
            rule: Some("every day".into()),
        };
        assert_eq!(one("- [ ] a", rule), "- [ ] a 🔁 every day");
        assert!(changed("- [ ] a", &due(Some("soon")), TODAY).is_err());
        assert_eq!(with_id("- [ ] a", "q1"), "- [ ] a 🆔 q1");
        assert_eq!(after("- [ ] a ⛔ old", Some("q1")), "- [ ] a ⛔ q1");
        assert_eq!(after("- [ ] a ⛔ q1", None), "- [ ] a");
    }
}
