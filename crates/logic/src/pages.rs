//! Little Joey's Settings (design handover §7): the main page's own section (Children, Trackers and buttons, Night
//! look) in the family order, and those pages and Notifications, built from Plenty Core's rows. Every other page is
//! Plenty Core's.

use littlejoey::settings::Settings;
use plenty_ui::settings::make::{action, choice, note, opens, page, section, toggle};
use plenty_ui::settings::{ids, App, Page, Row, Value};

use crate::{fill, w};

/// Children.
pub const CHILDREN: &str = "lj_children";
/// Trackers and buttons.
pub const TRACKERS: &str = "lj_trackers";
/// Night look.
pub const NIGHT: &str = "lj_night";

/// The app, as Plenty Core's Settings sees it.
pub fn app() -> App {
    App {
        name: w("app_home_name"),
        description: w("lj_settings_line"),
        connect: true,
        other_sync: true,
        backups: true,
        bin: true,
        own: vec![section(
            Some(&w("app_home_name")),
            vec![
                opens(&w("lj_set_children"), "person", CHILDREN),
                opens(&w("lj_set_trackers"), "check", TRACKERS),
                opens(&w("lj_set_night"), "timer", NIGHT),
            ],
        )],
        notifications: true,
        permissions: true,
        advanced: false,
        help_page: Some("https://github.com/plentysoftware/little-joey#help".into()),
        version: crate::VERSION.into(),
        home_assistant: false,
        widgets: Vec::new(),
        bottom_bar: true,
        export: Default::default(),
    }
}

/// The crates and projects About thanks.
pub fn credits() -> Vec<String> {
    [
        "Plenty Core (GPL-3.0)",
        "Slint (GPL-3.0)",
        "jiff (MIT or Unlicense)",
        "serde and serde_json (MIT or Apache-2.0)",
        "csv (MIT or Unlicense)",
        "rusqlite and SQLite (MIT, public domain)",
        "WHO Child Growth Standards, from WHO's anthro package (GPL-3.0)",
        "Ideas from Huckleberry, Baby Daybook, Baby Buddy, Sprout, Talli, Nara and BabyTime (ideas only, no code)",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

fn t(s: &Settings, title: &str, key: &'static str, info: Option<&str>) -> Row {
    toggle(&w(title), info.map(w).as_deref(), key, s.bool(key), None)
}

/// Little Joey's own pages (and Notifications), or None for Plenty Core's.
pub fn own_page(id: &str, s: &Settings, children: &[(String, String)]) -> Option<Page> {
    Some(match id {
        CHILDREN => {
            let mut kids: Vec<Row> = children
                .iter()
                .map(|(_, name)| action(name, None, "lj_child", None, false))
                .collect();
            kids.push(action(
                &w("lj_add_child"),
                None,
                "lj_add_child",
                None,
                false,
            ));
            kids.push(action(
                &w("lj_add_on_way"),
                None,
                "lj_add_on_way",
                None,
                false,
            ));
            page(
                CHILDREN,
                &w("lj_set_children"),
                &w("lj_set_children_line"),
                vec![
                    section(None, kids),
                    section(
                        None,
                        vec![
                            choice(
                                &w("lj_show_age_as"),
                                None,
                                "children.ageFormat",
                                vec![
                                    (Value::Text("weeks".into()), w("lj_age_weeks_months")),
                                    (Value::Text("days".into()), w("lj_age_days_weeks_months")),
                                    (Value::Text("months".into()), w("lj_age_months_only")),
                                ],
                                Value::Text(s.text("children.ageFormat")),
                            ),
                            t(s, "lj_corrected_age", "children.correctedAge", None),
                            t(s, "lj_log_for_both", "children.logForBoth", None),
                        ],
                    ),
                ],
            )
        }
        TRACKERS => page(
            TRACKERS,
            &w("lj_set_trackers"),
            &w("lj_set_trackers_line"),
            vec![
                section(
                    Some(&w("lj_g_feeding_sleep")),
                    vec![
                        t(s, "lj_t_breast", "trackers.breast", None),
                        t(s, "lj_t_bottle", "trackers.bottle", None),
                        t(s, "lj_t_pump", "trackers.pump", None),
                        t(s, "lj_t_solids", "trackers.solids", None),
                        t(s, "lj_t_sleep", "trackers.sleep", None),
                    ],
                ),
                section(
                    Some(&w("lj_g_care_health")),
                    vec![
                        t(s, "lj_t_nappy", "trackers.nappy", None),
                        t(s, "lj_t_cloth", "trackers.cloth", None),
                        t(s, "lj_t_play", "trackers.play", None),
                        t(s, "lj_t_meds", "trackers.meds", None),
                        t(s, "lj_t_growth", "trackers.growth", None),
                        t(s, "lj_t_teething", "trackers.teething", None),
                    ],
                ),
                section(
                    Some(&w("lj_g_extras")),
                    vec![
                        t(s, "lj_t_moments", "trackers.moments", None),
                        t(s, "lj_t_before", "trackers.beforeBaby", None),
                        t(s, "lj_t_parents", "trackers.parents", None),
                        // Home Assistant on Today: held for 0.2.0, so its row isn't shown
                    ],
                ),
                section(
                    Some(&w("lj_g_buttons")),
                    vec![
                        choice(
                            &w("lj_hand"),
                            None,
                            "today.hand",
                            vec![
                                (Value::Text("right".into()), w("lj_right")),
                                (Value::Text("left".into()), w("lj_left")),
                            ],
                            Value::Text(s.text("today.hand")),
                        ),
                        t(s, "lj_gentle_vibration", "buttons.vibrate", None),
                        action(
                            &w("lj_nfc_stickers"),
                            Some(&w("lj_nfc_line")),
                            "lj_nfc",
                            None,
                            false,
                        ),
                    ],
                ),
            ],
        ),
        NIGHT => {
            let n = s.night();
            page(
                NIGHT,
                &w("lj_set_night"),
                &w("lj_set_night_line"),
                vec![
                    section(
                        None,
                        vec![
                            choice(
                                &w("lj_set_night"),
                                None,
                                "night.mode",
                                vec![
                                    (Value::Text("dark".into()), w("lj_night_when_dark")),
                                    (Value::Text("time".into()), w("lj_night_by_time")),
                                    (Value::Text("always".into()), w("lj_night_always")),
                                    (Value::Text("off".into()), w("lj_night_off")),
                                ],
                                Value::Text(s.text("night.mode")),
                            ),
                            action(
                                &w("lj_from"),
                                None,
                                "lj_night_from",
                                Some(&littlejoey::time::clock_of(n.from, false)),
                                false,
                            ),
                            action(
                                &w("lj_until"),
                                None,
                                "lj_night_until",
                                Some(&littlejoey::time::clock_of(n.until, false)),
                                false,
                            ),
                            t(
                                s,
                                "lj_follow_phone",
                                "night.followPhone",
                                Some("lj_follow_phone_info"),
                            ),
                            t(s, "lj_dimmer", "night.dim", None),
                            t(s, "lj_bigger_buttons", "night.bigButtons", None),
                            t(s, "lj_keep_on", "night.keepOn", None),
                        ],
                    ),
                    section(None, vec![note(&w("lj_night_note"))]),
                ],
            )
        }
        ids::NOTIFICATIONS => notifications(s, !children.is_empty()),
        _ => return None,
    })
}

/// Settings › Notifications (handover §7.9, with Declan's answer 4 of 16 Dec: Get Need a hand? straight away).
pub fn notifications(s: &Settings, shared: bool) -> Page {
    let gap = s.feed_gap();
    let gaps: Vec<(Value, String)> = std::iter::once((Value::Int(0), w("lj_off")))
        .chain(
            littlejoey::nudge::gap_choices()
                .into_iter()
                .map(|m| (Value::Int(m), littlejoey::time::span(m * 60_000))),
        )
        .collect();
    page(
        ids::NOTIFICATIONS,
        &w("plenty_section_notifications"),
        &w("lj_notif_line"),
        vec![
            section(
                Some(&w("lj_g_running")),
                vec![action(
                    &w("lj_n_timers"),
                    Some(&w("lj_n_timers_info")),
                    "lj_channel_timers",
                    None,
                    false,
                )],
            ),
            section(
                Some(&w("lj_g_family")),
                vec![
                    t(s, "lj_n_partner", "notify.partnerLogs", None),
                    t(s, "lj_n_help", "notify.help", None),
                    toggle(
                        &w("lj_n_help_now"),
                        Some(&w("lj_n_help_now_info")),
                        "notify.helpStraightAway",
                        s.help_straight_away(shared),
                        None,
                    ),
                    t(s, "lj_n_handover", "notify.handover", None),
                    t(
                        s,
                        "lj_n_only_on",
                        "notify.onlyWhenOn",
                        Some("lj_n_only_on_info"),
                    ),
                ],
            ),
            section(
                Some(&w("lj_g_reminders")),
                vec![
                    choice(
                        &w("lj_n_feed_gap"),
                        None,
                        "notify.feedGap",
                        gaps,
                        Value::Int(gap.unwrap_or(0)),
                    ),
                    t(s, "lj_n_formula", "notify.formulaHour", None),
                    t(
                        s,
                        "lj_n_medicines",
                        "notify.medicines",
                        Some("lj_n_medicines_info"),
                    ),
                    t(s, "lj_n_use_by", "notify.stashUseBy", None),
                    t(s, "lj_n_pump_parts", "notify.pumpParts", None),
                    t(s, "lj_n_tummy", "notify.tummy", None),
                    t(s, "lj_n_water", "notify.water", None),
                    t(s, "lj_n_check_in", "notify.checkIn", None),
                    t(s, "lj_n_low_stock", "notify.lowStock", None),
                    t(s, "lj_n_shift", "notify.shiftStart", None),
                ],
            ),
            section(
                Some(&w("lj_g_quiet")),
                vec![
                    // a choice of the usual nights (the row did nothing when tapped)
                    choice(
                        &w("lj_n_quiet"),
                        Some(&w("lj_n_quiet_info")),
                        "notify.quiet",
                        QUIET
                            .iter()
                            .map(|(from, until)| {
                                (
                                    Value::Text(quiet_key(*from, *until)),
                                    quiet_name(*from, *until),
                                )
                            })
                            .collect(),
                        Value::Text(
                            s.quiet()
                                .map(|q| quiet_key(q.from, q.until))
                                .unwrap_or_default(),
                        ),
                    ),
                    // On the lock screen (Plenty Core 0.33.0's lock-screen words): a baby's feeds and medicines stay
                    // off a locked phone if wanted
                    choice(
                        &w("lj_n_lock_screen"),
                        Some(&w("lj_n_lock_screen_info")),
                        littlejoey::settings::LOCK_SCREEN,
                        vec![
                            (Value::Text("everything".into()), w("lj_lock_everything")),
                            (Value::Text("words".into()), w("lj_lock_words_only")),
                            (Value::Text("nothing".into()), w("lj_lock_nothing")),
                        ],
                        Value::Text(s.lock_screen()),
                    ),
                    action(
                        &w("plenty_notifications_system"),
                        Some(&w("plenty_notifications_system_info")),
                        "android_notifications",
                        None,
                        false,
                    ),
                ],
            ),
        ],
    )
}

/// Quiet hours' choices: off, then the usual nights (from, until; minutes after midnight).
const QUIET: [(i32, i32); 5] = [
    (-1, -1),
    (21 * 60, 6 * 60),
    (22 * 60, 6 * 60),
    (22 * 60, 7 * 60),
    (23 * 60, 7 * 60),
];

fn quiet_key(from: i32, until: i32) -> String {
    if from < 0 {
        String::new()
    } else {
        format!("{from}-{until}")
    }
}

fn quiet_name(from: i32, until: i32) -> String {
    if from < 0 {
        return w("lj_off");
    }
    fill(
        "lj_child_line",
        &[
            &littlejoey::time::clock_of(from, false),
            &littlejoey::time::clock_of(until, false),
        ],
    )
}

/// A choice or switch made on one of Little Joey's pages, kept in its settings (`notify.feedGap` 0 is off).
pub fn set(s: &mut Settings, key: &str, v: &Value) -> bool {
    if !littlejoey::settings::defaults().contains_key(key) {
        return false;
    }
    let json = match v {
        // quiet hours: "from-until" in minutes, or "" for off
        Value::Text(t) if key == "notify.quiet" => match t.split_once('-') {
            Some((f, u)) => match (f.parse::<i64>(), u.parse::<i64>()) {
                (Ok(f), Ok(u)) => serde_json::json!({ "from": f, "until": u }),
                _ => serde_json::Value::Null,
            },
            None => serde_json::Value::Null,
        },
        Value::Bool(b) => serde_json::Value::Bool(*b),
        Value::Int(0) if key == "notify.feedGap" => serde_json::Value::Null,
        Value::Int(i) => serde_json::Value::from(*i),
        Value::Text(t) => serde_json::Value::String(t.clone()),
    };
    s.put(key, json);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_pages_build_and_switches_keep() {
        let mut s = Settings::default();
        for id in [CHILDREN, TRACKERS, NIGHT, ids::NOTIFICATIONS] {
            assert!(
                own_page(id, &s, &[("c1".into(), "Bub".into())]).is_some(),
                "{id}"
            );
        }
        assert!(own_page(ids::ABOUT, &s, &[]).is_none());
        assert!(set(&mut s, "trackers.solids", &Value::Bool(true)));
        assert!(s.bool("trackers.solids"));
        assert!(set(&mut s, "notify.feedGap", &Value::Int(180)));
        // quiet hours from their choice, and off again
        assert!(set(&mut s, "notify.quiet", &Value::Text("1320-360".into())));
        assert_eq!(s.quiet().map(|q| (q.from, q.until)), Some((1320, 360)));
        assert!(set(&mut s, "notify.quiet", &Value::Text(String::new())));
        assert!(s.quiet().is_none());
        assert_eq!(s.feed_gap(), Some(180));
        assert!(set(&mut s, "notify.feedGap", &Value::Int(0)));
        assert_eq!(s.feed_gap(), None);
        assert!(
            !set(&mut s, "plenty_bold", &Value::Bool(true)),
            "Plenty Core's own"
        );
    }

    #[test]
    fn stays_on_this_phone_names_every_phone_only_key() {
        let words = w("lj_stays_here").to_lowercase();
        for k in littlejoey::settings::PHONE_ONLY {
            let said = match *k {
                "nfc.stickers" => "nfc stickers",
                "widget.style" => "widgets",
                "notify.lockScreen" => "lock screen",
                other => other,
            };
            assert!(words.contains(said), "{k}");
        }
    }
}
