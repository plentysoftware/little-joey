//! When night look is on (design handover §8.4).
//!
//! - **When it gets dark** (the default): on from `from` (7pm) until `until` (7am). With "Also when the phone goes
//!   dark", if the phone's own dark mode comes on between midday and `from`, night look comes on then. It goes off at
//!   `until` even if the phone is still dark; a phone kept dark all day doesn't get night look by day.
//! - **By time only:** from and until, ignoring the phone. **Always** and **Off** as named.
//! - The manual switch (⋮ on Today, the tile) holds until the next change point.
//!
//! ```
//! use littlejoey::night::{is_on, Mode, Night, Phone};
//! let n = Night::default();
//! assert!(is_on(&n, 3 * 60, Phone::default(), None));
//! assert!(!is_on(&n, 12 * 60, Phone::default(), None));
//! ```

/// The night look setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// When it gets dark (the default).
    #[default]
    WhenDark,
    /// By time only.
    ByTime,
    /// Always.
    Always,
    /// Off.
    Off,
}

impl Mode {
    /// From the setting `night.mode`.
    pub fn from_key(k: &str) -> Mode {
        match k {
            "time" => Mode::ByTime,
            "always" => Mode::Always,
            "off" => Mode::Off,
            _ => Mode::WhenDark,
        }
    }
}

/// Night look's settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Night {
    /// The mode.
    pub mode: Mode,
    /// From (minutes since midnight; 7pm).
    pub from: i32,
    /// Until (7am).
    pub until: i32,
    /// Also when the phone goes dark.
    pub follow_phone: bool,
}

impl Default for Night {
    fn default() -> Night {
        Night {
            mode: Mode::WhenDark,
            from: 19 * 60,
            until: 7 * 60,
            follow_phone: true,
        }
    }
}

/// The phone's own dark mode today.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Phone {
    /// Whether the phone is dark now.
    pub dark: bool,
    /// The minute today its dark mode came on, if it changed today.
    pub dark_since: Option<i32>,
}

/// The person's own choice from ⋮ or the tile: on or off, and the minute of day it was made, minutes ago.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Manual {
    /// On or off.
    pub on: bool,
    /// How many minutes ago it was chosen.
    pub minutes_ago: i32,
}

fn in_window(t: i32, from: i32, until: i32) -> bool {
    if from == until {
        false
    } else if from < until {
        t >= from && t < until
    } else {
        t >= from || t < until
    }
}

/// What the rule says at minute `t` of the day, without the manual switch.
pub fn by_rule(n: &Night, t: i32, phone: Phone) -> bool {
    match n.mode {
        Mode::Always => true,
        Mode::Off => false,
        Mode::ByTime => in_window(t, n.from, n.until),
        Mode::WhenDark => {
            if in_window(t, n.from, n.until) {
                return true;
            }
            // the phone went dark this afternoon or evening, before `from`
            n.follow_phone
                && phone.dark
                && phone
                    .dark_since
                    .is_some_and(|s| (12 * 60..n.from).contains(&s) && t >= s && t >= 12 * 60)
        }
    }
}

/// The minutes of the day where the rule can change: `from`, `until`, and when the phone went dark.
fn change_points(n: &Night, phone: Phone) -> Vec<i32> {
    let mut v = vec![n.from, n.until];
    if let Some(s) = phone.dark_since {
        v.push(s);
    }
    v
}

/// Whether night look is on at minute `t`: the manual choice holds until the next change point after it was made.
pub fn is_on(n: &Night, t: i32, phone: Phone, manual: Option<Manual>) -> bool {
    if let Some(m) = manual {
        let made = (t - m.minutes_ago).rem_euclid(1440);
        let passed = m.minutes_ago >= 1440
            || change_points(n, phone).iter().any(|&p| {
                // a change point strictly after it was made and at or before now
                let since_made = (p - made).rem_euclid(1440);
                since_made > 0 && since_made <= m.minutes_ago
            });
        if !passed {
            return m.on;
        }
    }
    by_rule(n, t, phone)
}

/// The child line's words while it's on: "Night look until 7am".
pub fn until_words(n: &Night) -> String {
    crate::words::fill("lj_night_until", &[&crate::time::clock_of(n.until, false)])
}

#[cfg(test)]
mod tests {
    use super::*;
    const H: i32 = 60;

    #[test]
    fn when_it_gets_dark_by_the_clock() {
        let n = Night::default();
        let p = Phone::default();
        assert!(is_on(&n, 19 * H, p, None));
        assert!(is_on(&n, 23 * H, p, None));
        assert!(is_on(&n, 6 * H + 59, p, None));
        assert!(!is_on(&n, 7 * H, p, None));
        assert!(!is_on(&n, 18 * H + 59, p, None));
    }

    #[test]
    fn the_phone_going_dark_in_the_evening_brings_it_early() {
        let n = Night::default();
        let p = Phone {
            dark: true,
            dark_since: Some(17 * H + 30),
        };
        assert!(is_on(&n, 18 * H, p, None));
        assert!(
            !is_on(&n, 17 * H, p, None),
            "not before the phone went dark"
        );
        // switched off following the phone
        let off = Night {
            follow_phone: false,
            ..n
        };
        assert!(!is_on(&off, 18 * H, p, None));
    }

    #[test]
    fn a_phone_dark_all_day_gets_no_night_look_by_day() {
        let n = Night::default();
        let p = Phone {
            dark: true,
            dark_since: None,
        };
        assert!(!is_on(&n, 10 * H, p, None));
        assert!(!is_on(&n, 15 * H, p, None));
        // dark mode that came on in the morning isn't "the evening"
        let morning = Phone {
            dark: true,
            dark_since: Some(8 * H),
        };
        assert!(!is_on(&n, 15 * H, morning, None));
    }

    #[test]
    fn it_goes_off_at_until_even_if_the_phone_is_still_dark() {
        let n = Night::default();
        let p = Phone {
            dark: true,
            dark_since: Some(18 * H),
        };
        assert!(!is_on(&n, 7 * H + 1, p, None));
    }

    #[test]
    fn by_time_always_and_off() {
        let p = Phone {
            dark: true,
            dark_since: Some(17 * H),
        };
        let t = Night {
            mode: Mode::ByTime,
            ..Night::default()
        };
        assert!(!is_on(&t, 18 * H, p, None));
        assert!(is_on(&t, 20 * H, p, None));
        assert!(is_on(
            &Night {
                mode: Mode::Always,
                ..Night::default()
            },
            12 * H,
            p,
            None
        ));
        assert!(!is_on(
            &Night {
                mode: Mode::Off,
                ..Night::default()
            },
            2 * H,
            p,
            None
        ));
    }

    #[test]
    fn the_manual_switch_holds_until_the_next_change_point() {
        let n = Night::default();
        let p = Phone::default();
        // turned on at 3pm: holds through 6pm, and at 7pm the rule (on) takes over
        let m = Manual {
            on: true,
            minutes_ago: 3 * H,
        };
        assert!(is_on(&n, 18 * H, p, Some(m)));
        // turned off at 9pm: holds through the night until 7am
        let off = Manual {
            on: false,
            minutes_ago: 6 * H,
        };
        assert!(!is_on(&n, 3 * H, p, Some(off)));
        // turned off at 9pm, now 8am: 7am passed, so the rule (off by day) is back
        let off_long = Manual {
            on: false,
            minutes_ago: 11 * H,
        };
        assert!(!is_on(&n, 8 * H, p, Some(off_long)));
        // turned on at 8am, now 7:30pm: 7pm passed, rule says on
        let on_day = Manual {
            on: true,
            minutes_ago: 11 * H + 30,
        };
        assert!(is_on(&n, 19 * H + 30, p, Some(on_day)));
        // turned off at 7:30pm, now 8pm: holds
        assert!(!is_on(
            &n,
            20 * H,
            p,
            Some(Manual {
                on: false,
                minutes_ago: 30
            })
        ));
        // a day later, long gone
        assert!(is_on(
            &n,
            20 * H,
            p,
            Some(Manual {
                on: false,
                minutes_ago: 1440
            })
        ));
    }
}
