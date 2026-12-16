//! The running timers' notifications (design handover 5.36) and Little Joey's channels (handover §10). Each running
//! timer has one, on the lock screen, with its time counting up by itself and its buttons (Switch side · Pause ·
//! Done; Pause · Woke for sleep). Drawn again after every change, here or from another phone; a stopped timer's goes.

use crate::keep::Kept;
use crate::phone::{Notice, Phone};

/// The channels: (id, name key, loud). Kept the same forever (people's choices in Android's settings hang on them).
pub const CHANNELS: &[(&str, &str, bool)] = &[
    ("timers", "lj_ch_timers", false),
    ("family", "lj_ch_family", false),
    ("help", "lj_ch_help", true),
    ("nudges", "lj_ch_nudges", false),
    ("reminders", "lj_ch_reminders", false),
    ("appointments", "lj_ch_appointments", false),
    ("stash", "lj_ch_stash", false),
    ("stock", "lj_ch_stock", false),
    ("shifts", "lj_ch_shifts", false),
    ("checkin", "lj_ch_checkin", false),
];

/// A timer's notification number: steady for its id (never 0).
pub fn number(timer_id: &str) -> i32 {
    let mut h: u32 = 2_166_136_261;
    for b in timer_id.bytes() {
        h = (h ^ u32::from(b)).wrapping_mul(16_777_619);
    }
    ((h & 0x3FFF_FFFF) as i32).max(1) | 0x100
}

/// Draws every running timer's notification again, and takes away those of timers that stopped.
pub fn refresh(k: &mut Kept, phone: &dyn Phone) {
    let now = phone.now();
    let children = k.children();
    let name = |id: &str| {
        children
            .iter()
            .find(|c| c.id == id)
            .map(|c| c.name.clone())
            .unwrap_or_default()
    };
    let me = k.me();
    let mut shown = Vec::new();
    for t in k.timers() {
        let n = littlejoey::view::timer_notice(&t, &name(&t.child_id), now, &me);
        let id = number(&t.id);
        phone.show(&Notice {
            id,
            channel: "timers".into(),
            title: n.title,
            text: n.text,
            actions: n.buttons,
            ongoing: true,
            counts_from: n.counts_from,
            open: "today".into(),
            silent: true,
        });
        shown.push(id);
    }
    for old in k.state.shown.iter().filter(|o| !shown.contains(o)) {
        phone.hide(*old);
    }
    if k.state.shown != shown {
        k.state.shown = shown;
        let _ = k.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_steady_and_never_zero() {
        assert_eq!(number("abc"), number("abc"));
        assert_ne!(number("abc"), number("abd"));
        assert!(number("") > 0);
    }
}
