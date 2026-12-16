//! What the main screens and the running timer's notification show, in words (design handover 5.5, 5.8, 5.13,
//! 5.36). Plain data, so the screens only draw it.
//!
//! ```
//! use littlejoey::model::{Side, TimerType};
//! use littlejoey::view::timer_notice;
//! let t = littlejoey::timer::start("c1", TimerType::Breast, Some(Side::Left), 0, "p1", "Emily", "d");
//! let n = timer_notice(&t, "Bub", 8 * 60_000 + 42_000, "");
//! assert_eq!(n.title, "Feeding · Left");
//! assert_eq!(n.buttons.len(), 3);
//! ```

use jiff::tz::TimeZone;

use crate::age::{age_now, age_with_corrected, AgeFormat};
use crate::day::{awake_for, last_of, next_side, totals};
use crate::model::{Child, Entry, EntryType, Side, Status, Timer, TimerType};
use crate::settings::{Settings, Trackers};
use crate::time::{ago, clock, span, stopwatch};
use crate::words::{fill, w};

/// The words for a side.
pub fn side_word(s: Side) -> String {
    w(match s {
        Side::Left => "lj_left",
        Side::Right => "lj_right",
    })
}

/// A running timer's card on Today.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TimerCard {
    /// The timer's id.
    pub id: String,
    /// What it is ("Feeding · Left", "Asleep").
    pub title: String,
    /// Who started it, or the other side's time ("Right had 11m · Emily started it").
    pub line: String,
    /// The time running, large ("08:42").
    pub face: String,
    /// The one accent button: Woke for sleep, Done for anything else.
    pub done_label: String,
    /// Paused.
    pub paused: bool,
    /// A breastfeed (Switch shows).
    pub sided: bool,
    /// "Still running? Started 3:02am", when it's been going a long time.
    pub still: String,
}

/// One of Today's big tiles.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tile {
    /// `feed`, `sleep`, `nappy`, `pump`…
    pub key: String,
    /// Its name.
    pub title: String,
    /// Its first line ("Next side: Left").
    pub line: String,
    /// Its second line ("2h 14m ago").
    pub when: String,
}

/// Today, for one child.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Today {
    /// "Bub · 3 weeks old".
    pub child_line: String,
    /// Running timers (a feed and a sleep can run at once).
    pub timers: Vec<TimerCard>,
    /// The tiles.
    pub tiles: Vec<Tile>,
    /// "Today: 7 feeds · 540 mL · 13h 20m sleep · 9 nappies".
    pub totals: String,
    /// On the way: "Bub's here!" shows.
    pub on_the_way: bool,
}

fn timer_title(t: &Timer) -> String {
    match t.kind {
        TimerType::Breast => fill(
            "lj_feeding_side",
            &[&side_word(t.side.unwrap_or(Side::Left))],
        ),
        TimerType::Sleep => w("lj_asleep_in"),
        TimerType::Pump => w("lj_pumping"),
        TimerType::Tummy => w("lj_tummy"),
        TimerType::Bath => w("lj_bath"),
        TimerType::Contraction => w("lj_contraction"),
        TimerType::Custom => w("lj_your_own"),
    }
}

/// The card for a running timer at `now`.
/// `me` is the person on this phone: their own timers don't say who started them.
pub fn timer_card(t: &Timer, now: i64, tz: &TimeZone, me: &str) -> TimerCard {
    let mut line = Vec::new();
    if t.kind == TimerType::Breast {
        let (l, r) = t.side_totals(now);
        let (other, had) = match t.side.unwrap_or(Side::Left) {
            Side::Left => (Side::Right, r),
            Side::Right => (Side::Left, l),
        };
        if had > 0 {
            line.push(fill("lj_side_had", &[&side_word(other), &span(had)]));
        }
    }
    if t.is_paused() {
        line.push(w("lj_paused"));
    }
    if !t.started_by_name.is_empty() && t.started_by != me {
        line.push(fill("lj_started_by", &[&t.started_by_name]));
    }
    TimerCard {
        id: t.id.clone(),
        title: timer_title(t),
        line: line.join(" · "),
        face: stopwatch(t.elapsed(now)),
        done_label: w(if t.kind == TimerType::Sleep {
            "lj_woke"
        } else {
            "lj_done"
        }),
        paused: t.is_paused(),
        sided: t.kind == TimerType::Breast,
        still: if t.still_running(now) {
            fill("lj_still_running", &[&clock(t.started_at, tz, false)])
        } else {
            String::new()
        },
    }
}

/// The running timer's notification: title, words, buttons, and the moment its clock counts up from.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TimerNotice {
    /// "Feeding · Left".
    pub title: String,
    /// "Bub · Right had 11m · Emily started it".
    pub text: String,
    /// Up to three buttons: (id, words). Ids are `<action>:<timer id>`.
    pub buttons: Vec<(String, String)>,
    /// The clock counts up from here (none while paused).
    pub counts_from: Option<i64>,
}

/// The notification for a running timer (5.36): Switch side · Pause · Done for a breastfeed, Pause · Woke for sleep,
/// Pause · Done otherwise; Carry on in place of Pause while paused.
pub fn timer_notice(t: &Timer, child_name: &str, now: i64, me: &str) -> TimerNotice {
    let mut text = vec![child_name.to_string()];
    if t.kind == TimerType::Breast {
        let (l, r) = t.side_totals(now);
        let (other, had) = match t.side.unwrap_or(Side::Left) {
            Side::Left => (Side::Right, r),
            Side::Right => (Side::Left, l),
        };
        if had > 0 {
            text.push(fill("lj_side_had", &[&side_word(other), &span(had)]));
        }
    }
    if t.is_paused() {
        text.push(fmt_paused(t, now));
    } else if !t.started_by_name.is_empty() && t.started_by != me {
        text.push(fill("lj_started_by", &[&t.started_by_name]));
    }
    let mut buttons = Vec::new();
    if t.kind == TimerType::Breast {
        buttons.push((format!("switch:{}", t.id), w("lj_switch_side")));
    }
    if t.is_paused() {
        buttons.push((format!("resume:{}", t.id), w("lj_carry_on")));
    } else {
        buttons.push((format!("pause:{}", t.id), w("lj_pause")));
    }
    let done = if t.kind == TimerType::Sleep {
        "lj_woke"
    } else {
        "lj_done"
    };
    buttons.push((format!("done:{}", t.id), w(done)));
    TimerNotice {
        title: timer_title(t),
        text: text.join(" · "),
        buttons,
        counts_from: (!t.is_paused()).then(|| t.counts_from(now)),
    }
}

fn fmt_paused(t: &Timer, now: i64) -> String {
    format!("{} · {}", w("lj_paused"), stopwatch(t.elapsed(now)))
}

/// A notification button's id read back: (action, timer id).
pub fn read_button(id: &str) -> Option<(&str, &str)> {
    let (a, t) = id.split_once(':')?;
    matches!(a, "switch" | "pause" | "resume" | "done").then_some((a, t))
}

fn nappy_line(e: &Entry) -> String {
    w(match (e.is_wet(), e.is_dirty()) {
        (true, true) => "lj_last_both",
        (false, true) => "lj_last_dirty",
        (true, false) => "lj_last_wet",
        _ => "lj_last_dry",
    })
}

fn tile(key: &str, child: &str, entries: &[Entry], timers: &[Timer], now: i64) -> Tile {
    let none = w("lj_nothing_yet");
    let (title, line, last) = match key {
        "feed" => {
            let last = last_of(entries, child, &[EntryType::Breast, EntryType::Bottle]);
            (
                w("lj_feed"),
                fill("lj_next_side", &[&side_word(next_side(entries, child))]),
                last,
            )
        }
        "sleep" => {
            let asleep = timers
                .iter()
                .find(|t| t.child_id == child && t.kind == TimerType::Sleep);
            let line = match (asleep, awake_for(entries, child, now)) {
                (Some(t), _) => fill("lj_asleep_for", &[&span(t.elapsed(now))]),
                (None, Some(a)) => fill("lj_awake_for", &[&span(a)]),
                _ => String::new(),
            };
            (
                w("lj_sleep"),
                line,
                last_of(entries, child, &[EntryType::Sleep]),
            )
        }
        "nappy" => {
            let last = last_of(entries, child, &[EntryType::Nappy]);
            (
                w("lj_nappy"),
                last.map(nappy_line).unwrap_or_default(),
                last,
            )
        }
        "pump" => (
            w("lj_pump"),
            String::new(),
            last_of(entries, child, &[EntryType::Pump]),
        ),
        "bottle" => (
            w("lj_bottle"),
            String::new(),
            last_of(entries, child, &[EntryType::Bottle]),
        ),
        "tummy" => (
            w("lj_tummy"),
            String::new(),
            last_of(entries, child, &[EntryType::Tummy]),
        ),
        _ => (
            w("lj_solids"),
            String::new(),
            last_of(entries, child, &[EntryType::Solids]),
        ),
    };
    Tile {
        key: key.to_string(),
        title,
        line,
        when: last
            .map(|e| ago(e.end.unwrap_or(e.start).max(e.start), now))
            .unwrap_or(none),
    }
}

/// Today for `child` at `now`.
pub fn today(
    child: &Child,
    entries: &[Entry],
    timers: &[Timer],
    settings: &Settings,
    now: i64,
    tz: &TimeZone,
    me: &str,
) -> Today {
    let format = AgeFormat::from_key(&settings.text("children.ageFormat"));
    let on_the_way = child.status == Status::OnTheWay;
    let child_line = match (child.status, child.born) {
        (Status::OnTheWay, _) => fill(
            "lj_due_line",
            &[&child.name, child.due.as_deref().unwrap_or("")],
        ),
        (_, Some(born)) => {
            let real = age_now(born, now, tz, format);
            let days = (now - born).max(0) / crate::DAY;
            let words = if settings.bool("children.correctedAge") {
                age_with_corrected(days, child.weeks_at_birth, true, format)
            } else {
                real
            };
            fill("lj_child_line", &[&child.name, &words])
        }
        _ => child.name.clone(),
    };
    let on = Trackers::from(settings);
    let mut cards: Vec<&Timer> = timers.iter().filter(|t| t.child_id == child.id).collect();
    cards.sort_by_key(|t| t.started_at);
    let tiles = if on_the_way {
        Vec::new()
    } else {
        settings
            .tiles()
            .iter()
            .filter(|k| match k.as_str() {
                "feed" => on.breast || on.bottle,
                "sleep" => on.sleep,
                "nappy" => on.nappy,
                "pump" => on.pump,
                "bottle" => on.bottle,
                "tummy" => on.play,
                "solids" => on.solids,
                _ => false,
            })
            .map(|k| tile(k, &child.id, entries, timers, now))
            .collect()
    };
    let t = totals(entries, &child.id, crate::time::date_of(now, tz), tz, &on);
    let mut parts = Vec::new();
    if on.breast || on.bottle {
        parts.push(if t.feeds == 1 {
            w("lj_n_feeds_one")
        } else {
            fill("lj_n_feeds", &[&t.feeds.to_string()])
        });
        if on.bottle && t.ml > 0 {
            parts.push(fill("lj_n_ml", &[&t.ml.to_string()]));
        }
    }
    if on.sleep {
        parts.push(fill("lj_n_sleep", &[&span(t.sleep_ms)]));
    }
    if on.nappy {
        parts.push(if t.nappies == 1 {
            w("lj_n_nappies_one")
        } else {
            fill("lj_n_nappies", &[&t.nappies.to_string()])
        });
    }
    Today {
        child_line,
        timers: cards
            .into_iter()
            .map(|t| timer_card(t, now, tz, me))
            .collect(),
        tiles,
        totals: if on_the_way {
            String::new()
        } else {
            fill("lj_totals", &[&parts.join(" · ")])
        },
        on_the_way,
    }
}

/// A row on Timeline.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Row {
    /// The entry's id.
    pub id: String,
    /// "Sleep", "Feed · Left 10m · Right 9m", "Wet nappy".
    pub title: String,
    /// Its detail ("120 mL formula", "42m").
    pub detail: String,
    /// "3:02am · Emily".
    pub when: String,
    /// The day's label it sits under ("Today", "Yesterday", "Sat 12").
    pub day: String,
}

/// What an entry is called in a list.
pub fn entry_title(e: &Entry) -> String {
    match e.kind {
        EntryType::Breast => w("lj_breastfeed"),
        EntryType::Bottle => w("lj_bottle"),
        EntryType::Nappy => {
            let k = match (e.is_wet(), e.is_dirty()) {
                (true, true) => "lj_what_nappy_both",
                (false, true) => "lj_what_nappy_dirty",
                (true, false) => "lj_what_nappy_wet",
                _ => "lj_what_nappy_dry",
            };
            let s = w(k);
            let s = s.strip_prefix("a ").unwrap_or(&s).to_string();
            let mut c = s.chars();
            c.next()
                .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                .unwrap_or_default()
        }
        EntryType::Sleep => w("lj_sleep"),
        EntryType::Pump => w("lj_pump"),
        EntryType::Solids => w("lj_solids"),
        EntryType::Tummy => w("lj_tummy"),
        EntryType::Bath => w("lj_bath"),
        EntryType::Temperature => w("lj_temperature"),
        EntryType::Medicine => e.name.clone().unwrap_or_else(|| w("lj_medicine")),
        EntryType::Growth => w("lj_growth"),
        EntryType::Symptom => w("lj_symptom"),
        EntryType::First => e.name.clone().unwrap_or_else(|| w("lj_first")),
        EntryType::Contraction => w("lj_contraction"),
        EntryType::Kick => w("lj_kicks"),
        _ => w("lj_note"),
    }
}

/// An entry's detail line.
pub fn entry_detail(e: &Entry) -> String {
    let mut parts = Vec::new();
    match e.kind {
        EntryType::Breast => {
            let (l, r) = e.side_totals();
            if l > 0 {
                parts.push(format!("{} {}", side_word(Side::Left), span(l)));
            }
            if r > 0 {
                parts.push(format!("{} {}", side_word(Side::Right), span(r)));
            }
            if let Some(t) = e.top_up_ml.filter(|t| *t > 0) {
                parts.push(fill("lj_n_ml", &[&t.to_string()]));
            }
        }
        EntryType::Bottle => {
            if let Some(ml) = e.ml {
                parts.push(fill("lj_n_ml", &[&ml.to_string()]));
            }
            if let Some(m) = &e.milk {
                parts.push(w(&format!("lj_milk_{m}")));
            }
        }
        EntryType::Pump => {
            let ml = e.left_ml.unwrap_or(0) + e.right_ml.unwrap_or(0);
            if ml > 0 {
                parts.push(fill("lj_n_ml", &[&ml.to_string()]));
            }
        }
        EntryType::Temperature => {
            if let Some(t) = e.tenths_c {
                parts.push(format!("{}.{}°", t / 10, (t % 10).abs()));
            }
        }
        EntryType::Growth => {
            if let Some(g) = e.weight_g {
                parts.push(format!("{:.2} kg", g as f64 / 1000.0));
            }
        }
        _ => {}
    }
    if e.end.is_some() && e.kind != EntryType::Breast {
        parts.push(span(e.length()));
    }
    if let Some(n) = e.note.as_deref().filter(|n| !n.is_empty()) {
        parts.push(n.chars().take(60).collect());
    }
    parts.join(" · ")
}

/// The day label for a moment: Today, Yesterday, or "Sat 12".
pub fn day_label(ms: i64, now: i64, tz: &TimeZone) -> String {
    let (d, today) = (crate::time::date_of(ms, tz), crate::time::date_of(now, tz));
    if d == today {
        w("lj_tab_today")
    } else if Some(d) == today.yesterday().ok() {
        w("lj_yesterday")
    } else {
        crate::time::zoned(ms, tz).strftime("%a %-d").to_string()
    }
}

/// Timeline's rows for `child`, newest first, matching `search` (in titles, notes and names) when given.
pub fn timeline(entries: &[Entry], child: &str, now: i64, tz: &TimeZone, search: &str) -> Vec<Row> {
    let q = search.trim().to_lowercase();
    let mut v: Vec<&Entry> = entries.iter().filter(|e| e.child_id == child).collect();
    v.sort_by_key(|e| std::cmp::Reverse(e.start));
    v.into_iter()
        .map(|e| {
            let who = if e.by_name.is_empty() {
                String::new()
            } else {
                format!(" · {}", e.by_name)
            };
            Row {
                id: e.id.clone(),
                title: entry_title(e),
                detail: entry_detail(e),
                when: format!("{}{who}", clock(e.start, tz, false)),
                day: day_label(e.start, now, tz),
            }
        })
        .filter(|r| {
            q.is_empty()
                || r.title.to_lowercase().contains(&q)
                || r.detail.to_lowercase().contains(&q)
                || r.when.to_lowercase().contains(&q)
        })
        .collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use crate::model::Wet;
    use crate::timer::{start, Action};
    const M: i64 = 60_000;

    fn tz() -> TimeZone {
        TimeZone::get("Australia/Sydney").unwrap()
    }

    fn bub(born: i64) -> Child {
        Child {
            id: "c1".into(),
            name: "Bub".into(),
            born: Some(born),
            ..Child::default()
        }
    }

    #[test]
    fn today_with_a_running_feed_and_a_nappy() {
        let z = tz();
        let born = crate::time::at_minute(jiff::civil::Date::new(2026, 11, 25).unwrap(), 600, &z);
        let now = crate::time::at_minute(
            jiff::civil::Date::new(2026, 12, 16).unwrap(),
            3 * 60 + 12,
            &z,
        );
        let mut feed = start(
            "c1",
            TimerType::Breast,
            Some(Side::Left),
            now - 20 * M,
            "p2",
            "Emily",
            "d",
        );
        feed.id = "t1".into();
        feed.apply(Action::Switch, now - 9 * M, "d");
        let mut n = Entry::new("c1", EntryType::Nappy, now - 65 * M, "p2");
        n.wet = Some(Wet::Normal);
        let t = today(
            &bub(born),
            &[n],
            &[feed.clone()],
            &Settings::default(),
            now,
            &z,
            "",
        );
        assert_eq!(t.child_line, "Bub · 3 weeks old");
        assert_eq!(t.timers.len(), 1);
        assert_eq!(t.timers[0].title, "Feeding · Right");
        assert_eq!(t.timers[0].line, "Left had 11m · Emily started it");
        assert_eq!(t.timers[0].face, "20:00");
        assert_eq!(
            t.tiles.iter().map(|x| x.key.as_str()).collect::<Vec<_>>(),
            vec!["feed", "sleep", "nappy"]
        );
        assert_eq!(t.tiles[2].line, "Last one wet");
        assert_eq!(t.tiles[2].when, "1h 5m ago");
        assert_eq!(t.tiles[0].when, "Nothing yet");
        assert_eq!(t.totals, "Today: 0 feeds · 0m sleep · 1 nappy");
        let n = timer_notice(&feed, "Bub", now, "");
        assert_eq!(
            timer_notice(&feed, "Bub", now, "p2").text,
            "Bub · Left had 11m",
            "your own timer says nothing"
        );
        assert_eq!(n.text, "Bub · Left had 11m · Emily started it");
        assert_eq!(
            n.buttons[0],
            ("switch:t1".to_string(), "Switch side".to_string())
        );
        assert_eq!(n.counts_from, Some(now - 20 * M));
        assert_eq!(read_button("done:t1"), Some(("done", "t1")));
        assert_eq!(read_button("eat:t1"), None);
    }

    #[test]
    fn a_sleep_timer_says_woke_and_paused_shows() {
        let mut s = start("c1", TimerType::Sleep, None, 0, "p", "", "d");
        s.id = "s".into();
        s.apply(Action::Pause, 10 * M, "d");
        let n = timer_notice(&s, "Bub", 30 * M, "");
        assert_eq!(
            n.buttons.iter().map(|b| b.1.as_str()).collect::<Vec<_>>(),
            vec!["Carry on", "Woke"]
        );
        assert_eq!(n.counts_from, None);
        assert_eq!(n.text, "Bub · Paused · 10:00");
    }

    #[test]
    fn on_the_way_has_no_tiles() {
        let c = Child {
            id: "c1".into(),
            name: "Bub".into(),
            status: Status::OnTheWay,
            due: Some("2027-03-01".into()),
            ..Child::default()
        };
        let t = today(&c, &[], &[], &Settings::default(), 0, &tz(), "");
        assert!(t.on_the_way && t.tiles.is_empty());
        assert_eq!(t.child_line, "Bub · due 2027-03-01");
    }

    #[test]
    fn timeline_rows_and_search() {
        let z = tz();
        let now = crate::time::at_minute(jiff::civil::Date::new(2026, 12, 16).unwrap(), 600, &z);
        let mut b = Entry::new("c1", EntryType::Bottle, now - 60 * M, "p");
        b.id = "b".into();
        b.ml = Some(120);
        b.milk = Some("formula".into());
        b.by_name = "Emily".into();
        let mut m = Entry::new("c1", EntryType::Medicine, now - 24 * 60 * M, "p");
        m.id = "m".into();
        m.name = Some("Paracetamol (infant)".into());
        let rows = timeline(&[m.clone(), b.clone()], "c1", now, &z, "");
        assert_eq!(rows[0].title, "Bottle");
        assert_eq!(rows[0].detail, "120 mL · Formula");
        assert_eq!(rows[0].when, "9:00am · Emily");
        assert_eq!(rows[0].day, "Today");
        assert_eq!(rows[1].day, "Yesterday");
        let found = timeline(&[m, b], "c1", now, &z, "paracetamol");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "m");
    }
}
