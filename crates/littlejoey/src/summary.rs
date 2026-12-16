//! Last 24 hours (design handover 5.20: "Read this out if you call Healthdirect, the nurse or a GP") and "Usually
//! feeds about now" on Trends (labelled "From your own records. Not advice."). Records only, never advice; only
//! switched-on trackers.

use jiff::tz::TimeZone;

use crate::model::{Entry, EntryType, Side};
use crate::settings::Trackers;
use crate::time::minute_of_day;
use crate::{DAY, MINUTE};

/// What the last 24 hours held, for one child.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Last24 {
    /// Breastfeeds and bottles.
    pub feeds: u32,
    /// When the last feed started, and the side it ended on (breastfeeds).
    pub last_feed: Option<(i64, Option<Side>)>,
    /// Bottle milk and top-ups (mL).
    pub bottle_ml: i64,
    /// Wet nappies.
    pub wet: u32,
    /// Dirty nappies.
    pub dirty: u32,
    /// When the last wet one was.
    pub last_wet: Option<i64>,
    /// The highest temperature: tenths of a degree, when, how it was taken.
    pub highest: Option<(i64, i64, Option<String>)>,
    /// Medicines logged: name, when, by whom (newest first).
    pub medicines: Vec<(String, i64, String)>,
    /// Sleep inside the 24 hours (ms).
    pub sleep_ms: i64,
    /// The longest sleep (ms).
    pub longest_ms: i64,
}

/// The 24 hours before `now` for `child`.
pub fn last_24(entries: &[Entry], child: &str, now: i64, on: &Trackers) -> Last24 {
    let since = now - DAY;
    let mut s = Last24::default();
    let mut mine: Vec<&Entry> = entries.iter().filter(|e| e.child_id == child).collect();
    mine.sort_by_key(|e| e.start);
    for e in mine {
        let inside = e.start >= since && e.start <= now;
        match e.kind {
            EntryType::Breast | EntryType::Bottle if inside => {
                if (e.kind == EntryType::Breast && !on.breast)
                    || (e.kind == EntryType::Bottle && !on.bottle)
                {
                    continue;
                }
                s.feeds += 1;
                s.bottle_ml += e.milk_ml();
                s.last_feed = Some((e.start, e.last_side()));
            }
            EntryType::Nappy if inside && on.nappy => {
                if e.is_wet() {
                    s.wet += 1;
                    s.last_wet = Some(e.start);
                }
                s.dirty += u32::from(e.is_dirty());
            }
            EntryType::Temperature if inside && on.meds => {
                if let Some(t) = e.tenths_c {
                    if s.highest.as_ref().is_none_or(|(h, _, _)| t >= *h) {
                        s.highest = Some((t, e.start, e.method.clone()));
                    }
                }
            }
            EntryType::Medicine if inside && on.meds => {
                s.medicines.insert(
                    0,
                    (
                        e.name.clone().unwrap_or_default(),
                        e.start,
                        e.by_name.clone(),
                    ),
                );
            }
            EntryType::Sleep if on.sleep => {
                if let Some(end) = e.end {
                    let (a, b) = (e.start.max(since), end.min(now));
                    if b > a {
                        s.sleep_ms += b - a;
                        s.longest_ms = s.longest_ms.max(e.length());
                    }
                }
            }
            _ => {}
        }
    }
    s
}

/// "Usually feeds about now": over the 7 days before today, feeds started within 30 minutes of this time of day on
/// at least 3 different days. Gives the typical minute of day, or none.
pub fn usually_feeds_now(entries: &[Entry], child: &str, now: i64, tz: &TimeZone) -> Option<i32> {
    let t = minute_of_day(now, tz);
    let near = |m: i32| {
        let d = (m - t).rem_euclid(1440);
        d.min(1440 - d) <= 30
    };
    let mut days: Vec<i64> = Vec::new();
    let mut mins: Vec<i32> = Vec::new();
    for e in entries.iter().filter(|e| {
        e.child_id == child
            && e.kind.is_feed()
            && e.start < now - 60 * MINUTE
            && e.start >= now - 7 * DAY
    }) {
        let m = minute_of_day(e.start, tz);
        if near(m) {
            let day = crate::time::date_of(e.start, tz);
            let key = i64::from(day.year()) * 1000 + i64::from(day.day_of_year());
            if !days.contains(&key) {
                days.push(key);
            }
            mins.push(m);
        }
    }
    if days.len() < 3 {
        return None;
    }
    mins.sort_unstable();
    mins.get(mins.len() / 2).copied()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::model::{Segment, Wet};
    use crate::HOUR;

    #[test]
    fn last_24_hours() {
        let now = 30 * HOUR;
        let mut f = Entry::new("bub", EntryType::Breast, now - 2 * HOUR, "s");
        f.end = Some(now - HOUR);
        f.segments = vec![Segment {
            side: Side::Left,
            start: now - 2 * HOUR,
            end: Some(now - HOUR),
        }];
        let mut b = Entry::new("bub", EntryType::Bottle, now - 5 * HOUR, "s");
        b.ml = Some(120);
        let old = Entry::new("bub", EntryType::Bottle, now - 25 * HOUR, "s");
        let mut n = Entry::new("bub", EntryType::Nappy, now - 3 * HOUR, "s");
        n.wet = Some(Wet::Bit);
        let mut t1 = Entry::new("bub", EntryType::Temperature, now - 4 * HOUR, "s");
        t1.tenths_c = Some(379);
        t1.method = Some("arm".into());
        let mut t2 = Entry::new("bub", EntryType::Temperature, now - 2 * HOUR, "s");
        t2.tenths_c = Some(372);
        let mut m = Entry::new("bub", EntryType::Medicine, now - 6 * HOUR, "s");
        m.name = Some("Paracetamol (infant)".into());
        m.by_name = "Emily".into();
        let mut sl = Entry::new("bub", EntryType::Sleep, now - 26 * HOUR, "s");
        sl.end = Some(now - 20 * HOUR);
        let all = vec![f, b, old, n, t1, t2, m, sl];
        let s = last_24(&all, "bub", now, &Trackers::default());
        assert_eq!(s.feeds, 2);
        assert_eq!(s.bottle_ml, 120);
        assert_eq!(s.last_feed, Some((now - 2 * HOUR, Some(Side::Left))));
        assert_eq!((s.wet, s.dirty, s.last_wet), (1, 0, Some(now - 3 * HOUR)));
        assert_eq!(s.highest, Some((379, now - 4 * HOUR, Some("arm".into()))));
        assert_eq!(
            s.medicines,
            vec![(
                "Paracetamol (infant)".to_string(),
                now - 6 * HOUR,
                "Emily".to_string()
            )]
        );
        assert_eq!(s.sleep_ms, 4 * HOUR, "only the part inside the 24 hours");
        assert_eq!(s.longest_ms, 6 * HOUR);
        let off = Trackers {
            meds: false,
            ..Trackers::default()
        };
        assert_eq!(last_24(&all, "bub", now, &off).highest, None);
    }

    #[test]
    fn usually_feeds_about_now_needs_three_days() {
        let tz = TimeZone::get("Australia/Sydney").unwrap();
        let d = |day: i8, min: i32| {
            crate::time::at_minute(jiff::civil::Date::new(2026, 12, day).unwrap(), min, &tz)
        };
        let now = d(16, 14 * 60);
        let feed = |t| Entry::new("bub", EntryType::Bottle, t, "s");
        let two = vec![feed(d(14, 14 * 60 + 10)), feed(d(15, 13 * 60 + 50))];
        assert_eq!(usually_feeds_now(&two, "bub", now, &tz), None);
        let mut three = two.clone();
        three.push(feed(d(13, 14 * 60 + 5)));
        assert_eq!(
            usually_feeds_now(&three, "bub", now, &tz),
            Some(14 * 60 + 5)
        );
    }
}
