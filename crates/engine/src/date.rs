//! Calendar days as numbers, for `YYYY-MM-DD` values.

/// Days since 1970-01-01, if `value` is a day the calendar has.
pub(crate) fn days(value: &str) -> Option<i64> {
    let shaped = value.len() == 10
        && (value.bytes().enumerate()).all(|(at, byte)| match at {
            4 | 7 => byte == b'-',
            _ => byte.is_ascii_digit(),
        });
    if !shaped {
        return None;
    }
    let part = |from: usize, to: usize| value[from..to].parse::<i64>().ok();
    let (year, month, day) = (part(0, 4)?, part(5, 7)?, part(8, 10)?);
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let length = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => 28 + i64::from(leap),
        _ => return None,
    };
    if !(1..=length).contains(&day) {
        return None;
    }
    // Howard Hinnant's days-from-civil: years start in March.
    let year = year - i64::from(month <= 2);
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let day_of_era = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    Some(era * 146_097 + day_of_era - 719_468)
}

/// The day that many days after 1970-01-01, within the years 0 to 9999.
pub(crate) fn written(days: i64) -> Option<String> {
    let (year, month, day) = civil(days)?;
    (0..=9999)
        .contains(&year)
        .then(|| format!("{year:04}-{month:02}-{day:02}"))
}

/// Year, month and day of the day that many days after 1970-01-01.
pub(crate) fn civil(days: i64) -> Option<(i64, i64, i64)> {
    let shifted = days.checked_add(719_468)?;
    let era = shifted.div_euclid(146_097);
    let of_era = shifted - era * 146_097;
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let march = (5 * of_year + 2) / 153;
    let day = of_year - (153 * march + 2) / 5 + 1;
    let month = if march < 10 { march + 3 } else { march - 9 };
    Some((year_of_era + era * 400 + i64::from(month <= 2), month, day))
}

/// `value` as a day, with `today`, `today+N` and `today-N` worked out.
pub(crate) fn resolve(value: &str, today: &str) -> Option<String> {
    let Some(rest) = value.strip_prefix("today") else {
        return days(value).map(|_| value.to_owned());
    };
    let shift: i64 = match rest.as_bytes().first() {
        None => 0,
        Some(b'+' | b'-') => rest.parse().ok()?,
        Some(_) => return None,
    };
    written(days(today)?.checked_add(shift)?)
}

#[cfg(test)]
mod tests {
    use super::{days, resolve, written};

    #[test]
    fn days_round_trip_and_bad_days_are_refused() {
        assert_eq!(days("1970-01-01"), Some(0));
        assert_eq!(
            days("2026-03-01")
                .map(|d| d - 1)
                .and_then(written)
                .as_deref(),
            Some("2026-02-28")
        );
        assert_eq!(
            days("2024-03-01")
                .map(|d| d - 1)
                .and_then(written)
                .as_deref(),
            Some("2024-02-29")
        );
        for bad in ["2026-02-29", "2026-13-01", "2026-1-1", "", "today"] {
            assert_eq!(days(bad), None, "{bad}");
        }
    }

    #[test]
    fn today_shifts_by_days() {
        let today = "2026-12-31";
        assert_eq!(resolve("today", today).as_deref(), Some(today));
        assert_eq!(resolve("today+1", today).as_deref(), Some("2027-01-01"));
        assert_eq!(resolve("today-31", today).as_deref(), Some("2026-11-30"));
        assert_eq!(resolve("2000-01-01", today).as_deref(), Some("2000-01-01"));
        for bad in ["today1", "today+", "today+999999999999", "soon"] {
            assert_eq!(resolve(bad, today), None, "{bad}");
        }
    }
}
