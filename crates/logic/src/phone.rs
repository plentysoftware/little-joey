//! What Little Joey's logic asks of the phone. On Android the app answers through Plenty Core's shell; in tests a
//! fake answers. Everything has a harmless default.

use std::path::PathBuf;

/// A notification (Plenty Core's `notify::Notice` on the phone).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Notice {
    /// The app's own number for it: showing the same number again replaces it.
    pub id: i32,
    /// Its channel.
    pub channel: String,
    /// Its title.
    pub title: String,
    /// Its words.
    pub text: String,
    /// Up to three buttons: (id, words).
    pub actions: Vec<(String, String)>,
    /// It stays until the app takes it away.
    pub ongoing: bool,
    /// A clock in it counting up from this moment.
    pub counts_from: Option<i64>,
    /// The place a tap opens.
    pub open: String,
    /// No sound or buzz.
    pub silent: bool,
}

/// The phone, as Little Joey's logic sees it.
pub trait Phone {
    /// Now, in ms since 1970.
    fn now(&self) -> i64;
    /// The phone's time zone (an IANA name).
    fn zone(&self) -> String;
    /// A random number for new ids.
    fn seed(&self) -> u64;
    /// Where the app keeps its store, settings and photos.
    fn data_dir(&self) -> Option<PathBuf>;
    /// Shows a notification.
    fn show(&self, _notice: &Notice) {}
    /// Takes a notification away.
    fn hide(&self, _id: i32) {}
    /// Runs a background job soon (`sync` a few seconds after a change).
    fn run_job(&self, _job: &str, _network: bool) {}
    /// Runs a background job every `minutes` (0 stops it).
    fn every(&self, _job: &str, _minutes: i64) {}
    /// Draws the widgets again.
    fn widgets_changed(&self) {}
    /// A line in the phone's log: ids and counts only.
    fn log(&self, _line: &str) {}
}

/// The phone's time zone, as jiff knows it (UTC when the name isn't known).
pub fn tz(phone: &dyn Phone) -> jiff::tz::TimeZone {
    jiff::tz::TimeZone::get(&phone.zone()).unwrap_or(jiff::tz::TimeZone::UTC)
}

/// The background jobs.
pub mod jobs {
    /// Plenty Connect's sync.
    pub const SYNC: &str = "sync";
    /// A scheduled backup.
    pub const BACKUP: &str = "backup";
}
