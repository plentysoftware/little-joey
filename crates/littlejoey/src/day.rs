//! Days and totals (design handover §8.3), the next side (§8.2), nap or night, Awake for, and the "since last" lines
//! on Today's tiles. Days run midnight to midnight in the phone's zone; an entry counts on the day it started, and
//! Trends splits sleep at midnight. Only switched-on trackers count.

use jiff::civil::Date;
use jiff::tz::TimeZone;

use crate::model::{Entry, EntryType, Side};
use crate::settings::Trackers;
use crate::time::{day_bounds, minute_of_day};

/// The day's totals for Today's line ("Today: 7 feeds · 540 mL · 13h 20m sleep · 9 nappies").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Totals {
    /// Breastfeeds and bottles (a top-up is part of its feed).
    pub feeds: u32,
    /// Bottle milk and top-ups (mL).
    pub ml: i64,
    /// Sleep that started today (ms).
    pub sleep_ms: i64,
    /// Nappies.
    pub nappies: u32,
    /// Wet nappies.
    pub wet: u32,
    /// Dirty nappies.
    pub dirty: u32,
}

fn counts(e: &Entry, on: &Trackers) -> bool {
    match e.kind {
        EntryType::Breast => on.breast,
        EntryType::Bottle => on.bottle,
        EntryType::Pump => on.pump,
        EntryType::Sleep => on.sleep,
        EntryType::Nappy => on.nappy,
        _ => true,
    }
}

/// The totals for `child` on `date` in `tz`.
pub fn totals(entries: &[Entry], child: &str, date: Date, tz: &TimeZone, on: &Trackers) -> Totals {
    let (a, b) = day_bounds(date, tz);
    let mut t = Totals::default();
    for e in entries
        .iter()
        .filter(|e| e.child_id == child && e.start >= a && e.start < b && counts(e, on))
    {
        if e.kind.is_feed() {
            t.feeds += 1;
            t.ml += e.milk_ml();
        }
        if e.kind == EntryType::Sleep {
            t.sleep_ms += e.length();
        }
        if e.kind == EntryType::Nappy {
            t.nappies += 1;
            t.wet += u32::from(e.is_wet());
            t.dirty += u32::from(e.is_dirty());
        }
    }
    t
}

/// Sleep on `date` for Trends, split at midnight: a sleep from 11pm to 2am gives this day its hour and the next
/// day its two. Pauses are taken off in proportion.
pub fn sleep_split(entries: &[Entry], child: &str, date: Date, tz: &TimeZone) -> i64 {
    let (a, b) = day_bounds(date, tz);
    entries
        .iter()
        .filter(|e| e.child_id == child && e.kind == EntryType::Sleep)
        .filter_map(|e| {
            let end = e.end?;
            let (s, f) = (e.start.max(a), end.min(b));
            if f <= s || end <= e.start {
                return None;
            }
            let whole = (end - e.start) as f64;
            let part = (f - s) as f64;
            let pauses = e.pauses.unwrap_or(0) as f64 * part / whole;
            Some((part - pauses).max(0.0) as i64)
        })
        .sum()
}

/// The side the next breastfeed starts on: the side the last one ended on, swapped; Left if there's none.
pub fn next_side(entries: &[Entry], child: &str) -> Side {
    entries
        .iter()
        .filter(|e| e.child_id == child && e.kind == EntryType::Breast && !e.segments.is_empty())
        .max_by_key(|e| e.start)
        .and_then(Entry::last_side)
        .map(Side::other)
        .unwrap_or(Side::Left)
}

/// Nap or night, by the time a sleep started: night from `night_from` (minutes since midnight, 7pm by default) until
/// `morning` (5am by default).
pub fn sleep_kind(start: i64, tz: &TimeZone, night_from: i32, morning: i32) -> &'static str {
    let m = minute_of_day(start, tz);
    if m >= night_from || m < morning {
        "night"
    } else {
        "nap"
    }
}

/// The latest entry of any of `kinds` for `child` (by when it started).
pub fn last_of<'a>(entries: &'a [Entry], child: &str, kinds: &[EntryType]) -> Option<&'a Entry> {
    entries
        .iter()
        .filter(|e| e.child_id == child && kinds.contains(&e.kind))
        .max_by_key(|e| e.start)
}

/// Awake for: from the end of the last sleep to `now` (none while no sleep has ended).
pub fn awake_for(entries: &[Entry], child: &str, now: i64) -> Option<i64> {
    entries
        .iter()
        .filter(|e| e.child_id == child && e.kind == EntryType::Sleep)
        .filter_map(|e| e.end)
        .filter(|end| *end <= now)
        .max()
        .map(|end| now - end)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::model::{Segment, Wet};
    use crate::time::at_minute;
    const M: i64 = 60_000;

    fn tz() -> TimeZone {
        TimeZone::get("Australia/Sydney").unwrap()
    }
    fn d(day: i8) -> Date {
        Date::new(2026, 12, day).unwrap()
    }
    fn at(day: i8, min: i32) -> i64 {
        at_minute(d(day), min, &tz())
    }
    fn e(kind: EntryType, start: i64, mins: i64) -> Entry {
        let mut x = Entry::new("c1", kind, start, "p1");
        if mins > 0 {
            x.end = Some(start + mins * M);
        }
        x
    }

    #[test]
    fn totals_count_the_day_an_entry_started_and_only_switched_on_trackers() {
        let mut b = e(EntryType::Bottle, at(16, 60), 0);
        b.ml = Some(120);
        let mut br = e(EntryType::Breast, at(16, 180), 20);
        br.top_up_ml = Some(30);
        let mut n = e(EntryType::Nappy, at(16, 200), 0);
        n.wet = Some(Wet::Normal);
        n.dirty = Some(true);
        let late_sleep = e(EntryType::Sleep, at(16, 23 * 60), 180);
        let yesterday = e(EntryType::Bottle, at(15, 23 * 60 + 59), 0);
        let other_child = Entry::new("c2", EntryType::Nappy, at(16, 100), "p");
        let all = vec![b, br, n, late_sleep, yesterday, other_child];
        let on = Trackers::default();
        let t = totals(&all, "c1", d(16), &tz(), &on);
        assert_eq!(
            t,
            Totals {
                feeds: 2,
                ml: 150,
                sleep_ms: 180 * M,
                nappies: 1,
                wet: 1,
                dirty: 1
            }
        );
        let off = Trackers {
            bottle: false,
            ..Trackers::default()
        };
        assert_eq!(totals(&all, "c1", d(16), &tz(), &off).feeds, 1);
    }

    #[test]
    fn trends_split_sleep_at_midnight() {
        let s = e(EntryType::Sleep, at(16, 23 * 60), 180);
        let all = vec![s];
        assert_eq!(sleep_split(&all, "c1", d(16), &tz()), 60 * M);
        assert_eq!(sleep_split(&all, "c1", d(17), &tz()), 120 * M);
    }

    #[test]
    fn the_next_side_swaps_the_side_the_last_feed_ended_on() {
        assert_eq!(next_side(&[], "c1"), Side::Left);
        let mut f = e(EntryType::Breast, at(16, 180), 20);
        f.segments = vec![
            Segment {
                side: Side::Left,
                start: at(16, 180),
                end: Some(at(16, 190)),
            },
            Segment {
                side: Side::Right,
                start: at(16, 190),
                end: Some(at(16, 200)),
            },
        ];
        let mut older = e(EntryType::Breast, at(16, 60), 10);
        older.segments = vec![Segment {
            side: Side::Right,
            start: at(16, 60),
            end: Some(at(16, 70)),
        }];
        assert_eq!(next_side(&[older, f], "c1"), Side::Left);
    }

    #[test]
    fn nap_or_night_by_its_start() {
        let z = tz();
        assert_eq!(sleep_kind(at(16, 19 * 60), &z, 19 * 60, 5 * 60), "night");
        assert_eq!(sleep_kind(at(16, 2 * 60), &z, 19 * 60, 5 * 60), "night");
        assert_eq!(sleep_kind(at(16, 5 * 60), &z, 19 * 60, 5 * 60), "nap");
        assert_eq!(sleep_kind(at(16, 13 * 60), &z, 19 * 60, 5 * 60), "nap");
    }

    #[test]
    fn awake_for_counts_from_the_last_sleep_ending() {
        let s = e(EntryType::Sleep, at(16, 60), 120);
        assert_eq!(awake_for(&[s], "c1", at(16, 250)), Some(70 * M));
        assert_eq!(awake_for(&[], "c1", 0), None);
    }
}
