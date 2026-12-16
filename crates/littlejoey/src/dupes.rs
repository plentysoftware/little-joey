//! Already logged (design handover §8.9 and 5.25): the same child, the same kind (a feed, a nappy, a medicine), a
//! different person, within 5 minutes: "Sarah logged a wet nappy for Bub 2 minutes ago. Is this the same one?"
//! Medicine always asks at any gap under 4 hours (a record of what's there, not advice). Your own double taps are
//! handled by Undo, so only other people's entries count.

use crate::model::{Entry, EntryType};
use crate::{HOUR, MINUTE};

/// The other person's entry a new one may repeat, if there is one (the nearest in time).
pub fn already_logged<'a>(new: &Entry, others: &'a [Entry]) -> Option<&'a Entry> {
    let group = new.kind.dupe_group()?;
    let window = if new.kind == EntryType::Medicine {
        4 * HOUR
    } else {
        5 * MINUTE
    };
    others
        .iter()
        .filter(|o| {
            o.id != new.id
                && o.child_id == new.child_id
                && o.kind.dupe_group() == Some(group)
                && !o.by.is_empty()
                && o.by != new.by
                && (o.start - new.start).abs() < window
        })
        .filter(|o| {
            new.kind != EntryType::Medicine
                || o.name.as_deref().map(str::to_lowercase)
                    == new.name.as_deref().map(str::to_lowercase)
        })
        .min_by_key(|o| (o.start - new.start).abs())
}

/// The dialog's words: "Sarah logged a wet nappy for Bub 2 minutes ago. Is this the same one?", or for a medicine
/// "Sarah logged Paracetamol (infant) for Bub at 11pm."
pub fn question(found: &Entry, child_name: &str, now: i64, clock: &str) -> String {
    let who = if found.by_name.is_empty() {
        crate::words::w("lj_someone")
    } else {
        found.by_name.clone()
    };
    if found.kind == EntryType::Medicine {
        let name = found.name.clone().unwrap_or_default();
        return crate::words::fill("lj_already_medicine", &[&who, &name, child_name, clock]);
    }
    let what = crate::words::w(&format!("lj_what_{}", what_key(found)));
    let mins = ((now - found.start).max(0) / MINUTE).max(1);
    let ago = if mins == 1 {
        crate::words::w("lj_minute_ago")
    } else {
        crate::words::fill("lj_minutes_ago", &[&mins.to_string()])
    };
    crate::words::fill("lj_already_text", &[&who, &what, child_name, &ago])
}

fn what_key(e: &Entry) -> &'static str {
    match e.kind {
        EntryType::Nappy if e.is_wet() && e.is_dirty() => "nappy_both",
        EntryType::Nappy if e.is_dirty() => "nappy_dirty",
        EntryType::Nappy if e.is_wet() => "nappy_wet",
        EntryType::Nappy => "nappy_dry",
        EntryType::Bottle => "bottle",
        _ => "feed",
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::model::Wet;

    fn nappy(id: &str, by: &str, start: i64) -> Entry {
        let mut e = Entry::new("bub", EntryType::Nappy, start, by);
        e.id = id.into();
        e.wet = Some(Wet::Normal);
        e.by_name = by.to_string();
        e
    }

    #[test]
    fn only_another_person_within_five_minutes() {
        let new = nappy("n", "Declan", 10 * MINUTE);
        let hers = nappy("s", "Sarah", 8 * MINUTE);
        let mine = nappy("m", "Declan", 9 * MINUTE);
        let old = nappy("o", "Sarah", 0);
        assert_eq!(
            already_logged(&new, &[mine.clone(), old.clone()]).map(|e| e.id.as_str()),
            None
        );
        assert_eq!(
            already_logged(&new, &[mine, old, hers.clone()]).map(|e| e.id.as_str()),
            Some("s")
        );
        assert_eq!(
            question(&hers, "Bub", 10 * MINUTE, "3:10am"),
            "Sarah logged a wet nappy for Bub 2 minutes ago. Is this the same one?"
        );
    }

    #[test]
    fn a_bottle_and_a_breastfeed_are_both_feeds_but_sleep_never_asks() {
        let new = Entry::new("bub", EntryType::Bottle, 0, "Declan");
        let mut hers = Entry::new("bub", EntryType::Breast, 60_000, "Sarah");
        hers.id = "h".into();
        assert!(already_logged(&new, &[hers]).is_some());
        let sleep = Entry::new("bub", EntryType::Sleep, 0, "Declan");
        let s2 = Entry::new("bub", EntryType::Sleep, 0, "Sarah");
        assert!(already_logged(&sleep, &[s2]).is_none());
    }

    #[test]
    fn medicine_asks_at_any_gap_under_four_hours() {
        let mut new = Entry::new("bub", EntryType::Medicine, 4 * HOUR - MINUTE, "Declan");
        new.name = Some("paracetamol (infant)".into());
        let mut hers = Entry::new("bub", EntryType::Medicine, 0, "Sarah");
        hers.id = "h".into();
        hers.by_name = "Sarah".into();
        hers.name = Some("Paracetamol (infant)".into());
        let found = already_logged(&new, std::slice::from_ref(&hers)).unwrap();
        assert_eq!(
            question(found, "Bub", 0, "11pm"),
            "Sarah logged Paracetamol (infant) for Bub at 11pm."
        );
        new.start = 4 * HOUR;
        assert!(already_logged(&new, std::slice::from_ref(&hers)).is_none());
        // a different medicine isn't the same one
        new.start = HOUR;
        new.name = Some("Ibuprofen".into());
        assert!(already_logged(&new, &[hers]).is_none());
    }
}
