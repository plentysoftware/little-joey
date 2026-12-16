//! Little Joey's app logic, with no screens: what the Slint app (`crates/app`) and the shell's hooks (the timer
//! notification's buttons, background sync, listening for Need a hand?) use.
//!
//! - [`phone::Phone`]: everything the logic asks of the phone (the shell on Android, a fake in tests).
//! - [`keep`]: what's kept, in Plenty Core's store (one collection, `littlejoey`), with the settings file and the
//!   app's own state beside it.
//! - [`act`]: the changes people make: children, timers, quick logs, Undo, the bin.
//! - [`notes`]: the running timers' notifications and the channels.
//! - [`sync`]: Plenty Connect's round, the live channel's news, Need a hand?.
//! - [`rekey`]: records made before joining Plenty Connect take this phone's ids when it joins.
//! - [`pages`]: Little Joey's own Settings pages.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod act;
pub mod data;
pub mod devices;
pub mod keep;
pub mod notes;
pub mod pages;
pub mod phone;
pub mod rekey;
pub mod sync;

/// The app colour (handover §3): terracotta.
pub const BAR: u32 = 0xB95B3F;
/// The accent: apricot.
pub const ACCENT: u32 = 0xF2A779;
/// The app's key (Plenty Connect, backups, the Keystore key).
pub const APP: &str = littlejoey::APP_KEY;
/// The app's ID.
pub const APP_ID: &str = littlejoey::APP_ID;
/// The version.
pub const VERSION: &str = "0.1.0";

/// A word: Little Joey's own, else Plenty Core's.
pub fn w(key: &str) -> String {
    if littlejoey::words::has(key) {
        littlejoey::words::w(key)
    } else {
        plenty_ui::words::word(key).to_string()
    }
}

/// A word with its blanks filled (`%1$s`…).
pub fn fill(key: &str, args: &[&str]) -> String {
    let mut s = w(key);
    for (i, a) in args.iter().enumerate() {
        s = s.replace(&format!("%{}$s", i + 1), a);
    }
    s
}
