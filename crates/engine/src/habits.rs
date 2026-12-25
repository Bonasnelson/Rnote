//! Habit ticks and time entries, written as plain lines of daily notes.
//! `- habit: Read` means done that day. `- time: 09:00-10:30 Writing` is time
//! spent, and `- time: 09:00- Writing` is time still running.

use crate::{
    contract::{DayLog, LogChange, Logs, TimeEntry, TimeTotal},
    links,
};
use std::{collections::BTreeMap, ops::Range};

pub(crate) fn path(date: &str) -> String {
    format!("Daily/{date}.md")
}

enum Entry<'a> {
    Habit(&'a str),
    Time {
        start: &'a str,
        end: Option<&'a str>,
        label: &'a str,
    },
}

/// Minutes after midnight of an `HH:MM`.
fn clock(time: &str) -> Option<u32> {
    let (hour, minute) = time.split_once(':')?;
    let part = |text: &str, under: u32| {
        (text.len() == 2 && text.bytes().all(|b| b.is_ascii_digit()))
            .then(|| text.parse::<u32>().ok().filter(|n| *n < under))
            .flatten()
    };
    Some(part(hour, 24)? * 60 + part(minute, 60)?)
}

fn entry(line: &str) -> Option<Entry<'_>> {
    let rest = line
        .trim_start()
        .strip_prefix(['-', '*', '+'])?
        .strip_prefix(' ')?
        .trim();
    if let Some(name) = rest.strip_prefix("habit:") {
        let name = name.trim();
        return (!name.is_empty()).then_some(Entry::Habit(name));
    }
    let rest = rest.strip_prefix("time:")?.trim_start();
    let start = rest.get(..5).filter(|time| clock(time).is_some())?;
    let rest = rest.get(5..)?.strip_prefix('-')?;
    let end = rest.get(..5).filter(|time| clock(time).is_some());
    let label = &rest[end.map_or(0, str::len)..];
    (label.starts_with(' ') && !label.trim().is_empty()).then(|| Entry::Time {
        start,
        end,
        label: label.trim(),
    })
}

/// Every entry with where its line is, leaving out front matter and code.
fn entries(text: &str) -> Vec<(Range<usize>, Entry<'_>)> {
    let body = links::body_start(text);
    let code = links::code_ranges(text);
    let mut offset = 0;
    let mut found = Vec::new();
    for ended in text.split_inclusive('\n') {
        let start = offset;
        offset += ended.len();
        let line = ended.trim_end_matches(['\n', '\r']);
        if start < body || code.iter().any(|range| range.contains(&start)) {
            continue;
        }
        if let Some(entry) = entry(line) {
            found.push((start..start + line.len(), entry));
        }
    }
    found
}

/// What a daily note holds, if anything.
pub(crate) fn day(date: &str, text: &str) -> Option<DayLog> {
    let mut log = DayLog {
        date: date.to_owned(),
        habits: Vec::new(),
        times: Vec::new(),
    };
    for (_, entry) in entries(text) {
        match entry {
            Entry::Habit(name) => {
                let name = name.to_owned();
                if !log.habits.contains(&name) {
                    log.habits.push(name);
                }
            }
            Entry::Time { start, end, label } => {
                let minutes = end.and_then(|end| {
                    // An end before the start is past midnight.
                    Some((clock(end)? + 1440 - clock(start)?) % 1440)
                });
                log.times.push(TimeEntry {
                    start: start.to_owned(),
                    end: end.map(str::to_owned),
                    label: label.to_owned(),
                    minutes,
                });
            }
        }
    }
    (!log.habits.is_empty() || !log.times.is_empty()).then_some(log)
}

/// The days with the time spent on each label over all of them.
pub(crate) fn logs(days: Vec<DayLog>) -> Logs {
    let mut spent = BTreeMap::<&str, u32>::new();
    for time in days.iter().flat_map(|day| &day.times) {
        *spent.entry(&time.label).or_default() += time.minutes.unwrap_or(0);
    }
    let mut totals: Vec<TimeTotal> = spent
        .into_iter()
        .map(|(label, minutes)| TimeTotal {
            label: label.to_owned(),
            minutes,
        })
        .collect();
    totals.sort_by_key(|total| std::cmp::Reverse(total.minutes));
    Logs { days, totals }
}

/// A name or label that stays on its one line.
fn named(name: &str) -> Result<&str, String> {
    let name = name.trim();
    (!name.is_empty() && name.chars().count() <= 200 && !name.chars().any(char::is_control))
        .then_some(name)
        .ok_or_else(|| "Give a name on one line, at most 200 characters.".into())
}

fn at(time: &str) -> Result<&str, String> {
    clock(time)
        .map(|_| time)
        .ok_or_else(|| "Give the time as hours and minutes, such as 09:00.".into())
}

fn appended(text: &str, line: &str) -> Result<String, String> {
    let ending = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out = text.to_owned();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push_str(ending);
    }
    out.push_str(line);
    out.push_str(ending);
    if entries(&out).len() == entries(text).len() {
        return Err("This note ends inside a code block. Close it first.".into());
    }
    Ok(out)
}

/// `text` with the running time, if there is one, ended at `end`.
fn stopped(text: &str, end: &str) -> Option<String> {
    let line = entries(text)
        .into_iter()
        .rev()
        .find(|(_, entry)| matches!(entry, Entry::Time { end: None, .. }))?
        .0;
    let from = line.start + text[line.clone()].find("time:")?;
    let dash = from + text[from..line.end].find('-')?;
    let mut out = text.to_owned();
    out.insert_str(dash + 1, end);
    Some(out)
}

pub(crate) fn changed(text: &str, change: &LogChange) -> Result<String, String> {
    match change {
        LogChange::Habit { name, done } => {
            let name = named(name)?;
            let same = |entry: &Entry| matches!(entry, Entry::Habit(held) if held.to_lowercase() == name.to_lowercase());
            let held = entries(text);
            if *done {
                if held.iter().any(|(_, entry)| same(entry)) {
                    return Ok(text.to_owned());
                }
                return appended(text, &format!("- habit: {name}"));
            }
            let mut out = text.to_owned();
            for (line, _) in held.iter().rev().filter(|(_, entry)| same(entry)) {
                let ending = &text[line.end..];
                let ending = ending.find('\n').map_or(ending.len(), |at| at + 1);
                out.replace_range(line.start..line.end + ending, "");
            }
            Ok(out)
        }
        LogChange::Start { label, at: start } => {
            let (label, start) = (named(label)?, at(start)?);
            // One thing at a time: what runs ends where this starts.
            let text = stopped(text, start).unwrap_or_else(|| text.to_owned());
            appended(&text, &format!("- time: {start}- {label}"))
        }
        LogChange::Stop { at: end } => {
            stopped(text, at(end)?).ok_or_else(|| "No time is running.".into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn habit(name: &str, done: bool) -> LogChange {
        LogChange::Habit {
            name: name.into(),
            done,
        }
    }

    fn start(label: &str, at: &str) -> LogChange {
        LogChange::Start {
            label: label.into(),
            at: at.into(),
        }
    }

    #[test]
    fn a_habit_is_ticked_once_and_unticked_by_taking_its_line_out() {
        let text = changed("# Day\n\n", &habit("Read", true)).unwrap();
        assert_eq!(text, "# Day\n\n- habit: Read\n");
        assert_eq!(changed(&text, &habit("read", true)).unwrap(), text);
        assert_eq!(changed(&text, &habit("READ", false)).unwrap(), "# Day\n\n");
    }

    #[test]
    fn starting_ends_what_runs_and_totals_add_up_past_midnight() {
        let mut text = String::new();
        for change in [
            start("Writing", "23:30"),
            start("Reading", "00:15"),
            LogChange::Stop { at: "01:00".into() },
        ] {
            text = changed(&text, &change).unwrap();
        }
        assert_eq!(
            text,
            "- time: 23:30-00:15 Writing\n- time: 00:15-01:00 Reading\n"
        );
        let all = logs(vec![
            day("2026-01-01", &text).unwrap(),
            day(
                "2026-01-02",
                "- time: 10:00-10:10 Reading\n- time: 11:00- Reading\n",
            )
            .unwrap(),
        ]);
        let totals: Vec<_> = all.totals.iter().map(|t| (&*t.label, t.minutes)).collect();
        assert_eq!(totals, [("Reading", 55), ("Writing", 45)]);
    }

    #[test]
    fn code_front_matter_and_broken_lines_are_not_entries() {
        let text = "---\nx: 1\n- habit: no\n---\n```\n- habit: no\n```\n- time: 9:00- no\n- time: 09:00-10:00no\n";
        assert_eq!(day("2026-01-01", text), None);
        assert!(changed("```\nopen", &habit("Read", true)).is_err());
        assert!(changed("", &habit("two\nlines", true)).is_err());
        assert!(changed("", &LogChange::Stop { at: "09:00".into() }).is_err());
    }

    #[test]
    fn a_windows_note_keeps_its_line_endings() {
        let text = changed("# Day\r\n", &habit("Read", true)).unwrap();
        assert_eq!(text, "# Day\r\n- habit: Read\r\n");
        assert_eq!(changed(&text, &habit("Read", false)).unwrap(), "# Day\r\n");
    }
}
