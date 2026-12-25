//! Events of an iCalendar feed. The text comes from a server: untrusted.

use std::collections::{HashMap, HashSet};

use crate::{
    contract::CalendarEvent,
    date::{civil, days, written},
};

/// More events than this are not shown.
const MOST: usize = 2000;
/// A counted rule is followed no further than this from its first day.
const YEARS: i64 = 40 * 366;
// shortcut: longer text and longer lists than a real meeting has are cut, so
// that one repeating event cannot fill the memory.
const TEXT: usize = 1000;
const NAME: usize = 200;
const PEOPLE: usize = 100;

fn cut(value: &str, most: usize) -> String {
    value.chars().take(most).collect()
}

struct Line<'a> {
    name: String,
    params: &'a str,
    value: &'a str,
}

/// `NAME;PARAM=a;PARAM="b:c":value`
fn line(text: &str) -> Option<Line<'_>> {
    let mut quoted = false;
    let colon = text.char_indices().find_map(|(at, c)| {
        quoted ^= c == '"';
        (c == ':' && !quoted).then_some(at)
    })?;
    let (head, value) = (&text[..colon], &text[colon + 1..]);
    let (name, params) = head.split_once(';').unwrap_or((head, ""));
    Some(Line {
        name: name.to_ascii_uppercase(),
        params,
        value,
    })
}

fn param<'a>(params: &'a str, name: &str) -> Option<&'a str> {
    params.split(';').find_map(|part| {
        let (key, value) = part.split_once('=')?;
        key.eq_ignore_ascii_case(name)
            .then(|| value.trim_matches('"'))
    })
}

fn text(value: &str) -> String {
    let mut out = String::new();
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some('n' | 'N') => out.push('\n'),
                Some(next) => out.push(next),
                None => {}
            },
            _ => out.push(c),
        }
    }
    out
}

/// A day, and the minute of it unless the event takes whole days.
#[derive(Clone, Copy)]
struct Moment {
    day: i64,
    minute: Option<i64>,
    utc: bool,
}

/// `20261224`, `20261224T140000` or `20261224T140000Z`.
fn moment(value: &str) -> Option<Moment> {
    let value = value.trim();
    let date = value.get(..8)?;
    let day = days(&format!(
        "{}-{}-{}",
        date.get(..4)?,
        date.get(4..6)?,
        date.get(6..8)?
    ))?;
    let minute = match value.get(8..) {
        Some("") => None,
        Some(time) => {
            let time = time.strip_prefix('T')?;
            let hour: i64 = time.get(..2)?.parse().ok()?;
            let minute: i64 = time.get(2..4)?.parse().ok()?;
            Some((hour < 24 && minute < 60).then_some(hour * 60 + minute)?)
        }
        None => return None,
    };
    Some(Moment {
        day,
        minute,
        utc: value.ends_with('Z'),
    })
}

/// Monday is 0.
fn weekday(day: i64) -> i64 {
    (day + 3).rem_euclid(7)
}

fn month_length(year: i64, month: i64) -> i64 {
    match month {
        4 | 6 | 9 | 11 => 30,
        2 => 28 + i64::from(year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)),
        _ => 31,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Every {
    Day,
    Week,
    Month,
    Year,
}

struct Rule {
    every: Every,
    interval: i64,
    count: Option<i64>,
    until: Option<Moment>,
    /// Which one of the month (0: every one, negative: from its end), and the day.
    by_day: Vec<(i64, i64)>,
    by_month_day: Vec<i64>,
    by_month: Vec<i64>,
    week_start: i64,
}

fn day_name(name: &str) -> Option<i64> {
    ["MO", "TU", "WE", "TH", "FR", "SA", "SU"]
        .iter()
        .position(|day| name.eq_ignore_ascii_case(day))
        .map(|at| at as i64)
}

/// `None` for a rule this cannot follow; only the first event is then shown.
// shortcut: no BYSETPOS, BYWEEKNO or BYYEARDAY, and nothing under a day; add
// them if a real calendar uses one.
fn rule(value: &str) -> Option<Rule> {
    let mut rule = Rule {
        every: Every::Day,
        interval: 1,
        count: None,
        until: None,
        by_day: Vec::new(),
        by_month_day: Vec::new(),
        by_month: Vec::new(),
        week_start: 0,
    };
    let mut frequency = None;
    let numbers = |value: &str| {
        value
            .split(',')
            .map(|n| n.parse().ok())
            .collect::<Option<Vec<i64>>>()
    };
    for part in value.split(';').filter(|part| !part.is_empty()) {
        let (key, value) = part.split_once('=')?;
        match key.to_ascii_uppercase().as_str() {
            "FREQ" => {
                frequency = Some(match value {
                    "DAILY" => Every::Day,
                    "WEEKLY" => Every::Week,
                    "MONTHLY" => Every::Month,
                    "YEARLY" => Every::Year,
                    _ => return None,
                });
            }
            "INTERVAL" => rule.interval = value.parse().ok().filter(|n| *n > 0)?,
            "COUNT" => rule.count = Some(value.parse().ok()?),
            "UNTIL" => rule.until = Some(moment(value)?),
            "BYMONTHDAY" => rule.by_month_day = numbers(value)?,
            "BYMONTH" => rule.by_month = numbers(value)?,
            "WKST" => rule.week_start = day_name(value)?,
            "BYDAY" => {
                for one in value.split(',') {
                    let at = one.len().checked_sub(2)?;
                    let nth = match one.get(..at)? {
                        "" => 0,
                        n => n.parse().ok()?,
                    };
                    rule.by_day.push((nth, day_name(one.get(at..)?)?));
                }
            }
            _ => return None,
        }
    }
    rule.every = frequency?;
    Some(rule)
}

impl Rule {
    /// Whether the series that began on `first` has one on `day`.
    fn falls(&self, first: i64, day: i64) -> bool {
        let (Some((y0, m0, d0)), Some((y, m, d))) = (civil(first), civil(day)) else {
            return false;
        };
        let week = |day: i64| (day - (weekday(day) - self.week_start).rem_euclid(7)) / 7;
        let apart = match self.every {
            Every::Day => day - first,
            Every::Week => week(day) - week(first),
            Every::Month => (y - y0) * 12 + m - m0,
            Every::Year => y - y0,
        };
        if apart % self.interval != 0 {
            return false;
        }
        let months_ok = if self.by_month.is_empty() {
            self.every != Every::Year || m == m0
        } else {
            self.by_month.contains(&m)
        };
        let length = month_length(y, m);
        let named = |&(nth, name): &(i64, i64)| {
            name == weekday(day)
                && match nth {
                    0 => true,
                    n if n > 0 => (d - 1) / 7 + 1 == n,
                    n => (length - d) / 7 + 1 + n == 0,
                }
        };
        let day_ok = if !self.by_month_day.is_empty() {
            self.by_month_day
                .iter()
                .any(|&n| d == if n < 0 { length + 1 + n } else { n })
                && (self.by_day.is_empty() || self.by_day.iter().any(named))
        } else if !self.by_day.is_empty() {
            self.by_day.iter().any(named)
        } else {
            match self.every {
                Every::Day => true,
                Every::Week => weekday(day) == weekday(first),
                Every::Month | Every::Year => d == d0,
            }
        };
        months_ok && day_ok
    }
}

/// One clock change of a zone the feed describes.
#[derive(Default)]
struct Change {
    from: Option<Moment>,
    rule: Option<Rule>,
    offset: i64,
}

impl Change {
    /// The last time, in minutes of wall clock, this change happened by `at`.
    fn last(&self, at: i64) -> Option<i64> {
        let from = self.from?;
        let clock = from.minute.unwrap_or(0);
        let first = from.day * 1440 + clock;
        let Some(rule) = self.rule.as_ref().filter(|_| first <= at) else {
            return (first <= at).then_some(first);
        };
        // A yearly change happened within the last two years, unless it ended.
        let until = rule.until.map_or(i64::MAX, |until| until.day);
        let end = (at / 1440).min(until);
        (from.day.max(end - 800)..=end)
            .rev()
            .filter(|&day| rule.falls(from.day, day))
            .map(|day| day * 1440 + clock)
            .find(|&when| when <= at)
    }
}

/// `+0100` in minutes.
fn offset(value: &str) -> Option<i64> {
    let value = value.trim();
    let sign = match value.get(..1)? {
        "+" => 1,
        "-" => -1,
        _ => return None,
    };
    let hours: i64 = value.get(1..3)?.parse().ok()?;
    let minutes: i64 = value.get(3..5)?.parse().ok()?;
    Some(sign * (hours * 60 + minutes))
}

type Zones = HashMap<String, Vec<Change>>;

/// The minute of UTC a wall clock minute of `zone` is, if the feed describes it.
fn in_utc(zones: &Zones, zone: &str, at: i64) -> Option<i64> {
    let changes = zones.get(zone)?;
    let latest = changes
        .iter()
        .filter_map(|change| Some((change.last(at)?, change.offset)))
        .max();
    // Before the first change known, its offset is the best there is.
    let offset = latest.map(|(_, offset)| offset);
    Some(at - offset.or_else(|| changes.first().map(|change| change.offset))?)
}

#[derive(Default)]
struct Event {
    uid: String,
    title: String,
    location: String,
    attendees: Vec<String>,
    start: Option<Moment>,
    end: Option<Moment>,
    zone: Option<String>,
    rule: Option<String>,
    skipped: Vec<i64>,
    /// The day of the series this one stands in for.
    replaces: Option<i64>,
    cancelled: bool,
}

impl Event {
    /// A day and minute of this event as it is given out.
    fn given(&self, zones: &Zones, day: i64, minute: Option<i64>, utc: bool) -> Option<String> {
        let Some(minute) = minute else {
            return written(day);
        };
        let wall = day * 1440 + minute;
        let universal = if utc {
            Some(wall)
        } else {
            self.zone
                .as_deref()
                .and_then(|zone| in_utc(zones, zone, wall))
        };
        let at = universal.unwrap_or(wall);
        let (hour, minute) = (at.rem_euclid(1440) / 60, at.rem_euclid(60));
        let z = if universal.is_some() { "Z" } else { "" };
        Some(format!(
            "{}T{hour:02}:{minute:02}{z}",
            written(at.div_euclid(1440))?
        ))
    }

    fn at(&self, zones: &Zones, day: i64) -> Option<CalendarEvent> {
        let start = self.start?;
        let end = self.end.unwrap_or(start);
        Some(CalendarEvent {
            uid: self.uid.clone(),
            title: self.title.clone(),
            start: self.given(zones, day, start.minute, start.utc)?,
            end: self.given(zones, day + (end.day - start.day), end.minute, end.utc)?,
            location: self.location.clone(),
            attendees: self.attendees.clone(),
        })
    }

    /// The days of the event that touch `from..=to`, one more on each side for
    /// time zones.
    fn falls_on(&self, zones: &Zones, from: i64, to: i64) -> Vec<i64> {
        let Some(start) = self.start else {
            return Vec::new();
        };
        let span = self.end.map_or(0, |end| (end.day - start.day).max(0));
        let (low, high) = (from - 1 - span, to + 1);
        let Some(rule) = self.rule.as_deref().and_then(rule) else {
            return (low..=high)
                .contains(&start.day)
                .then_some(start.day)
                .into_iter()
                .collect();
        };
        // A counted series has to be walked from its first day.
        let begin = if rule.count.is_some() {
            start.day
        } else {
            start.day.max(low)
        };
        let mut left = rule.count.unwrap_or(i64::MAX);
        let mut found = Vec::new();
        for day in begin..=high.min(start.day.saturating_add(YEARS).max(begin)) {
            if left == 0 || found.len() >= MOST {
                break;
            }
            // The first day counts whether or not the rule names it.
            if day != start.day && !rule.falls(start.day, day) {
                continue;
            }
            if let Some(until) = rule.until {
                let past = match (until.utc, until.minute, start.minute) {
                    (true, Some(limit), Some(minute)) => {
                        let wall = day * 1440 + minute;
                        let at = (self.zone.as_deref())
                            .and_then(|zone| in_utc(zones, zone, wall))
                            .unwrap_or(wall);
                        at > until.day * 1440 + limit
                    }
                    _ => day > until.day,
                };
                if past {
                    break;
                }
            }
            left -= 1;
            if day >= low && !self.skipped.contains(&day) {
                found.push(day);
            }
        }
        found
    }
}

/// The events between the days `from` and `to`, by start. `Err` if the text is
/// no calendar.
pub fn events(feed: &str, from: &str, to: &str) -> Result<Vec<CalendarEvent>, String> {
    let (Some(from), Some(to)) = (days(from), days(to)) else {
        return Err("These are not two days.".to_owned());
    };
    // A line that starts with a space goes on the one before.
    let unfolded = feed
        .replace("\r\n", "\n")
        .replace("\n ", "")
        .replace("\n\t", "");
    if !unfolded.trim_start().starts_with("BEGIN:VCALENDAR") {
        return Err("This is not a calendar.".to_owned());
    }
    let mut zones = Zones::new();
    let mut found: Vec<Event> = Vec::new();
    let mut open: Vec<String> = Vec::new();
    let (mut event, mut zone, mut change) = (Event::default(), String::new(), Change::default());
    for line in unfolded.lines().filter_map(line) {
        match line.name.as_str() {
            "BEGIN" => {
                open.push(line.value.to_ascii_uppercase());
                match open.last().map(String::as_str) {
                    Some("VEVENT") => event = Event::default(),
                    Some("VTIMEZONE") => zone.clear(),
                    Some("STANDARD" | "DAYLIGHT") => change = Change::default(),
                    _ => {}
                }
                continue;
            }
            "END" => {
                match open.pop().as_deref() {
                    Some("VEVENT") => found.push(std::mem::take(&mut event)),
                    Some("STANDARD" | "DAYLIGHT") => {
                        zones
                            .entry(zone.clone())
                            .or_default()
                            .push(std::mem::take(&mut change));
                    }
                    _ => {}
                }
                continue;
            }
            _ => {}
        }
        match (open.last().map(String::as_str), line.name.as_str()) {
            (Some("VTIMEZONE"), "TZID") => zone = line.value.to_owned(),
            (Some("STANDARD" | "DAYLIGHT"), "DTSTART") => change.from = moment(line.value),
            (Some("STANDARD" | "DAYLIGHT"), "RRULE") => change.rule = rule(line.value),
            (Some("STANDARD" | "DAYLIGHT"), "TZOFFSETTO") => {
                change.offset = offset(line.value).unwrap_or(0);
            }
            (Some("VEVENT"), name) => match name {
                "UID" => event.uid = cut(line.value, TEXT),
                "SUMMARY" => event.title = cut(&text(line.value), TEXT),
                "LOCATION" => event.location = cut(&text(line.value), TEXT),
                "DTSTART" => {
                    event.start = moment(line.value);
                    event.zone = param(line.params, "TZID").map(str::to_owned);
                }
                "DTEND" => event.end = moment(line.value),
                "RRULE" => event.rule = Some(line.value.to_owned()),
                "EXDATE" => {
                    (event.skipped).extend(line.value.split(',').filter_map(moment).map(|m| m.day))
                }
                "RECURRENCE-ID" => event.replaces = moment(line.value).map(|m| m.day),
                "STATUS" => event.cancelled = line.value.eq_ignore_ascii_case("CANCELLED"),
                "ATTENDEE" if event.attendees.len() < PEOPLE => {
                    let name = param(line.params, "CN").unwrap_or_else(|| {
                        let address = line.value;
                        match address.get(..7) {
                            Some(start) if start.eq_ignore_ascii_case("mailto:") => &address[7..],
                            _ => address,
                        }
                    });
                    event.attendees.push(cut(name, NAME));
                }
                _ => {}
            },
            _ => {}
        }
    }
    let replaced: HashSet<(String, i64)> = (found.iter())
        .filter_map(|event| Some((event.uid.clone(), event.replaces?)))
        .collect();
    for event in &mut found {
        if event.replaces.is_none() {
            let own = replaced.iter().filter(|(uid, _)| *uid == event.uid);
            event.skipped.extend(own.map(|&(_, day)| day));
        }
    }
    let mut events: Vec<CalendarEvent> = (found.iter())
        .filter(|event| !event.cancelled)
        .flat_map(|event| {
            (event.falls_on(&zones, from, to).into_iter()).filter_map(|day| event.at(&zones, day))
        })
        .take(MOST)
        .collect();
    events.sort_by(|a, b| (&a.start, &a.title).cmp(&(&b.start, &b.title)));
    Ok(events)
}

#[cfg(test)]
mod tests {
    use super::events;

    fn feed(body: &str) -> String {
        format!("BEGIN:VCALENDAR\r\n{body}END:VCALENDAR\r\n")
    }

    fn event(lines: &str) -> String {
        format!("BEGIN:VEVENT\r\n{lines}END:VEVENT\r\n")
    }

    fn starts(feed: &str, from: &str, to: &str) -> Vec<String> {
        (events(feed, from, to).unwrap().into_iter())
            .map(|event| event.start)
            .collect()
    }

    const PARIS: &str = "BEGIN:VTIMEZONE\r\nTZID:Romance Standard Time\r\n\
        BEGIN:STANDARD\r\nDTSTART:16011028T030000\r\nRRULE:FREQ=YEARLY;BYDAY=-1SU;BYMONTH=10\r\n\
        TZOFFSETTO:+0100\r\nEND:STANDARD\r\n\
        BEGIN:DAYLIGHT\r\nDTSTART:16010325T020000\r\nRRULE:FREQ=YEARLY;BYDAY=-1SU;BYMONTH=3\r\n\
        TZOFFSETTO:+0200\r\nEND:DAYLIGHT\r\nEND:VTIMEZONE\r\n";

    #[test]
    fn reads_one_event_with_folded_and_escaped_text() {
        let feed = feed(&event(
            "UID:1\r\nSUMMARY:Plan\\, then\r\n  build\r\nDTSTART:20261224T140000Z\r\n\
             DTEND:20261224T150000Z\r\nATTENDEE;CN=\"Sam: PM\":mailto:sam@example.com\r\n\
             ATTENDEE:MAILTO:kim@example.com\r\n",
        ));
        let found = events(&feed, "2026-12-24", "2026-12-24").unwrap();
        assert_eq!(found[0].title, "Plan, then build");
        assert_eq!(found[0].start, "2026-12-24T14:00Z");
        assert_eq!(found[0].end, "2026-12-24T15:00Z");
        assert_eq!(found[0].attendees, ["Sam: PM", "kim@example.com"]);
        assert!(starts(&feed, "2027-02-01", "2027-02-02").is_empty());
        assert!(events("<html>", "2026-12-24", "2026-12-24").is_err());
    }

    #[test]
    fn a_zone_the_feed_describes_is_given_in_utc_summer_and_winter() {
        let weekly = event(
            "UID:1\r\nSUMMARY:Stand-up\r\n\
             DTSTART;TZID=Romance Standard Time:20260105T090000\r\nRRULE:FREQ=WEEKLY;BYDAY=MO\r\n",
        );
        let feed = feed(&format!("{PARIS}{weekly}"));
        assert_eq!(
            starts(&feed, "2026-07-06", "2026-07-06"),
            ["2026-07-06T07:00Z"]
        );
        assert_eq!(
            starts(&feed, "2026-12-21", "2026-12-21"),
            ["2026-12-21T08:00Z"]
        );
    }

    #[test]
    fn repeats_with_count_exceptions_and_a_moved_one() {
        let series = event(
            "UID:1\r\nDTSTART:20261201T100000\r\nRRULE:FREQ=DAILY;INTERVAL=2;COUNT=4\r\n\
             EXDATE:20261203T100000\r\n",
        );
        let moved = event("UID:1\r\nRECURRENCE-ID:20261205T100000\r\nDTSTART:20261206T120000\r\n");
        assert_eq!(
            starts(&feed(&(series + &moved)), "2026-12-01", "2026-12-31"),
            ["2026-12-01T10:00", "2026-12-06T12:00", "2026-12-07T10:00"]
        );
    }

    #[test]
    fn a_feed_cannot_fill_the_memory_or_overflow() {
        let long = "x".repeat(5000);
        let people = format!("ATTENDEE;CN={long}:mailto:a@example.com\r\n").repeat(150);
        let huge = event(&format!(
            "UID:{long}\r\nSUMMARY:{long}\r\nLOCATION:{long}\r\nDTSTART:20261224T100000Z\r\n\
             RRULE:FREQ=MONTHLY;BYDAY=-9223372036854775808MO\r\n{people}"
        ));
        let found = events(&feed(&huge), "2026-12-24", "2027-01-31").unwrap();
        let first = &found[0];
        assert_eq!(first.uid.len(), 1000);
        assert_eq!(first.title.len(), 1000);
        assert_eq!(first.location.len(), 1000);
        assert_eq!(first.attendees.len(), 100);
        assert_eq!(first.attendees[0].len(), 200);
    }

    #[test]
    fn monthly_and_yearly_rules_and_whole_days() {
        let last_friday = event(
            "UID:1\r\nDTSTART;VALUE=DATE:20261030\r\nRRULE:FREQ=MONTHLY;BYDAY=-1FR;UNTIL=20261231\r\n",
        );
        assert_eq!(
            starts(&feed(&last_friday), "2026-11-01", "2027-01-31"),
            ["2026-11-27", "2026-12-25"]
        );
        let birthday = event("UID:2\r\nDTSTART;VALUE=DATE:19900310\r\nRRULE:FREQ=YEARLY\r\n");
        assert_eq!(
            starts(&feed(&birthday), "2027-03-01", "2027-03-31"),
            ["2027-03-10"]
        );
        let cancelled = event("UID:3\r\nDTSTART:20261224T100000Z\r\nSTATUS:CANCELLED\r\n");
        assert!(starts(&feed(&cancelled), "2026-12-24", "2026-12-24").is_empty());
    }
}
