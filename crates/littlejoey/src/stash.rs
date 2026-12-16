//! The milk stash (design handover §8.6): expressed bottles take from the oldest bag still in date, fridge before
//! freezer; a thawed bag moves to the fridge with a 24-hour use-by unless the person sets another. Use-by days come
//! from `stash.useBy`, set by the person from the guidance they follow; the use-by reminder fires the morning of
//! the day.

use crate::model::{Place, StashBag};
use crate::{DAY, HOUR};

/// The person's use-by days (`stash.useBy`): fridge 4 days and freezer 3 months by default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UseBy {
    /// Days in the fridge.
    pub fridge_days: i64,
    /// Months in the freezer (counted as 30 days each).
    pub freezer_months: i64,
    /// Hours after thawing.
    pub thawed_hours: i64,
}

impl Default for UseBy {
    fn default() -> UseBy {
        UseBy {
            fridge_days: 4,
            freezer_months: 3,
            thawed_hours: 24,
        }
    }
}

/// A new bag, with its use-by worked out from where it goes.
pub fn new_bag(ml: i64, place: Place, pumped_at: i64, rules: &UseBy) -> StashBag {
    let use_by = match place {
        Place::Fridge => pumped_at + rules.fridge_days * DAY,
        Place::Freezer => pumped_at + rules.freezer_months * 30 * DAY,
    };
    StashBag {
        id: String::new(),
        ml: ml.max(0),
        place,
        pumped_at,
        use_by,
        label: None,
        thawed_at: None,
        used_at: None,
        entry_id: None,
        extra: Default::default(),
    }
}

/// Thaws a bag: it moves to the fridge, used by `thawed_hours` from now.
pub fn thaw(bag: &mut StashBag, now: i64, rules: &UseBy) {
    bag.place = Place::Fridge;
    bag.thawed_at = Some(now);
    bag.use_by = now + rules.thawed_hours * HOUR;
}

/// The bag an expressed bottle takes: not used, still in date at `now`, fridge before freezer, oldest first.
pub fn pick(bags: &[StashBag], now: i64) -> Option<&StashBag> {
    bags.iter()
        .filter(|b| b.used_at.is_none() && b.use_by > now)
        .min_by_key(|b| (b.place == Place::Freezer, b.pumped_at))
}

/// "Use these first": unused bags in date, in the order they'd be taken.
pub fn use_first(bags: &[StashBag], now: i64) -> Vec<&StashBag> {
    let mut v: Vec<&StashBag> = bags
        .iter()
        .filter(|b| b.used_at.is_none() && b.use_by > now)
        .collect();
    v.sort_by_key(|b| (b.place == Place::Freezer, b.pumped_at));
    v
}

/// What's in the fridge and freezer: (bags, mL, the oldest pumped) for each.
pub fn counts(bags: &[StashBag], now: i64, place: Place) -> (usize, i64, Option<i64>) {
    let v: Vec<&StashBag> = bags
        .iter()
        .filter(|b| b.used_at.is_none() && b.use_by > now && b.place == place)
        .collect();
    (
        v.len(),
        v.iter().map(|b| b.ml).sum(),
        v.iter().map(|b| b.pumped_at).min(),
    )
}

/// When the use-by reminder for a bag fires: 7am on its use-by day, in minutes-since-midnight terms handed back as
/// the day's start plus 7 hours (the caller passes the day's start in the phone's zone).
pub fn reminder_at(use_by_day_start: i64) -> i64 {
    use_by_day_start + 7 * HOUR
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn oldest_in_date_fridge_before_freezer() {
        let r = UseBy::default();
        let mut a = new_bag(100, Place::Freezer, 0, &r);
        a.id = "freezer-old".into();
        let mut b = new_bag(120, Place::Fridge, 5 * DAY, &r);
        b.id = "fridge".into();
        let mut c = new_bag(90, Place::Fridge, 2 * DAY, &r);
        c.id = "fridge-expired".into();
        let now = 6 * DAY + HOUR;
        // c (pumped day 2) ran out on day 6
        assert_eq!(
            pick(&[a.clone(), b.clone(), c.clone()], now).unwrap().id,
            "fridge"
        );
        b.used_at = Some(now);
        assert_eq!(
            pick(&[a.clone(), b.clone(), c.clone()], now).unwrap().id,
            "freezer-old"
        );
        assert_eq!(counts(&[a, b, c], now, Place::Freezer), (1, 100, Some(0)));
    }

    #[test]
    fn thawing_moves_it_to_the_fridge_for_a_day() {
        let r = UseBy::default();
        let mut a = new_bag(100, Place::Freezer, 0, &r);
        assert_eq!(a.use_by, 90 * DAY);
        thaw(&mut a, 10 * DAY, &r);
        assert_eq!(a.place, Place::Fridge);
        assert_eq!(a.use_by, 10 * DAY + 24 * HOUR);
        let own = UseBy {
            thawed_hours: 12,
            ..r
        };
        thaw(&mut a, 11 * DAY, &own);
        assert_eq!(a.use_by, 11 * DAY + 12 * HOUR);
    }
}
