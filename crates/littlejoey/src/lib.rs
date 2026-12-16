#![recursion_limit = "256"]
//! Little Joey's engine: everything the app knows and works out, without screens or a phone, so it's all tested on
//! a computer. Times are milliseconds since 1970 (UTC); days, ages and night look are worked out in the phone's time
//! zone, handed in. Nothing here gives advice: it records and shows (the safety rule, design handover §8.1).
//!
//! - [`model`]: the records in the `littlejoey` collection (handover §9.3), unknown fields kept.
//! - [`timer`]: running timers kept as a start and paused spans, never a running count (§8.2).
//! - [`day`]: days, totals, the next side, nap or night, Awake for (§8.3).
//! - [`age`]: ages and corrected age (§8.8).
//! - [`night`]: when night look is on (§8.4).
//! - [`stash`]: the milk stash, oldest in date first (§8.6).
//! - [`nudge`]: the feed-gap nudge, quiet hours and who's on (§8.7, 5.23).
//! - [`dupes`]: Already logged (§8.9).
//! - [`access`]: who may do what with a child's records, log only included (§8.5).
//! - [`summary`]: Last 24 hours and "Usually feeds about now" (5.20, 5.14).
//! - [`growth`]: the WHO growth standard's band (5.17).
//! - [`settings`]: the settings keys, their defaults and what stays on this phone (§7).
//! - [`export`]: CSV rows and Baby Buddy both ways (§9.6).
//! - [`act`]: the changes people make, as records; new ids.
//! - [`view`]: what Today, Timeline and the timer's notification show.
//! - [`pages`] and [`forms`]: More's hubs and pages, and the short forms, as data.
//! - [`words`]: every word a person sees.

pub mod access;
pub mod act;
pub mod age;
pub mod book;
pub mod day;
pub mod dupes;
pub mod export;
pub mod forms;
pub mod growth;
pub mod model;
pub mod night;
pub mod noise;
pub mod nudge;
pub mod pages;
pub mod settings;
pub mod stash;
pub mod summary;
pub mod time;
pub mod timer;
pub mod view;
pub mod words;

/// The collection every Little Joey record lives in.
pub const COLLECTION: &str = "littlejoey";
/// The app key Plenty Connect sees.
pub const APP_KEY: &str = "littlejoey";
/// The app ID on Android.
pub const APP_ID: &str = "org.plentysoftware.littlejoey";

/// A minute, an hour and a day in milliseconds.
pub const MINUTE: i64 = 60_000;
/// An hour in milliseconds.
pub const HOUR: i64 = 60 * MINUTE;
/// A day in milliseconds (24 hours; calendar days go through [`time`]).
pub const DAY: i64 = 24 * HOUR;
