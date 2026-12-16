//! Nudges and who's on (design handover §8.7 and 5.23).
//!
//! - **Feed-gap nudge:** once, when the time since the last feed started passes the gap the parents chose (never a
//!   gap the app picks), to whoever is on (or both).
//! - **Quiet hours** hold nudges until they end; Need a hand? and running timers come through.
//! - **Night shifts:** who's on at a moment, with "Swap tonight".

use jiff::civil::Date;
use jiff::tz::TimeZone;

use crate::model::NightPlan;
use crate::time::{at_minute, date_of, minute_of_day};

/// Quiet hours: from and until, in minutes since midnight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quiet {
    /// From.
    pub from: i32,
    /// Until.
    pub until: i32,
}

impl Quiet {
    /// Whether minute `t` of the day is inside quiet hours.
    pub fn contains(&self, t: i32) -> bool {
        if self.from == self.until {
            false
        } else if self.from < self.until {
            t >= self.from && t < self.until
        } else {
            t >= self.from || t < self.until
        }
    }

    /// When quiet hours that hold `now` end (the next `until` after it).
    pub fn ends_after(&self, now: i64, tz: &TimeZone) -> i64 {
        let today = date_of(now, tz);
        let end = at_minute(today, self.until, tz);
        if end > now {
            end
        } else {
            at_minute(today.tomorrow().unwrap_or(today), self.until, tz)
        }
    }
}

/// What a nudge (or reminder) should do now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum When {
    /// Not yet (or never: the gap is off, or it was already sent for this feed).
    No,
    /// Show it now.
    Now,
    /// Due, but quiet hours hold it until this moment.
    Hold(i64),
}

/// The feed-gap nudge at `now`: `last_feed` is when the last feed started, `gap_min` the chosen gap (none: off),
/// `sent_for` the start of the feed a nudge was already sent for.
pub fn feed_gap(
    last_feed: Option<i64>,
    gap_min: Option<i64>,
    sent_for: Option<i64>,
    now: i64,
    quiet: Option<Quiet>,
    tz: &TimeZone,
) -> When {
    let (Some(last), Some(gap)) = (last_feed, gap_min) else {
        return When::No;
    };
    if sent_for == Some(last) || now < last + gap * crate::MINUTE {
        return When::No;
    }
    hold_for_quiet(now, quiet, tz)
}

/// When the feed-gap nudge for `last_feed` comes due (for setting its exact alarm).
pub fn feed_gap_due(last_feed: i64, gap_min: i64) -> i64 {
    last_feed + gap_min * crate::MINUTE
}

/// A nudge due now: shown now, or held until quiet hours end.
pub fn hold_for_quiet(now: i64, quiet: Option<Quiet>, tz: &TimeZone) -> When {
    match quiet {
        Some(q) if q.contains(minute_of_day(now, tz)) => When::Hold(q.ends_after(now, tz)),
        _ => When::Now,
    }
}

/// The feed-gap choices: 1h 30m to 6h, in 15-minute steps (in minutes).
pub fn gap_choices() -> Vec<i64> {
    (90..=360).step_by(15).collect()
}

/// Who's on at `now` under `plan`: the person whose shift holds this moment, with Swap tonight swapping the first
/// two shifts for the night that started on the swap date. None outside every shift, or on a night it doesn't run.
pub fn on_now(plan: &NightPlan, now: i64, tz: &TimeZone) -> Option<String> {
    let t = minute_of_day(now, tz);
    let today = date_of(now, tz);
    for s in &plan.shifts {
        let overnight = s.until <= s.from;
        let inside = if overnight {
            t >= s.from || t < s.until
        } else {
            t >= s.from && t < s.until
        };
        if !inside {
            continue;
        }
        // the night it belongs to: the evening it started (the small hours and the morning belong to last night)
        let night: Date = if t < 12 * 60 {
            today.yesterday().unwrap_or(today)
        } else {
            today
        };
        if !runs_on(plan, night) {
            continue;
        }
        let swapped = plan.swap.as_deref() == Some(night.to_string().as_str());
        if swapped && plan.shifts.len() >= 2 {
            let (a, b) = (plan.shifts.first()?, plan.shifts.get(1)?);
            if s.person_id == a.person_id {
                return Some(b.person_id.clone());
            }
            if s.person_id == b.person_id {
                return Some(a.person_id.clone());
            }
        }
        return Some(s.person_id.clone());
    }
    None
}

fn runs_on(plan: &NightPlan, night: Date) -> bool {
    if plan.days.is_empty() {
        return true;
    }
    let wd = night.weekday().to_monday_zero_offset() as u8;
    plan.days.contains(&wd)
}

/// Who a family note goes to: with night shifts set and "Only when I'm on", only whoever is on (if anyone);
/// otherwise everyone but the person who did it.
pub fn note_goes_to(
    people: &[String],
    from: &str,
    on: Option<&str>,
    only_when_on: bool,
) -> Vec<String> {
    match (only_when_on, on) {
        (true, Some(p)) if p != from => vec![p.to_string()],
        (true, Some(_)) => Vec::new(),
        _ => people.iter().filter(|p| *p != from).cloned().collect(),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::model::Shift;
    const M: i64 = 60_000;

    fn tz() -> TimeZone {
        TimeZone::get("Australia/Sydney").unwrap()
    }
    fn at(day: i8, min: i32) -> i64 {
        at_minute(Date::new(2026, 12, day).unwrap(), min, &tz())
    }

    #[test]
    fn the_feed_gap_nudge_comes_once_and_waits_for_quiet_hours() {
        let z = tz();
        let last = at(16, 60);
        assert_eq!(
            feed_gap(Some(last), None, None, at(16, 600), None, &z),
            When::No,
            "off by default"
        );
        assert_eq!(
            feed_gap(Some(last), Some(180), None, at(16, 200), None, &z),
            When::No
        );
        assert_eq!(
            feed_gap(Some(last), Some(180), None, at(16, 240), None, &z),
            When::Now
        );
        assert_eq!(
            feed_gap(Some(last), Some(180), Some(last), at(16, 300), None, &z),
            When::No,
            "once"
        );
        let q = Quiet {
            from: 22 * 60,
            until: 6 * 60,
        };
        let late = at(16, 23 * 60);
        assert_eq!(
            feed_gap(Some(at(16, 19 * 60)), Some(180), None, late, Some(q), &z),
            When::Hold(at(17, 360))
        );
        assert_eq!(feed_gap_due(last, 90), last + 90 * M);
        assert_eq!(gap_choices().first(), Some(&90));
        assert_eq!(gap_choices().last(), Some(&360));
    }

    #[test]
    fn whos_on_with_overnight_shifts_and_a_swap() {
        let z = tz();
        let mut plan = NightPlan {
            shifts: vec![
                Shift {
                    person_id: "declan".into(),
                    from: 19 * 60,
                    until: 3 * 60,
                },
                Shift {
                    person_id: "sarah".into(),
                    from: 3 * 60,
                    until: 7 * 60,
                },
            ],
            ..NightPlan::default()
        };
        assert_eq!(
            on_now(&plan, at(16, 22 * 60), &z).as_deref(),
            Some("declan")
        );
        assert_eq!(on_now(&plan, at(17, 60), &z).as_deref(), Some("declan"));
        assert_eq!(on_now(&plan, at(17, 4 * 60), &z).as_deref(), Some("sarah"));
        assert_eq!(on_now(&plan, at(17, 12 * 60), &z), None);
        // swap the night of the 16th: Sarah first, then Declan
        plan.swap = Some("2026-12-16".into());
        assert_eq!(on_now(&plan, at(16, 22 * 60), &z).as_deref(), Some("sarah"));
        assert_eq!(on_now(&plan, at(17, 60), &z).as_deref(), Some("sarah"));
        // the 17th's morning shift (3am to 7am) is still the night of the 16th: swapped
        assert_eq!(on_now(&plan, at(17, 4 * 60), &z).as_deref(), Some("declan"));
        assert_eq!(on_now(&plan, at(18, 4 * 60), &z).as_deref(), Some("sarah"));
        // only some nights: 16 Dec 2026 is a Wednesday (2)
        plan.swap = None;
        plan.days = vec![0];
        assert_eq!(on_now(&plan, at(16, 22 * 60), &z), None);
    }

    #[test]
    fn family_notes_go_to_whoever_is_on() {
        let people = vec!["declan".to_string(), "sarah".to_string(), "nan".to_string()];
        assert_eq!(
            note_goes_to(&people, "declan", Some("sarah"), true),
            vec!["sarah"]
        );
        assert!(note_goes_to(&people, "declan", Some("declan"), true).is_empty());
        assert_eq!(
            note_goes_to(&people, "declan", None, true),
            vec!["sarah", "nan"]
        );
        assert_eq!(
            note_goes_to(&people, "declan", Some("sarah"), false),
            vec!["sarah", "nan"]
        );
    }
}
