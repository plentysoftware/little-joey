//! Local time in the phone's zone: the start of a day, the time of day in minutes, and the words for a time and a
//! length of time ("3:02am", "2h 14m"). The zone is handed in, so tests pick theirs.

use jiff::civil::{Date, Time};
use jiff::tz::TimeZone;
use jiff::Timestamp;

/// The moment `ms` in `tz`, or 1970 for a moment out of range (never a crash).
pub fn zoned(ms: i64, tz: &TimeZone) -> jiff::Zoned {
    Timestamp::from_millisecond(ms)
        .unwrap_or(Timestamp::UNIX_EPOCH)
        .to_zoned(tz.clone())
}

/// The calendar day `ms` falls on in `tz`.
pub fn date_of(ms: i64, tz: &TimeZone) -> Date {
    zoned(ms, tz).date()
}

/// The first moment of `date` in `tz` (midnight, or the first moment after a daylight-saving gap).
pub fn start_of(date: Date, tz: &TimeZone) -> i64 {
    date.to_zoned(tz.clone())
        .map(|z| z.timestamp().as_millisecond())
        .unwrap_or(0)
}

/// The day's bounds `[start, end)` in `tz` (23 or 25 hours on a daylight-saving day).
pub fn day_bounds(date: Date, tz: &TimeZone) -> (i64, i64) {
    let next = date.tomorrow().unwrap_or(date);
    (start_of(date, tz), start_of(next, tz))
}

/// Minutes since midnight at `ms` in `tz` (0 to 1439).
pub fn minute_of_day(ms: i64, tz: &TimeZone) -> i32 {
    let z = zoned(ms, tz);
    i32::from(z.hour()) * 60 + i32::from(z.minute())
}

/// The moment of `minute` (since midnight) on `date` in `tz`.
pub fn at_minute(date: Date, minute: i32, tz: &TimeZone) -> i64 {
    let m = minute.clamp(0, 1439);
    let t = Time::new((m / 60) as i8, (m % 60) as i8, 0, 0).unwrap_or(Time::midnight());
    date.to_datetime(t)
        .to_zoned(tz.clone())
        .map(|z| z.timestamp().as_millisecond())
        .unwrap_or(0)
}

/// "3:02am", "12:00pm": the family's 12-hour clock (Format's 24-hour choice gives "03:02").
pub fn clock(ms: i64, tz: &TimeZone, twenty_four: bool) -> String {
    let z = zoned(ms, tz);
    clock_of(
        i32::from(z.hour()) * 60 + i32::from(z.minute()),
        twenty_four,
    )
}

/// The words for a time of day given in minutes since midnight.
pub fn clock_of(minute: i32, twenty_four: bool) -> String {
    let m = minute.rem_euclid(1440);
    let (h, mm) = (m / 60, m % 60);
    if twenty_four {
        return format!("{h:02}:{mm:02}");
    }
    let (h12, half) = match h {
        0 => (12, "am"),
        1..=11 => (h, "am"),
        12 => (12, "pm"),
        _ => (h - 12, "pm"),
    };
    format!("{h12}:{mm:02}{half}")
}

/// A length of time in words: "42m", "2h 14m", "13h", "0m" (rounded down to the minute).
pub fn span(ms: i64) -> String {
    let mins = (ms.max(0)) / 60_000;
    let (h, m) = (mins / 60, mins % 60);
    match (h, m) {
        (0, m) => format!("{m}m"),
        (h, 0) => format!("{h}h"),
        (h, m) => format!("{h}h {m}m"),
    }
}

/// A running timer's face: "08:42" under an hour, "1:08:42" past it.
pub fn stopwatch(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    let (h, m, s) = (s / 3600, (s / 60) % 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

/// "2h 14m ago", or "Just now" under a minute.
pub fn ago(then: i64, now: i64) -> String {
    let d = now - then;
    if d < 60_000 {
        crate::words::w("lj_just_now")
    } else {
        crate::words::fill("lj_ago", &[&span(d)])
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn syd() -> TimeZone {
        TimeZone::get("Australia/Sydney").unwrap()
    }

    #[test]
    fn clocks_and_spans() {
        assert_eq!(clock_of(0, false), "12:00am");
        assert_eq!(clock_of(182, false), "3:02am");
        assert_eq!(clock_of(720, false), "12:00pm");
        assert_eq!(clock_of(1140, false), "7:00pm");
        assert_eq!(clock_of(182, true), "03:02");
        assert_eq!(span(42 * 60_000 + 59_000), "42m");
        assert_eq!(span(134 * 60_000), "2h 14m");
        assert_eq!(span(13 * 3_600_000), "13h");
        assert_eq!(stopwatch(8 * 60_000 + 42_000), "08:42");
        assert_eq!(stopwatch(3_600_000 + 8 * 60_000 + 42_000), "1:08:42");
    }

    #[test]
    fn days_in_sydney_including_daylight_saving() {
        let tz = syd();
        // 5 October 2025: clocks go forward at 2am, so the day is 23 hours
        let d = Date::new(2025, 10, 5).unwrap();
        let (a, b) = day_bounds(d, &tz);
        assert_eq!(b - a, 23 * 3_600_000);
        let three = at_minute(Date::new(2026, 12, 16).unwrap(), 182, &tz);
        assert_eq!(minute_of_day(three, &tz), 182);
        assert_eq!(clock(three, &tz, false), "3:02am");
    }
}
