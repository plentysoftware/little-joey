//! Little Joey's settings (design handover §7): every key with its default, read from the settings file's JSON, and
//! the keys that never leave this phone (**P**). The copy that travels to Plenty Connect's `settings` collection
//! (`littlejoey-<personId>`) leaves the phone-only keys out; a test checks Settings › Plenty Connect's "Stays on this
//! phone" words name each of them.

use serde_json::{json, Map, Value};

/// Which trackers are on (Settings › Trackers and buttons). Off hides it everywhere; nothing is deleted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)]
pub struct Trackers {
    pub breast: bool,
    pub bottle: bool,
    pub pump: bool,
    pub solids: bool,
    pub sleep: bool,
    pub nappy: bool,
    pub cloth: bool,
    pub play: bool,
    pub meds: bool,
    pub growth: bool,
    pub teething: bool,
    pub moments: bool,
    pub before_baby: bool,
    pub parents: bool,
    pub home_assistant: bool,
}

impl Default for Trackers {
    fn default() -> Trackers {
        Trackers {
            breast: true,
            bottle: true,
            pump: true,
            solids: false,
            sleep: true,
            nappy: true,
            cloth: false,
            play: true,
            meds: true,
            growth: true,
            teething: false,
            moments: true,
            before_baby: true,
            parents: true,
            home_assistant: false,
        }
    }
}

impl Trackers {
    /// From the settings.
    pub fn from(s: &Settings) -> Trackers {
        Trackers {
            breast: s.bool("trackers.breast"),
            bottle: s.bool("trackers.bottle"),
            pump: s.bool("trackers.pump"),
            solids: s.bool("trackers.solids"),
            sleep: s.bool("trackers.sleep"),
            nappy: s.bool("trackers.nappy"),
            cloth: s.bool("trackers.cloth"),
            play: s.bool("trackers.play"),
            meds: s.bool("trackers.meds"),
            growth: s.bool("trackers.growth"),
            teething: s.bool("trackers.teething"),
            moments: s.bool("trackers.moments"),
            before_baby: s.bool("trackers.beforeBaby"),
            parents: s.bool("trackers.parents"),
            home_assistant: s.bool("trackers.homeAssistant"),
        }
    }
}

/// Every key and its default (handover §7.2 to §7.12).
pub fn defaults() -> Map<String, Value> {
    let v = json!({
        "children.ageFormat": "weeks",
        "children.correctedAge": false,
        "children.logForBoth": true,
        "trackers.breast": true,
        "trackers.bottle": true,
        "trackers.pump": true,
        "trackers.solids": false,
        "trackers.sleep": true,
        "trackers.nappy": true,
        "trackers.cloth": false,
        "trackers.play": true,
        "trackers.meds": true,
        "trackers.growth": true,
        "trackers.teething": false,
        "trackers.moments": true,
        "trackers.beforeBaby": true,
        "trackers.parents": true,
        "trackers.homeAssistant": false,
        "today.tiles": ["feed", "sleep", "nappy"],
        "today.hand": "right",
        "buttons.vibrate": true,
        "bottle.quickAmounts": [60, 90, 120, 150],
        "bottle.default": {"ml": 120, "milk": "formula"},
        "stash.useBy": {"fridgeDays": 4, "freezerMonths": 3, "thawedHours": 24},
        "nfc.stickers": [],
        "night.mode": "dark",
        "night.from": 1140,
        "night.until": 420,
        "night.followPhone": true,
        "night.dim": true,
        "night.bigButtons": true,
        "night.keepOn": false,
        "send.entries": true,
        "send.timers": true,
        "send.photos": true,
        "send.settings": true,
        "notify.partnerLogs": true,
        "notify.help": true,
        "notify.helpStraightAway": null,
        "notify.handover": true,
        "notify.onlyWhenOn": true,
        "notify.feedGap": null,
        "notify.formulaHour": true,
        "notify.medicines": true,
        "notify.appointments": "1day",
        "notify.stashUseBy": true,
        "notify.pumpParts": false,
        "notify.tummy": false,
        "notify.water": false,
        "notify.checkIn": false,
        "notify.lowStock": true,
        "notify.shiftStart": true,
        "notify.quiet": null,
        "notify.lockScreen": "everything",
        "widget.style": "app",
        "colours.idea": "terracotta",
        "online.homeAssistant": false
    });
    v.as_object().cloned().unwrap_or_default()
}

/// The keys that never leave this phone (handover §9.4: NFC stickers, widget style; App lock and the backup folder
/// are Plenty Core's own phone-only settings).
pub const PHONE_ONLY: &[&str] = &["nfc.stickers", "widget.style", LOCK_SCREEN];

/// What notifications show on a locked phone (Plenty Core 0.33.0's lock-screen words): `everything`, `words` (Little
/// Joey's plain words only) or `nothing`. Each phone's own.
pub const LOCK_SCREEN: &str = "notify.lockScreen";

/// The three Colour ideas: (key, app colour, accent).
pub const COLOUR_IDEAS: &[(&str, u32, u32)] = &[
    ("terracotta", 0xB95B3F, 0xF2A779),
    ("eucalyptus", 0x3F7A6C, 0xF2A779),
    ("dusk", 0x6E5A92, 0xF5B98E),
];

/// Little Joey's settings: what's in the file, over the defaults.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Settings {
    /// What the person changed (only keys that differ need be here).
    pub set: Map<String, Value>,
}

impl Settings {
    /// Reads the settings file. Rubbish gives the defaults, never a crash; unknown keys are kept.
    pub fn read(json: &str) -> Settings {
        let set = serde_json::from_str::<Value>(json)
            .ok()
            .and_then(|v| v.as_object().cloned())
            .unwrap_or_default();
        Settings { set }
    }

    /// The file's JSON.
    pub fn to_json(&self) -> String {
        Value::Object(self.set.clone()).to_string()
    }

    /// A key's value, or its default.
    pub fn get(&self, key: &str) -> Value {
        self.set
            .get(key)
            .cloned()
            .or_else(|| defaults().get(key).cloned())
            .unwrap_or(Value::Null)
    }

    /// A switch (a wrong type reads as its default).
    pub fn bool(&self, key: &str) -> bool {
        self.set
            .get(key)
            .and_then(Value::as_bool)
            .or_else(|| defaults().get(key).and_then(Value::as_bool))
            .unwrap_or(false)
    }

    /// A number, or none (a switched-off choice like the feed gap is `null`).
    pub fn int(&self, key: &str) -> Option<i64> {
        self.get(key).as_i64()
    }

    /// On the lock screen: `everything`, `words` or `nothing` (anything else reads as `everything`).
    pub fn lock_screen(&self) -> String {
        match self.text(LOCK_SCREEN).as_str() {
            x @ ("words" | "nothing") => x.to_string(),
            _ => "everything".into(),
        }
    }

    /// A word.
    pub fn text(&self, key: &str) -> String {
        self.get(key).as_str().unwrap_or("").to_string()
    }

    /// Sets a key.
    pub fn put(&mut self, key: &str, v: Value) {
        self.set.insert(key.to_string(), v);
    }

    /// The copy that travels (Plenty Connect's settings copy, other-device sync): everything but the phone-only keys.
    pub fn travelling(&self) -> Map<String, Value> {
        self.set
            .iter()
            .filter(|(k, _)| !PHONE_ONLY.contains(&k.as_str()))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }

    /// Takes in a copy that travelled here, keeping this phone's own phone-only keys.
    pub fn take_in(&mut self, from: &Map<String, Value>) {
        for (k, v) in from {
            if !PHONE_ONLY.contains(&k.as_str()) {
                self.set.insert(k.clone(), v.clone());
            }
        }
    }

    /// Get Need a hand? straight away: on when a child is shared, unless the person chose (Declan's answer 4).
    pub fn help_straight_away(&self, a_child_is_shared: bool) -> bool {
        self.set
            .get("notify.helpStraightAway")
            .and_then(Value::as_bool)
            .unwrap_or(a_child_is_shared)
    }

    /// The Today tiles (up to four, in order), only known ones.
    pub fn tiles(&self) -> Vec<String> {
        let known = [
            "feed", "sleep", "nappy", "pump", "bottle", "tummy", "solids",
        ];
        self.get("today.tiles")
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .filter(|t| known.contains(t))
                    .take(4)
                    .map(str::to_string)
                    .collect()
            })
            .filter(|v: &Vec<String>| !v.is_empty())
            .unwrap_or_else(|| vec!["feed".into(), "sleep".into(), "nappy".into()])
    }

    /// The quick bottle amounts (mL), sane ones only.
    pub fn quick_amounts(&self) -> Vec<i64> {
        self.get("bottle.quickAmounts")
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_i64)
                    .filter(|n| (1..=1000).contains(n))
                    .take(6)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The stash use-by rules.
    pub fn use_by(&self) -> crate::stash::UseBy {
        let v = self.get("stash.useBy");
        let d = crate::stash::UseBy::default();
        let n = |k: &str, dflt: i64, max: i64| {
            v.get(k)
                .and_then(Value::as_i64)
                .filter(|x| (1..=max).contains(x))
                .unwrap_or(dflt)
        };
        crate::stash::UseBy {
            fridge_days: n("fridgeDays", d.fridge_days, 30),
            freezer_months: n("freezerMonths", d.freezer_months, 24),
            thawed_hours: n("thawedHours", d.thawed_hours, 72),
        }
    }

    /// Night look's settings.
    pub fn night(&self) -> crate::night::Night {
        let d = crate::night::Night::default();
        let minute = |k: &str, dflt: i32| {
            self.int(k)
                .filter(|m| (0..1440).contains(m))
                .map(|m| m as i32)
                .unwrap_or(dflt)
        };
        crate::night::Night {
            mode: crate::night::Mode::from_key(&self.text("night.mode")),
            from: minute("night.from", d.from),
            until: minute("night.until", d.until),
            follow_phone: self.bool("night.followPhone"),
        }
    }

    /// Quiet hours, if set (`{"from": 1320, "until": 360}`).
    pub fn quiet(&self) -> Option<crate::nudge::Quiet> {
        let v = self.get("notify.quiet");
        let from = v.get("from")?.as_i64().filter(|m| (0..1440).contains(m))? as i32;
        let until = v.get("until")?.as_i64().filter(|m| (0..1440).contains(m))? as i32;
        Some(crate::nudge::Quiet { from, until })
    }

    /// The feed-gap nudge's gap in minutes (90 to 360), or none when off.
    pub fn feed_gap(&self) -> Option<i64> {
        self.int("notify.feedGap")
            .filter(|m| (90..=360).contains(m))
    }

    /// The chosen Colour idea's (app colour, accent).
    pub fn colours(&self) -> (u32, u32) {
        let k = self.text("colours.idea");
        COLOUR_IDEAS
            .iter()
            .find(|(n, _, _)| *n == k)
            .or(COLOUR_IDEAS.first())
            .map(|(_, a, b)| (*a, *b))
            .unwrap_or((0xB95B3F, 0xF2A779))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_rubbish() {
        let s = Settings::read("nonsense");
        assert!(s.bool("trackers.breast"));
        assert!(!s.bool("trackers.solids"));
        assert_eq!(s.tiles(), vec!["feed", "sleep", "nappy"]);
        assert_eq!(s.quick_amounts(), vec![60, 90, 120, 150]);
        assert_eq!(
            s.feed_gap(),
            None,
            "the nudge is off until the parents choose a gap"
        );
        assert_eq!(s.night(), crate::night::Night::default());
        assert_eq!(s.colours(), (0xB95B3F, 0xF2A779));
        let odd = Settings::read(
            r#"{"trackers.breast":"yes","notify.feedGap":20,"today.tiles":["feed","x","pump","sleep","nappy","bath"],"night.from":5000}"#,
        );
        assert!(
            odd.bool("trackers.breast"),
            "a wrong type reads as the default"
        );
        assert_eq!(odd.feed_gap(), None, "out of range");
        assert_eq!(odd.tiles(), vec!["feed", "pump", "sleep", "nappy"]);
        assert_eq!(odd.night().from, 19 * 60);
    }

    #[test]
    fn lock_screen_reads_its_three_choices() {
        let mut s = Settings::default();
        assert_eq!(s.lock_screen(), "everything");
        s.put(LOCK_SCREEN, json!("words"));
        assert_eq!(s.lock_screen(), "words");
        s.put(LOCK_SCREEN, json!("rubbish"));
        assert_eq!(s.lock_screen(), "everything");
        assert!(!s.travelling().contains_key(LOCK_SCREEN));
    }

    #[test]
    fn phone_only_keys_never_travel() {
        let mut s = Settings::default();
        s.put("nfc.stickers", json!([{"id": "a", "logs": "nappy"}]));
        s.put("widget.style", json!("dark"));
        s.put("night.mode", json!("always"));
        let t = s.travelling();
        assert!(t.contains_key("night.mode"));
        for k in PHONE_ONLY {
            assert!(!t.contains_key(*k));
        }
        let mut other = Settings::default();
        other.put("widget.style", json!("light"));
        let mut incoming = t.clone();
        incoming.insert("widget.style".into(), json!("dark"));
        other.take_in(&incoming);
        assert_eq!(other.text("widget.style"), "light");
        assert_eq!(other.text("night.mode"), "always");
    }

    #[test]
    fn need_a_hand_straight_away_follows_sharing_until_chosen() {
        let mut s = Settings::default();
        assert!(s.help_straight_away(true));
        assert!(!s.help_straight_away(false));
        s.put("notify.helpStraightAway", json!(false));
        assert!(!s.help_straight_away(true));
    }

    #[test]
    fn every_default_key_is_a_tracker_or_a_known_group() {
        let groups = [
            "children.",
            "trackers.",
            "today.",
            "buttons.",
            "bottle.",
            "stash.",
            "nfc.",
            "night.",
            "send.",
            "notify.",
            "widget.",
            "colours.",
            "online.",
        ];
        for k in defaults().keys() {
            assert!(groups.iter().any(|g| k.starts_with(g)), "{k}");
        }
    }
}
