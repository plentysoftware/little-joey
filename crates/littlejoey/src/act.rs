//! The changes people make, as records (the app keeps them in Plenty Core's store): a nappy in one tap, a bottle,
//! a timer started, new ids. Who logged it travels with every entry (design handover §8.5).
//!
//! ```
//! use littlejoey::act::{nappy, Who};
//! let who = Who { id: "p1".into(), name: "Sarah".into(), device: "d1".into() };
//! let e = nappy("c1", "both", 1000, &who).unwrap();
//! assert!(e.is_wet() && e.is_dirty());
//! assert_eq!(e.by_name, "Sarah");
//! ```

use crate::model::{Entry, EntryType, Wet};

/// Who's logging, on which device.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Who {
    /// Their person id (or this phone's own id when it isn't joined).
    pub id: String,
    /// Their name.
    pub name: String,
    /// This device.
    pub device: String,
}

fn stamped(mut e: Entry, who: &Who) -> Entry {
    e.by = who.id.clone();
    e.by_name = who.name.clone();
    e.device = who.device.clone();
    e
}

/// A nappy from the quick panel's four buttons: `wet`, `dirty`, `both` or `dry`.
pub fn nappy(child: &str, which: &str, at: i64, who: &Who) -> Option<Entry> {
    let (wet, dirty) = match which {
        "wet" => (Wet::Normal, false),
        "dirty" => (Wet::None, true),
        "both" => (Wet::Normal, true),
        "dry" => (Wet::None, false),
        _ => return None,
    };
    let mut e = Entry::new(child, EntryType::Nappy, at, &who.id);
    e.wet = Some(wet);
    e.dirty = Some(dirty);
    Some(stamped(e, who))
}

/// A bottle: what was drunk (mL, 1 to 1000) and the milk (`formula`, `expressed`, `mixed`, `donor`).
pub fn bottle(child: &str, ml: i64, milk: &str, at: i64, who: &Who) -> Option<Entry> {
    if !(1..=1000).contains(&ml) || !["formula", "expressed", "mixed", "donor"].contains(&milk) {
        return None;
    }
    let mut e = Entry::new(child, EntryType::Bottle, at, &who.id);
    e.ml = Some(ml);
    e.milk = Some(milk.to_string());
    Some(stamped(e, who))
}

/// Any other entry that happens at a moment (a note, a kick…).
pub fn moment(child: &str, kind: EntryType, at: i64, who: &Who) -> Entry {
    stamped(Entry::new(child, kind, at, &who.id), who)
}

/// A finished timer's entry, stamped with who pressed Done.
pub fn finished(mut e: Entry, who: &Who) -> Entry {
    if e.by.is_empty() {
        e.by = who.id.clone();
        e.by_name = who.name.clone();
    }
    e.device = who.device.clone();
    e
}

/// A new record id: the device's prefix (`dev_abcdefgh.` when joined, so the server knows it's this phone's) and
/// 16 hex digits from `seed` and `n`.
pub fn new_id(prefix: &str, seed: u64, n: u64) -> String {
    // splitmix64: a well-spread number from the seed and the count
    let mut z = seed.wrapping_add(n.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    format!("{prefix}{z:016x}")
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn bad_values_make_nothing() {
        let who = Who::default();
        assert!(nappy("c", "purple", 0, &who).is_none());
        assert!(bottle("c", 0, "formula", 0, &who).is_none());
        assert!(bottle("c", 120, "juice", 0, &who).is_none());
        assert_eq!(
            bottle("c", 120, "expressed", 0, &who).unwrap().ml,
            Some(120)
        );
    }

    #[test]
    fn ids_differ_and_keep_the_prefix() {
        let a = new_id("dev_abcdefgh.", 7, 1);
        let b = new_id("dev_abcdefgh.", 7, 2);
        assert_ne!(a, b);
        assert!(a.starts_with("dev_abcdefgh."));
        assert_eq!(a.len(), 13 + 16);
    }
}
