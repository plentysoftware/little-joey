//! Running timers (design handover §8.2). A timer keeps its start and paused spans, never a running count: the time
//! shown is `now − start − paused`, so it survives the app closing, a restart and a phone that slept. A breastfeed
//! also keeps each side's stretches: pausing closes the open one, carrying on opens a new one, switching closes one
//! side's and opens the other's. Either parent can pause, switch or stop a shared timer; the last change wins.
//!
//! ```
//! use littlejoey::model::{Side, TimerType};
//! use littlejoey::timer::{start, Action};
//! let mut t = start("c1", TimerType::Breast, Some(Side::Left), 0, "p1", "Sarah", "dev1");
//! t.apply(Action::Switch, 10 * 60_000, "dev1");
//! t.apply(Action::Pause, 15 * 60_000, "dev1");
//! assert_eq!(t.elapsed(60 * 60_000), 15 * 60_000);
//! let e = t.finish(15 * 60_000);
//! assert_eq!(e.side_totals(), (10 * 60_000, 5 * 60_000));
//! ```

use crate::model::{Entry, Segment, Side, Timer, TimerType};
use crate::HOUR;

/// What someone did to a running timer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Pause it.
    Pause,
    /// Carry on after a pause.
    Resume,
    /// Change side (breastfeed).
    Switch,
    /// Pause if running, carry on if paused (the notification's one button).
    Toggle,
}

/// A new running timer. A breastfeed starts on `side` (the next side, if the person didn't pick).
pub fn start(
    child_id: &str,
    kind: TimerType,
    side: Option<Side>,
    now: i64,
    by: &str,
    by_name: &str,
    device: &str,
) -> Timer {
    let side = if kind == TimerType::Breast {
        Some(side.unwrap_or(Side::Left))
    } else {
        None
    };
    Timer {
        id: String::new(),
        child_id: child_id.to_string(),
        kind,
        started_at: now,
        paused_at: None,
        paused_ms: 0,
        segments: side
            .map(|s| {
                vec![Segment {
                    side: s,
                    start: now,
                    end: None,
                }]
            })
            .unwrap_or_default(),
        side,
        started_by: by.to_string(),
        started_by_name: by_name.to_string(),
        group_id: None,
        tracker_id: None,
        changed_at: now,
        changed_on: device.to_string(),
        extra: Default::default(),
    }
}

impl Timer {
    /// Whether it's paused.
    pub fn is_paused(&self) -> bool {
        self.paused_at.is_some()
    }

    /// The time it has run, less its pauses, at `now`. A clock that went backwards never gives less than 0.
    pub fn elapsed(&self, now: i64) -> i64 {
        let until = self.paused_at.unwrap_or(now);
        (until - self.started_at - self.paused_ms).max(0)
    }

    /// The moment a count-up clock (the notification's) should count from, so it shows [`Timer::elapsed`].
    pub fn counts_from(&self, now: i64) -> i64 {
        now - self.elapsed(now)
    }

    /// Each side's time so far, (left, right).
    pub fn side_totals(&self, now: i64) -> (i64, i64) {
        let until = self.paused_at.unwrap_or(now);
        self.segments.iter().fold((0, 0), |(l, r), s| match s.side {
            Side::Left => (l + s.length(until), r),
            Side::Right => (l, r + s.length(until)),
        })
    }

    fn close_open(&mut self, at: i64) {
        for s in self.segments.iter_mut().filter(|s| s.end.is_none()) {
            s.end = Some(at.max(s.start));
        }
    }

    /// Does `action` at `now`, on `device`. Something that makes no sense now (pausing a paused timer, switching a
    /// sleep) changes nothing and returns false.
    pub fn apply(&mut self, action: Action, now: i64, device: &str) -> bool {
        let now = now.max(self.started_at);
        let done = match action {
            Action::Toggle if self.is_paused() => return self.apply(Action::Resume, now, device),
            Action::Toggle => return self.apply(Action::Pause, now, device),
            Action::Pause => {
                if self.is_paused() {
                    false
                } else {
                    self.paused_at = Some(now);
                    self.close_open(now);
                    true
                }
            }
            Action::Resume => match self.paused_at {
                None => false,
                Some(p) => {
                    self.paused_ms += (now - p).max(0);
                    self.paused_at = None;
                    if let Some(side) = self.side {
                        self.segments.push(Segment {
                            side,
                            start: now,
                            end: None,
                        });
                    }
                    true
                }
            },
            Action::Switch => match self.side {
                None => false,
                Some(side) => {
                    let new = side.other();
                    self.side = Some(new);
                    if !self.is_paused() {
                        self.close_open(now);
                        self.segments.push(Segment {
                            side: new,
                            start: now,
                            end: None,
                        });
                    }
                    true
                }
            },
        };
        if done {
            self.changed_at = now;
            self.changed_on = device.to_string();
        }
        done
    }

    /// Done (or Woke): the entry it becomes. It ends at `now`, or when it was paused if it's paused.
    pub fn finish(&self, now: i64) -> Entry {
        let end = self.paused_at.unwrap_or(now).max(self.started_at);
        let mut e = Entry::new(
            &self.child_id,
            self.kind.entry_type(),
            self.started_at,
            &self.started_by,
        );
        e.by_name = self.started_by_name.clone();
        e.end = Some(end);
        e.group_id = self.group_id.clone();
        e.tracker_id = self.tracker_id.clone();
        if self.paused_ms > 0 {
            e.pauses = Some(self.paused_ms);
        }
        e.segments = self
            .segments
            .iter()
            .map(|s| Segment {
                side: s.side,
                start: s.start,
                end: Some(s.end.unwrap_or(end)),
            })
            .filter(|s| s.end.unwrap_or(s.start) > s.start)
            .collect();
        e
    }

    /// "Still running?": a feed or pump over 4 hours, a sleep over 16. It never stops by itself.
    pub fn still_running(&self, now: i64) -> bool {
        let limit = match self.kind {
            TimerType::Sleep => 16 * HOUR,
            TimerType::Breast | TimerType::Pump => 4 * HOUR,
            _ => 4 * HOUR,
        };
        self.elapsed(now) > limit
    }

    /// Stop at… a time the person picks (after "Still running?"): the entry, ending at `at` (never before it started).
    pub fn finish_at(&self, at: i64) -> Entry {
        let mut t = self.clone();
        if let Some(p) = t.paused_at {
            if at < p {
                t.paused_at = Some(at.max(t.started_at));
            }
        }
        // stretches that ran past `at` end there
        for s in t.segments.iter_mut() {
            if s.start > at {
                s.end = Some(s.start);
            } else if s.end.is_none_or(|e| e > at) {
                s.end = Some(at);
            }
        }
        let mut e = t.finish(at);
        e.end = Some(at.max(t.started_at));
        e
    }
}

/// Two phones' versions of one timer: the one changed last wins (by time, then by device id, so every phone picks
/// the same one).
pub fn newer<'a>(a: &'a Timer, b: &'a Timer) -> &'a Timer {
    if (b.changed_at, &b.changed_on) > (a.changed_at, &a.changed_on) {
        b
    } else {
        a
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use crate::model::EntryType;
    const M: i64 = 60_000;

    fn feed() -> Timer {
        start(
            "c1",
            TimerType::Breast,
            Some(Side::Left),
            1000 * M,
            "p1",
            "Sarah",
            "a",
        )
    }

    #[test]
    fn elapsed_is_now_minus_start_minus_pauses() {
        let mut t = feed();
        assert_eq!(t.elapsed(1010 * M), 10 * M);
        t.apply(Action::Pause, 1010 * M, "a");
        assert_eq!(t.elapsed(1100 * M), 10 * M, "paused: the clock holds");
        t.apply(Action::Resume, 1020 * M, "a");
        assert_eq!(t.elapsed(1025 * M), 15 * M);
        assert_eq!(t.paused_ms, 10 * M);
        assert_eq!(t.counts_from(1025 * M), 1010 * M);
    }

    #[test]
    fn survives_a_restart_because_nothing_counts() {
        let t = feed();
        let saved = crate::model::Record::Timer(t).to_json();
        let crate::model::Record::Timer(back) = crate::model::Record::read(&saved).unwrap() else {
            unreachable!()
        };
        assert_eq!(back.elapsed(1042 * M), 42 * M);
    }

    #[test]
    fn a_clock_going_backwards_never_gives_negative_time() {
        let t = feed();
        assert_eq!(t.elapsed(900 * M), 0);
    }

    #[test]
    fn switching_sides_and_pausing() {
        let mut t = feed();
        assert!(t.apply(Action::Switch, 1010 * M, "a"));
        assert_eq!(t.side, Some(Side::Right));
        t.apply(Action::Pause, 1015 * M, "a");
        // switching while paused only changes which side carries on
        t.apply(Action::Switch, 1016 * M, "a");
        t.apply(Action::Resume, 1020 * M, "a");
        assert_eq!(t.side_totals(1030 * M), (20 * M, 5 * M));
        let e = t.finish(1030 * M);
        assert_eq!(e.kind, EntryType::Breast);
        assert_eq!(e.side_totals(), (20 * M, 5 * M));
        assert_eq!(e.last_side(), Some(Side::Left));
        assert_eq!(e.pauses, Some(5 * M));
        assert_eq!(e.length(), 25 * M);
    }

    #[test]
    fn nonsense_changes_nothing() {
        let mut s = start("c1", TimerType::Sleep, None, 0, "p", "", "a");
        assert!(!s.apply(Action::Switch, 5, "a"));
        assert!(!s.apply(Action::Resume, 5, "a"));
        assert!(s.apply(Action::Pause, 5, "a"));
        assert!(!s.apply(Action::Pause, 6, "a"));
        assert!(s.apply(Action::Toggle, 7, "a"));
        assert!(!s.is_paused());
    }

    #[test]
    fn two_devices_last_change_wins() {
        let mut a = feed();
        let mut b = a.clone();
        a.apply(Action::Pause, 1005 * M, "phoneA");
        b.apply(Action::Switch, 1006 * M, "phoneB");
        assert_eq!(newer(&a, &b).side, Some(Side::Right));
        assert_eq!(newer(&b, &a).side, Some(Side::Right));
        // the same moment: the device id decides, the same way on both phones
        let mut c = feed();
        let mut d = feed();
        c.apply(Action::Pause, 1007 * M, "phoneA");
        d.apply(Action::Switch, 1007 * M, "phoneB");
        assert_eq!(newer(&c, &d).changed_on, "phoneB");
        assert_eq!(newer(&d, &c).changed_on, "phoneB");
    }

    #[test]
    fn still_running_after_four_hours_for_a_feed_and_sixteen_for_sleep() {
        let f = feed();
        assert!(!f.still_running(1000 * M + 4 * HOUR));
        assert!(f.still_running(1000 * M + 4 * HOUR + 1));
        let s = start("c1", TimerType::Sleep, None, 0, "p", "", "a");
        assert!(!s.still_running(15 * HOUR));
        assert!(s.still_running(16 * HOUR + 1));
    }

    #[test]
    fn stop_at_a_chosen_time() {
        let mut t = feed();
        t.apply(Action::Switch, 1030 * M, "a");
        let e = t.finish_at(1020 * M);
        assert_eq!(e.end, Some(1020 * M));
        assert_eq!(e.side_totals(), (20 * M, 0));
        assert_eq!(e.segments.len(), 1);
    }

    #[test]
    fn done_while_paused_ends_at_the_pause() {
        let mut t = start("c1", TimerType::Sleep, None, 0, "p", "", "a");
        t.apply(Action::Pause, 40 * M, "a");
        let e = t.finish(90 * M);
        assert_eq!(e.end, Some(40 * M));
        assert_eq!(e.length(), 40 * M);
    }
}
