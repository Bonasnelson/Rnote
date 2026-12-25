//! Reminders: Windows notifications scheduled for the dates of open tasks, so
//! that they show with RNotes closed. A change replaces the whole schedule.

use std::{
    fs,
    path::PathBuf,
    sync::{Mutex, PoisonError},
    time::{SystemTime, UNIX_EPOCH},
};

use rnotes_engine::contract::*;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use windows::{
    Data::Xml::Dom::XmlDocument,
    Foundation::DateTime,
    UI::Notifications::{
        NotificationSetting, ScheduledToastNotification, ToastNotificationManager, ToastNotifier,
    },
};

use super::{Shared, lock};

const FILE: &str = "reminders.json";
// shortcut: only the soonest are scheduled; the rest follow as these pass.
const MOST: usize = 100;

#[derive(Serialize, Deserialize)]
struct Choice {
    on: bool,
    /// `HH:MM`, local.
    time: String,
}

impl Default for Choice {
    fn default() -> Self {
        Choice {
            on: false,
            time: "09:00".into(),
        }
    }
}

/// One notification. Times are Windows ticks: 100 ns since 1601, UTC.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Due {
    at: i64,
    text: String,
    detail: String,
}

/// The schedule given to Windows last, held while it is replaced.
static LAST: Mutex<Option<Vec<Due>>> = Mutex::new(None);

fn clock(time: &str) -> Option<(u16, u16)> {
    let (hour, minute) = time.split_once(':')?;
    let part = |text: &str, under: u16| {
        (text.len() == 2 && text.bytes().all(|b| b.is_ascii_digit()))
            .then(|| text.parse().ok().filter(|n| *n < under))
            .flatten()
    };
    Some((part(hour, 24)?, part(minute, 60)?))
}

/// What to show for `tasks` after `now`, soonest first. `at` says when a day's
/// reminder is.
fn plan(tasks: &[Task], now: i64, at: impl Fn(&str) -> Option<i64>) -> Vec<Due> {
    let mut found = Vec::new();
    for task in tasks.iter().filter(|task| !task.done) {
        let scheduled = task
            .scheduled
            .as_ref()
            .filter(|day| task.due.as_ref() != Some(day));
        let name = task.path.rsplit('/').next().unwrap_or(&task.path);
        let name = name.strip_suffix(".md").unwrap_or(name);
        for (day, label) in [
            (scheduled, "Planned today"),
            (task.due.as_ref(), "Due today"),
        ] {
            if let Some(at) = day.and_then(|day| at(day)).filter(|at| *at > now) {
                found.push(Due {
                    at,
                    text: task.text.clone(),
                    detail: format!("{label} · {name}"),
                });
            }
        }
    }
    found.sort_by(|a, b| (a.at, &a.text).cmp(&(b.at, &b.text)));
    found.truncate(MOST);
    found
}

/// `day` at this hour of this PC's time.
fn local(day: &str, hour: u16, minute: u16) -> Option<i64> {
    use windows_sys::Win32::{
        Foundation::{FILETIME, SYSTEMTIME},
        System::Time::{SystemTimeToFileTime, TzSpecificLocalTimeToSystemTime},
    };
    let part = |range: std::ops::Range<usize>| day.get(range)?.parse::<u16>().ok();
    let local = SYSTEMTIME {
        wYear: part(0..4)?,
        wMonth: part(5..7)?,
        wDayOfWeek: 0,
        wDay: part(8..10)?,
        wHour: hour,
        wMinute: minute,
        wSecond: 0,
        wMilliseconds: 0,
    };
    let mut universal = local;
    let mut ticks = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    // SAFETY: every pointer is to a value of this frame; no zone means this PC's.
    let done = unsafe {
        TzSpecificLocalTimeToSystemTime(std::ptr::null(), &local, &mut universal) != 0
            && SystemTimeToFileTime(&universal, &mut ticks) != 0
    };
    done.then(|| (i64::from(ticks.dwHighDateTime) << 32) | i64::from(ticks.dwLowDateTime))
}

fn now() -> i64 {
    let unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs() as i64);
    (unix + 11_644_473_600) * 10_000_000
}

/// Note text is not trusted: it must not become part of the markup.
fn escaped(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars().take(300) {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            // Not allowed in XML: Windows would refuse the whole notification.
            c if c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}') => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// Test runs schedule apart from the installed app.
fn app_id() -> &'static str {
    if cfg!(debug_assertions) {
        "local.rnotes.app.test"
    } else {
        "local.rnotes.app"
    }
}

fn notifier(id: &str) -> windows::core::Result<ToastNotifier> {
    ToastNotificationManager::CreateToastNotifierWithId(&id.into())
}

fn replace(id: &str, plan: &[Due]) -> windows::core::Result<()> {
    let notifier = notifier(id)?;
    for old in notifier.GetScheduledToastNotifications()? {
        notifier.RemoveFromSchedule(&old)?;
    }
    for due in plan {
        let content = XmlDocument::new()?;
        let markup = format!(
            "<toast><visual><binding template=\"ToastGeneric\"><text>{}</text><text>{}</text></binding></visual></toast>",
            escaped(&due.text),
            escaped(&due.detail),
        );
        content.LoadXml(&markup.into())?;
        notifier.AddToSchedule(
            &ScheduledToastNotification::CreateScheduledToastNotification(
                &content,
                DateTime {
                    universal_time: due.at,
                },
            )?,
        )?;
    }
    Ok(())
}

/// Windows may hold notifications back without saying so when one is scheduled.
fn turned_off() -> bool {
    notifier(app_id())
        .and_then(|notifier| notifier.Setting())
        .is_ok_and(|setting| setting != NotificationSetting::Enabled)
}

fn file(app: &AppHandle) -> Option<PathBuf> {
    let data = app.path().local_data_dir().ok()?;
    Some(crate::data_dir(std::env::var_os("RNOTES_DATA_DIR"), data).join(FILE))
}

fn choice(app: &AppHandle) -> Choice {
    file(app)
        .and_then(|path| fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

pub fn choose(app: &AppHandle, on: bool, time: &str) -> Result<(), EngineError> {
    let other = |message: String| EngineError::Other { message };
    if clock(time).is_none() {
        return Err(other(
            "Give the time as hours and minutes, such as 09:00.".into(),
        ));
    }
    let path = file(app).ok_or_else(|| other("There is no data folder.".into()))?;
    let choice = Choice {
        on,
        time: time.into(),
    };
    let text = serde_json::to_string(&choice).map_err(|error| other(error.to_string()))?;
    path.parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(&path, text))
        .map_err(|error| other(format!("The setting was not saved: {error}")))
}

/// Makes the Windows schedule follow the tasks of the open folder.
pub fn sync(app: &AppHandle, engine: &Shared) -> Reminders {
    let choice = choice(app);
    let mut last = LAST.lock().unwrap_or_else(PoisonError::into_inner);
    let mut answer = Reminders {
        on: choice.on,
        time: choice.time.clone(),
        scheduled: 0,
        problem: None,
    };
    let wanted = match (choice.on, clock(&choice.time)) {
        (true, Some((hour, minute))) => match lock(engine).tasks() {
            Ok(Counted::Ready { value }) => plan(&value, now(), |day| local(day, hour, minute)),
            // No folder yet, or still counting: the schedule stays as it is.
            _ => return answer,
        },
        _ => Vec::new(),
    };
    if last.as_ref() != Some(&wanted) {
        match replace(app_id(), &wanted) {
            Ok(()) => *last = Some(wanted.clone()),
            Err(error) => {
                *last = None;
                if choice.on {
                    eprintln!("reminders were not scheduled: {error}");
                    answer.problem = Some(
                        "Windows did not accept the reminders. They work in the installed app."
                            .into(),
                    );
                }
                return answer;
            }
        }
    }
    answer.scheduled = wanted.len() as u32;
    if choice.on && turned_off() {
        answer.problem = Some(
            "Windows notifications are turned off, so no reminder will show. \
             Turn them on in Windows Settings, under System, Notifications."
                .into(),
        );
    }
    answer
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(text: &str, done: bool, due: Option<&str>, scheduled: Option<&str>) -> Task {
        Task {
            path: "Work/Plan.md".into(),
            line: 1,
            raw: String::new(),
            done,
            text: text.into(),
            due: due.map(Into::into),
            scheduled: scheduled.map(Into::into),
            done_on: None,
            priority: Priority::Normal,
            repeat: None,
            waiting: Vec::new(),
        }
    }

    #[test]
    fn only_open_tasks_with_a_day_to_come_are_planned() {
        let tasks = [
            task("later", false, Some("2026-01-09"), None),
            task("done", true, Some("2026-01-09"), None),
            task("past", false, Some("2026-01-01"), None),
            task("undated", false, None, None),
            task("both", false, Some("2026-01-08"), Some("2026-01-07")),
            task("same day", false, Some("2026-01-06"), Some("2026-01-06")),
        ];
        let day = |day: &str| day[8..].parse().ok();
        let found: Vec<_> = plan(&tasks, 5, day)
            .into_iter()
            .map(|due| (due.at, due.text, due.detail))
            .collect();
        let want = |at, text: &str, label: &str| (at, text.to_owned(), format!("{label} · Plan"));
        assert_eq!(
            found,
            [
                want(6, "same day", "Due today"),
                want(7, "both", "Planned today"),
                want(8, "both", "Due today"),
                want(9, "later", "Due today"),
            ]
        );
    }

    #[test]
    fn the_time_and_the_day_must_be_real() {
        assert_eq!(clock("09:05"), Some((9, 5)));
        for wrong in ["9:05", "24:00", "09:60", "09", "+9:00", ""] {
            assert_eq!(clock(wrong), None, "{wrong}");
        }
        let hour = 36_000_000_000;
        let nine = local("2026-06-15", 9, 0).unwrap();
        assert_eq!(local("2026-06-15", 10, 0), Some(nine + hour));
        assert_eq!(local("not a day", 9, 0), None);
    }

    #[test]
    fn note_text_cannot_add_markup() {
        assert_eq!(escaped("a <b> & \u{1}c"), "a &lt;b&gt; &amp;  c");
    }

    /// Schedules in Windows itself, far ahead, under the test id, then removes.
    #[test]
    #[ignore = "changes this PC's notification schedule"]
    fn windows_takes_the_schedule_and_gives_it_back() {
        let id = "local.rnotes.app.test";
        let due = Due {
            at: local("2099-01-01", 9, 0).unwrap(),
            text: "RNotes test <&>\u{ffff}".into(),
            detail: "Safe to dismiss".into(),
        };
        let held = || {
            notifier(id)
                .unwrap()
                .GetScheduledToastNotifications()
                .unwrap()
                .Size()
                .unwrap()
        };
        replace(id, &[due.clone(), due]).unwrap();
        assert_eq!(held(), 2);
        replace(id, &[]).unwrap();
        assert_eq!(held(), 0);
    }
}
