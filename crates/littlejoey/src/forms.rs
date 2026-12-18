//! The short forms (design handover 5.10, 5.16 to 5.23): one Save pinned, each field checked, and what a saved form
//! becomes. Times are typed as `HH:MM` (empty: now) and days as `YYYY-MM-DD`; amounts in the family's units. Never a
//! dose suggestion: a medicine's "given" is the person's own words.
//!
//! ```
//! use littlejoey::forms::{form, save};
//! let f = form("temperature", None);
//! assert_eq!(f.fields[0].key, "temp");
//! ```

use std::collections::HashMap;

use jiff::tz::TimeZone;

use crate::act::Who;
use crate::model::{Child, EntryType, Fed, NightPlan, Pin, Place, Record, Shift, Status};
use crate::time::{at_minute, date_of};
use crate::words::{fill, w};

/// What a field is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    /// Words.
    Text,
    /// A number (decimals allowed).
    Number,
    /// One of `options`.
    Choice,
    /// On or off.
    Switch,
    /// A line of words, not a field.
    Note,
    /// A time of day (Plenty Core's time picker), `HH:MM`.
    Time,
    /// A photo from Android's photo picker (its hash once kept).
    Photo,
    /// A day (Android's date picker through Plenty Core, Standard §6.6), `YYYY-MM-DD`; days were typed before.
    Date,
}

impl FieldKind {
    /// Its number for the screen.
    pub fn code(self) -> i32 {
        match self {
            FieldKind::Text => 0,
            FieldKind::Number => 1,
            FieldKind::Choice => 2,
            FieldKind::Switch => 3,
            FieldKind::Note => 4,
            FieldKind::Time => 5,
            FieldKind::Photo => 6,
            FieldKind::Date => 7,
        }
    }
}

/// One field.
#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    /// Its key in the answers.
    pub key: String,
    /// Its words.
    pub label: String,
    /// What it is.
    pub kind: FieldKind,
    /// A choice's options: (value, words).
    pub options: Vec<(String, String)>,
    /// Its value now (a switch: "on" or ""; a choice: the option's value).
    pub value: String,
    /// A hint in the box.
    pub hint: String,
}

/// A form.
#[derive(Debug, Clone, PartialEq)]
pub struct Form {
    /// Which form.
    pub id: String,
    /// Its title.
    pub title: String,
    /// Its fields.
    pub fields: Vec<Field>,
}

fn f(key: &str, label: &str, kind: FieldKind, value: &str) -> Field {
    Field {
        key: key.into(),
        label: w(label),
        kind,
        options: Vec::new(),
        value: value.into(),
        hint: String::new(),
    }
}

fn hint(mut x: Field, h: &str) -> Field {
    x.hint = h.into();
    x
}

fn choice(key: &str, label: &str, opts: &[(&str, &str)], value: &str) -> Field {
    Field {
        key: key.into(),
        label: w(label),
        kind: FieldKind::Choice,
        options: opts.iter().map(|(v, l)| (v.to_string(), w(l))).collect(),
        value: value.into(),
        hint: String::new(),
    }
}

fn time_field() -> Field {
    f("time", "lj_time", FieldKind::Time, "")
}

fn photo_field() -> Field {
    f("photo", "lj_photo", FieldKind::Photo, "")
}

/// A time field moved by the picker: `which` 0 the hour, 1 the minutes (5 at a time), by `by` steps; an empty value
/// starts from `now_minute`.
pub fn step_time(value: &str, now_minute: i32, which: i32, by: i32) -> String {
    let m = minutes(value).unwrap_or(now_minute);
    let step = if which == 0 { 60 * by } else { 5 * by };
    let m = (m + step).rem_euclid(1440);
    format!("{:02}:{:02}", m / 60, m % 60)
}

/// A time field moved to the morning or the afternoon.
pub fn set_half(value: &str, now_minute: i32, pm: bool) -> String {
    let m = minutes(value).unwrap_or(now_minute);
    let m = match (pm, m >= 720) {
        (true, false) => m + 720,
        (false, true) => m - 720,
        _ => m,
    };
    format!("{:02}:{:02}", m / 60, m % 60)
}

fn note_field() -> Field {
    f("note", "lj_note", FieldKind::Text, "")
}

/// The form `id`; `child` fills a child's own forms (its page, Bub's here!).
pub fn form(id: &str, child: Option<&Child>) -> Form {
    let c = child.cloned().unwrap_or_default();
    let (title, fields) = match id {
        "temperature" => (
            "lj_temperature",
            vec![
                hint(f("temp", "lj_temp_c", FieldKind::Number, ""), "37.0"),
                choice(
                    "method",
                    "lj_how_taken",
                    &[
                        ("arm", "lj_m_arm"),
                        ("ear", "lj_m_ear"),
                        ("forehead", "lj_m_forehead"),
                        ("mouth", "lj_m_mouth"),
                        ("bottom", "lj_m_bottom"),
                    ],
                    "arm",
                ),
                time_field(),
                note_field(),
            ],
        ),
        "medicine" => (
            "lj_medicine",
            vec![
                f("name", "lj_medicine_name", FieldKind::Text, ""),
                hint(
                    f("given", "lj_what_given", FieldKind::Text, ""),
                    &w("lj_medicine_given_info"),
                ),
                time_field(),
                note_field(),
                f("", "lj_medicine_never", FieldKind::Note, ""),
            ],
        ),
        "growth" => (
            "lj_growth",
            vec![
                hint(f("weight", "lj_weight_kg", FieldKind::Number, ""), "4.12"),
                hint(f("length", "lj_length_cm", FieldKind::Number, ""), "54.5"),
                hint(f("head", "lj_head_cm", FieldKind::Number, ""), "37.0"),
                f("day", "lj_day", FieldKind::Date, ""),
            ],
        ),
        "symptom" => (
            "lj_symptom",
            vec![
                f("what", "lj_what", FieldKind::Text, ""),
                time_field(),
                note_field(),
            ],
        ),
        "first" => (
            "lj_first",
            vec![
                f("what", "lj_what", FieldKind::Text, ""),
                f("day", "lj_day", FieldKind::Date, ""),
                note_field(),
                photo_field(),
            ],
        ),
        "journal" => (
            "lj_journal",
            vec![f("note", "lj_note", FieldKind::Text, ""), photo_field()],
        ),
        "teeth" => (
            "lj_teeth",
            vec![
                f("what", "lj_which_tooth", FieldKind::Text, ""),
                f("day", "lj_day", FieldKind::Date, ""),
            ],
        ),
        "potty" => (
            "lj_potty",
            vec![
                choice(
                    "what",
                    "lj_what",
                    &[
                        ("wee", "lj_potty_wee"),
                        ("poo", "lj_potty_poo"),
                        ("tried", "lj_potty_tried"),
                    ],
                    "wee",
                ),
                time_field(),
            ],
        ),
        "settle" => (
            "lj_helped_settle",
            vec![
                f("note", "lj_what_helped", FieldKind::Text, ""),
                time_field(),
            ],
        ),
        "note" => (
            "lj_note",
            vec![f("note", "lj_note", FieldKind::Text, ""), time_field()],
        ),
        "vaccine" => (
            "lj_vaccines",
            vec![
                f("what", "lj_vaccine_name", FieldKind::Text, ""),
                f("batch", "lj_batch", FieldKind::Text, ""),
                f("reaction", "lj_reaction", FieldKind::Text, ""),
                f("day", "lj_day", FieldKind::Date, ""),
            ],
        ),
        "visit" => (
            "lj_visits",
            vec![
                f("what", "lj_what", FieldKind::Text, ""),
                f("where", "lj_where", FieldKind::Text, ""),
                f("day", "lj_day", FieldKind::Date, ""),
                time_field(),
            ],
        ),
        "pump" => (
            "lj_pump",
            vec![
                f("left", "lj_left_ml", FieldKind::Number, ""),
                f("right", "lj_right_ml", FieldKind::Number, ""),
                time_field(),
                f("stash", "lj_to_stash", FieldKind::Switch, ""),
            ],
        ),
        "solids" => (
            "lj_solids",
            vec![
                f("what", "lj_foods", FieldKind::Text, ""),
                f("reaction", "lj_reaction", FieldKind::Text, ""),
                f("liked", "lj_liked", FieldKind::Switch, ""),
                time_field(),
            ],
        ),
        "tummy" => (
            "lj_tummy",
            vec![
                f("minutes", "lj_minutes", FieldKind::Number, ""),
                time_field(),
            ],
        ),
        "nappy" => (
            "lj_nappy",
            vec![
                choice(
                    "wet",
                    "lj_how_wet",
                    &[
                        ("none", "lj_wet_none"),
                        ("bit", "lj_wet_bit"),
                        ("normal", "lj_wet_normal"),
                        ("heavy", "lj_wet_heavy"),
                    ],
                    "normal",
                ),
                f("dirty", "lj_dirty", FieldKind::Switch, ""),
                choice(
                    "colour",
                    "lj_nappy_colour",
                    &[
                        ("", "lj_colour_not_noted"),
                        ("yellow", "lj_colour_yellow"),
                        ("green", "lj_colour_green"),
                        ("brown", "lj_colour_brown"),
                        ("dark", "lj_colour_dark"),
                    ],
                    "",
                ),
                f("rash", "lj_rash", FieldKind::Switch, ""),
                f("cream", "lj_cream_on", FieldKind::Switch, ""),
                time_field(),
                note_field(),
            ],
        ),
        "stash" => (
            "lj_add_stash",
            vec![
                f("ml", "lj_ml", FieldKind::Number, ""),
                choice(
                    "place",
                    "lj_where",
                    &[("fridge", "lj_fridge"), ("freezer", "lj_freezer")],
                    "freezer",
                ),
                f("day", "lj_pumped_day", FieldKind::Date, ""),
            ],
        ),
        "stock" => (
            "lj_add_stock",
            vec![
                choice(
                    "what",
                    "lj_what",
                    &[
                        ("nappies", "lj_stock_nappies"),
                        ("wipes", "lj_stock_wipes"),
                        ("cream", "lj_stock_cream"),
                        ("formula", "lj_stock_formula"),
                    ],
                    "nappies",
                ),
                f("count", "lj_count", FieldKind::Number, ""),
                f("lowAt", "lj_low_at", FieldKind::Number, "10"),
            ],
        ),
        "info" => (
            "lj_key_info",
            vec![
                f("gp", "lj_gp", FieldKind::Text, ""),
                f("allergies", "lj_allergies", FieldKind::Text, ""),
                f("contacts", "lj_contacts", FieldKind::Text, ""),
                note_field(),
            ],
        ),
        "pin" => (
            "lj_pin_tonight",
            vec![f("text", "lj_note", FieldKind::Text, "")],
        ),
        "nightplan" => (
            "lj_night_shifts",
            vec![
                hint(
                    f("firstFrom", "lj_first_from", FieldKind::Text, "19:00"),
                    "HH:MM",
                ),
                hint(
                    f("firstUntil", "lj_first_until", FieldKind::Text, "03:00"),
                    "HH:MM",
                ),
                hint(
                    f("secondUntil", "lj_second_until", FieldKind::Text, "07:00"),
                    "HH:MM",
                ),
                f("", "lj_shifts_note", FieldKind::Note, ""),
            ],
        ),
        "bubshere" => (
            "lj_welcome",
            vec![
                f("", "lj_welcome_line", FieldKind::Note, ""),
                f("name", "lj_name", FieldKind::Text, &c.name),
                f("day", "lj_born", FieldKind::Date, ""),
                time_field(),
                hint(f("weight", "lj_weight_kg", FieldKind::Number, ""), "3.40"),
                hint(f("length", "lj_length_cm", FieldKind::Number, ""), "50.0"),
                hint(f("head", "lj_head_cm", FieldKind::Number, ""), "35.0"),
            ],
        ),
        _ => (
            "lj_set_children",
            vec![
                f("name", "lj_name", FieldKind::Text, &c.name),
                hint(
                    f(
                        "weeks",
                        "lj_weeks_at_birth",
                        FieldKind::Number,
                        &c.weeks_at_birth.map(|x| x.to_string()).unwrap_or_default(),
                    ),
                    "40",
                ),
                hint(
                    f(
                        "weight",
                        "lj_birth_weight_kg",
                        FieldKind::Number,
                        &c.birth_weight_g
                            .map(|g| format!("{:.2}", g as f64 / 1000.0))
                            .unwrap_or_default(),
                    ),
                    "3.40",
                ),
                choice(
                    "sex",
                    "lj_chart_for",
                    &[("boy", "lj_boy"), ("girl", "lj_girl"), ("", "lj_leave_out")],
                    c.chart_sex.as_deref().unwrap_or(""),
                ),
                {
                    let mut fed = choice(
                        "fed",
                        "lj_how_fed",
                        &[
                            ("breast", "lj_fed_breast"),
                            ("bottle", "lj_fed_bottle"),
                            ("both", "lj_fed_both"),
                        ],
                        match c.fed {
                            Fed::Breast => "breast",
                            Fed::Bottle => "bottle",
                            Fed::Both => "both",
                        },
                    );
                    // The child's own name, not first open's "Bub".
                    if !c.name.trim().is_empty() {
                        fed.label = fill("lj_how_is_fed", &[c.name.trim()]);
                    }
                    fed
                },
            ],
        ),
    };
    // A child's own form is titled with their name (one child, not "Children"), apart from their page's title.
    let title = match title {
        "lj_set_children" if !c.name.trim().is_empty() => fill("lj_about_child", &[c.name.trim()]),
        "lj_set_children" => w("lj_a_child"),
        t => w(t),
    };
    Form {
        id: id.into(),
        title,
        fields,
    }
}

/// What a saved form becomes: records to keep, each with its id if it changes one that's there (else a new one).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Saved {
    /// The records.
    pub records: Vec<(Option<String>, Record)>,
}

fn num(a: &HashMap<String, String>, k: &str, lo: f64, hi: f64) -> Result<Option<f64>, String> {
    let t = a
        .get(k)
        .map(|s| s.trim().replace(',', "."))
        .unwrap_or_default();
    if t.is_empty() {
        return Ok(None);
    }
    match t.parse::<f64>() {
        Ok(v) if v.is_finite() && (lo..=hi).contains(&v) => Ok(Some(v)),
        _ => Err(w("lj_check_number")),
    }
}

fn text(a: &HashMap<String, String>, k: &str) -> Option<String> {
    a.get(k)
        .map(|s| s.trim().chars().take(2000).collect::<String>())
        .filter(|s| !s.is_empty())
}

/// A time of day typed as `H:MM` or `HH:MM`, in minutes.
pub fn minutes(t: &str) -> Option<i32> {
    let (h, m) = t.trim().split_once(':')?;
    let (h, m): (i32, i32) = (h.trim().parse().ok()?, m.trim().parse().ok()?);
    ((0..24).contains(&h) && (0..60).contains(&m)).then_some(h * 60 + m)
}

/// When: the typed day (else today) at the typed time (else now, or midday for a day alone).
fn when(a: &HashMap<String, String>, now: i64, tz: &TimeZone) -> Result<i64, String> {
    let day_t = text(a, "day");
    let time_t = text(a, "time");
    if day_t.is_none() && time_t.is_none() {
        return Ok(now);
    }
    let d = match day_t {
        Some(t) => t
            .parse::<jiff::civil::Date>()
            .map_err(|_| w("lj_check_day"))?,
        None => date_of(now, tz),
    };
    let m = match time_t {
        Some(t) => minutes(&t).ok_or_else(|| w("lj_check_time"))?,
        None => 12 * 60,
    };
    Ok(at_minute(d, m, tz))
}

fn on(a: &HashMap<String, String>, k: &str) -> bool {
    a.get(k).is_some_and(|v| v == "on")
}

/// The form that changes something already logged (the timeline's and Today's Change): its day and time, when it
/// ended, how much, wet or dirty, and the note, as far as the entry has them. Id `edit`.
pub fn edit_form(e: &crate::model::Entry, tz: &TimeZone) -> (Form, HashMap<String, String>) {
    use crate::model::EntryType as T;
    let clock = |ms: i64| {
        let z = crate::time::zoned(ms, tz);
        format!("{:02}:{:02}", z.hour(), z.minute())
    };
    let mut fields = vec![
        f("day", "lj_day", FieldKind::Date, ""),
        f("time", "lj_time", FieldKind::Time, ""),
    ];
    let mut a: HashMap<String, String> = HashMap::new();
    a.insert("day".into(), date_of(e.start, tz).to_string());
    a.insert("time".into(), clock(e.start));
    if let Some(end) = e.end {
        fields.push(f("end", "lj_ended", FieldKind::Time, ""));
        a.insert("end".into(), clock(end));
    }
    if e.ml.is_some() || matches!(e.kind, T::Bottle | T::Pump) {
        fields.push(hint(f("ml", "lj_amount_ml", FieldKind::Number, ""), "120"));
        a.insert("ml".into(), e.ml.map(|m| m.to_string()).unwrap_or_default());
    }
    if e.kind == T::Nappy {
        fields.push(choice(
            "wet",
            "lj_how_wet",
            &[
                ("none", "lj_wet_none"),
                ("bit", "lj_wet_bit"),
                ("normal", "lj_wet_normal"),
                ("heavy", "lj_wet_heavy"),
            ],
            "",
        ));
        a.insert(
            "wet".into(),
            match e.wet {
                Some(crate::model::Wet::Bit) => "bit",
                Some(crate::model::Wet::Normal) => "normal",
                Some(crate::model::Wet::Heavy) => "heavy",
                _ => "none",
            }
            .into(),
        );
        fields.push(f("dirty", "lj_dirty", FieldKind::Switch, ""));
        a.insert(
            "dirty".into(),
            if e.dirty == Some(true) { "on" } else { "off" }.into(),
        );
    }
    fields.push(note_field());
    a.insert("note".into(), e.note.clone().unwrap_or_default());
    (
        Form {
            id: "edit".into(),
            title: w("lj_change_entry"),
            fields,
        },
        a,
    )
}

/// The edit form's answers put into the entry (its id, who logged it and its kind stay).
pub fn apply_edit(
    e: &mut crate::model::Entry,
    a: &HashMap<String, String>,
    now: i64,
    tz: &TimeZone,
) -> Result<(), String> {
    let start = when(a, now, tz)?;
    if let Some(end_t) = text(a, "end") {
        let m = minutes(&end_t).ok_or_else(|| w("lj_check_time"))?;
        let mut end = at_minute(date_of(start, tz), m, tz);
        // ended after midnight
        if end < start {
            end += crate::DAY;
        }
        e.end = Some(end);
    }
    e.start = start;
    if a.contains_key("ml") {
        e.ml = num(a, "ml", 0.0, 2000.0)?.map(|v| v.round() as i64);
    }
    if let Some(wet) = text(a, "wet") {
        e.wet = match wet.as_str() {
            "bit" => Some(crate::model::Wet::Bit),
            "normal" => Some(crate::model::Wet::Normal),
            "heavy" => Some(crate::model::Wet::Heavy),
            _ => Some(crate::model::Wet::None),
        };
    }
    if a.contains_key("dirty") {
        e.dirty = Some(on(a, "dirty"));
    }
    e.note = text(a, "note");
    Ok(())
}

/// Saves form `id` with the answers `a` (key → value) for `child`. A problem comes back in plain words.
pub fn save(
    id: &str,
    a: &HashMap<String, String>,
    child: &Child,
    who: &Who,
    now: i64,
    tz: &TimeZone,
    rules: &crate::stash::UseBy,
) -> Result<Saved, String> {
    let at = when(a, now, tz)?;
    let mut e = crate::act::moment(&child.id, EntryType::Note, at, who);
    let mut out = Saved::default();
    let needs = |o: Option<String>| o.ok_or_else(|| w("lj_fill_in"));
    match id {
        "temperature" => {
            e.kind = EntryType::Temperature;
            let t = num(a, "temp", 30.0, 45.0)?.ok_or_else(|| w("lj_fill_in"))?;
            e.tenths_c = Some((t * 10.0).round() as i64);
            e.method = text(a, "method");
        }
        "medicine" => {
            e.kind = EntryType::Medicine;
            e.name = Some(needs(text(a, "name"))?);
            e.given = text(a, "given");
        }
        "growth" => {
            e.kind = EntryType::Growth;
            e.weight_g = num(a, "weight", 0.3, 60.0)?.map(|kg| (kg * 1000.0).round() as i64);
            e.length_mm = num(a, "length", 20.0, 150.0)?.map(|cm| (cm * 10.0).round() as i64);
            e.head_mm = num(a, "head", 20.0, 70.0)?.map(|cm| (cm * 10.0).round() as i64);
            if e.weight_g.is_none() && e.length_mm.is_none() && e.head_mm.is_none() {
                return Err(w("lj_fill_in"));
            }
        }
        "symptom" | "first" | "vaccine" | "visit" | "teeth" | "potty" => {
            e.kind = match id {
                "symptom" => EntryType::Symptom,
                "first" => EntryType::First,
                "teeth" => EntryType::Teeth,
                "potty" => EntryType::Potty,
                "vaccine" => EntryType::Vaccine,
                _ => EntryType::Visit,
            };
            e.name = Some(needs(text(a, "what"))?);
            for k in ["batch", "reaction", "where"] {
                if let Some(v) = text(a, k) {
                    e.extra.insert(k.into(), serde_json::Value::String(v));
                }
            }
        }
        "journal" | "note" | "settle" => {
            if id == "settle" {
                e.name = Some(w("lj_helped_settle"));
            }
            e.kind = if id == "journal" {
                EntryType::Journal
            } else {
                EntryType::Note
            };
            e.note = Some(needs(text(a, "note"))?);
        }
        "pump" => {
            e.kind = EntryType::Pump;
            e.left_ml = num(a, "left", 0.0, 1000.0)?.map(|v| v.round() as i64);
            e.right_ml = num(a, "right", 0.0, 1000.0)?.map(|v| v.round() as i64);
            let ml = e.left_ml.unwrap_or(0) + e.right_ml.unwrap_or(0);
            if ml == 0 {
                return Err(w("lj_fill_in"));
            }
            if on(a, "stash") {
                out.records.push((
                    None,
                    Record::Stash(crate::stash::new_bag(ml, Place::Fridge, at, rules)),
                ));
            }
        }
        "solids" => {
            e.kind = EntryType::Solids;
            e.name = Some(needs(text(a, "what"))?);
            if let Some(r) = text(a, "reaction") {
                e.extra
                    .insert("reaction".into(), serde_json::Value::String(r));
            }
            e.extra
                .insert("liked".into(), serde_json::Value::Bool(on(a, "liked")));
        }
        "nappy" => {
            e.kind = EntryType::Nappy;
            e.wet = Some(match a.get("wet").map(String::as_str) {
                Some("none") => crate::model::Wet::None,
                Some("bit") => crate::model::Wet::Bit,
                Some("heavy") => crate::model::Wet::Heavy,
                _ => crate::model::Wet::Normal,
            });
            e.dirty = Some(on(a, "dirty"));
            e.colour = text(a, "colour");
            for k in ["rash", "cream"] {
                if on(a, k) {
                    e.extra.insert(k.into(), serde_json::Value::Bool(true));
                }
            }
        }
        "tummy" => {
            e.kind = EntryType::Tummy;
            let m = num(a, "minutes", 1.0, 240.0)?.ok_or_else(|| w("lj_fill_in"))?;
            e.end = Some(at + (m * 60_000.0) as i64);
        }
        "stash" => {
            let ml = num(a, "ml", 1.0, 1000.0)?.ok_or_else(|| w("lj_fill_in"))? as i64;
            let place = if a.get("place").map(String::as_str) == Some("fridge") {
                Place::Fridge
            } else {
                Place::Freezer
            };
            out.records.push((
                None,
                Record::Stash(crate::stash::new_bag(ml, place, at, rules)),
            ));
            return Ok(out);
        }
        "stock" => {
            let what = text(a, "what").unwrap_or_else(|| "nappies".into());
            let count = num(a, "count", 0.0, 100_000.0)?.unwrap_or(0.0) as i64;
            let low = num(a, "lowAt", 0.0, 100_000.0)?.unwrap_or(0.0) as i64;
            out.records.push((
                None,
                Record::Other(
                    "stock".into(),
                    serde_json::json!({"what": what, "count": count, "lowAt": low}),
                ),
            ));
            return Ok(out);
        }
        "info" => {
            let mut v = serde_json::json!({"childId": child.id});
            for k in ["gp", "allergies", "contacts", "note"] {
                if let (Some(t), Some(o)) = (text(a, k), v.as_object_mut()) {
                    o.insert(
                        if k == "note" {
                            "notes".into()
                        } else {
                            k.into()
                        },
                        serde_json::Value::String(t),
                    );
                }
            }
            out.records.push((
                Some(format!("info-{}", child.id)),
                Record::Other("info".into(), v),
            ));
            return Ok(out);
        }
        "pin" => {
            let p = Pin {
                child_id: child.id.clone(),
                text: needs(text(a, "text"))?,
                until: now + 16 * crate::HOUR,
                by_name: who.name.clone(),
                ..Pin::default()
            };
            out.records.push((None, Record::Pin(p)));
            return Ok(out);
        }
        "nightplan" => {
            let m = |k: &str| {
                a.get(k)
                    .and_then(|t| minutes(t))
                    .ok_or_else(|| w("lj_check_time"))
            };
            let (from, mid, until) = (m("firstFrom")?, m("firstUntil")?, m("secondUntil")?);
            let other = a.get("other").cloned().unwrap_or_default();
            let mut shifts = vec![Shift {
                person_id: who.id.clone(),
                from,
                until: mid,
            }];
            if !other.is_empty() {
                shifts.push(Shift {
                    person_id: other,
                    from: mid,
                    until,
                });
            }
            let plan = NightPlan {
                child_ids: vec![child.id.clone()],
                shifts,
                ..NightPlan::default()
            };
            out.records
                .push((Some("nightplan".into()), Record::NightPlan(plan)));
            return Ok(out);
        }
        "bubshere" | "child" => {
            let mut c = child.clone();
            if let Some(n) = text(a, "name") {
                c.name = n.chars().take(60).collect();
            }
            if id == "bubshere" {
                c.status = Status::Born;
                c.born = Some(at);
                c.due = None;
            }
            if let Some(kg) = num(a, "weight", 0.3, 10.0)? {
                c.birth_weight_g = Some((kg * 1000.0).round() as i64);
            }
            if let Some(cm) = num(a, "length", 20.0, 70.0)? {
                c.birth_length_mm = Some((cm * 10.0).round() as i64);
            }
            if let Some(cm) = num(a, "head", 20.0, 50.0)? {
                c.birth_head_mm = Some((cm * 10.0).round() as i64);
            }
            if let Some(wk) = num(a, "weeks", 20.0, 44.0)? {
                c.weeks_at_birth = Some(wk);
            }
            if let Some(s) = a.get("sex") {
                c.chart_sex = Some(s.clone()).filter(|s| s == "boy" || s == "girl");
            }
            if let Some(fed) = a.get("fed") {
                c.fed = match fed.as_str() {
                    "breast" => Fed::Breast,
                    "bottle" => Fed::Bottle,
                    _ => Fed::Both,
                };
            }
            out.records.push((Some(child.id.clone()), Record::Child(c)));
            if id == "bubshere" {
                let mut hello = crate::act::moment(&child.id, EntryType::First, at, who);
                hello.name = Some(w("lj_hello_world"));
                out.records.push((None, Record::Entry(hello)));
            }
            return Ok(out);
        }
        _ => return Err(w("lj_fill_in")),
    }
    if let Some(hash) =
        text(a, "photo").filter(|h| plenty_model::source::FileHash::parse(h).is_some())
    {
        e.photo_hashes = vec![hash];
    }
    if let Some(n) = text(a, "note") {
        if e.kind != EntryType::Journal && e.kind != EntryType::Note {
            e.note = Some(n);
        }
    }
    out.records.push((None, Record::Entry(e)));
    Ok(out)
}

/// A child's share from the share sheet's choices: each person's level (0 not shared, 1 view only, 2 can edit, 3 log
/// only), written as Plenty Connect keeps it.
pub fn child_share(rights: &[(String, i32)]) -> String {
    use plenty_model::share::{with_log, Kind, Right, Share};
    let people: Vec<(String, Right)> = rights
        .iter()
        .filter_map(|(p, r)| match r {
            1 => Some((p.clone(), Right::View)),
            2 => Some((p.clone(), Right::Edit)),
            _ => None,
        })
        .collect();
    let log: Vec<String> = rights
        .iter()
        .filter(|(_, r)| *r == 3)
        .map(|(p, _)| p.clone())
        .collect();
    let s = if people.is_empty() {
        Share::private()
    } else {
        Share {
            kind: Kind::People,
            view: people.iter().all(|(_, r)| *r == Right::View),
            people,
        }
    };
    with_log(&s, &log)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]
mod tests {
    use super::*;

    fn tz() -> TimeZone {
        TimeZone::get("Australia/Sydney").unwrap()
    }

    fn ans(v: &[(&str, &str)]) -> HashMap<String, String> {
        v.iter()
            .map(|(k, x)| (k.to_string(), x.to_string()))
            .collect()
    }

    #[test]
    fn every_form_has_its_words() {
        for id in [
            "temperature",
            "medicine",
            "growth",
            "symptom",
            "first",
            "journal",
            "note",
            "vaccine",
            "visit",
            "pump",
            "solids",
            "tummy",
            "nappy",
            "stash",
            "stock",
            "info",
            "pin",
            "nightplan",
            "bubshere",
            "child",
            "teeth",
            "potty",
            "settle",
        ] {
            let f = form(id, None);
            assert!(!f.title.starts_with("lj_"), "{id}");
            for x in &f.fields {
                assert!(!x.label.starts_with("lj_"), "{id}: {}", x.label);
                for (_, o) in &x.options {
                    assert!(!o.starts_with("lj_"), "{id}: {o}");
                }
            }
        }
    }

    #[test]
    fn a_logged_entry_is_changed_in_its_form() {
        let z = tz();
        let who = Who {
            id: "p1".into(),
            name: "Emily".into(),
            device: "d".into(),
        };
        // a nappy at 1:00 am Sydney time, wet, then changed to 2:30 am, heavy and dirty, with a note
        let at = 1_797_000_000_000;
        let mut e = crate::act::moment("c1", EntryType::Nappy, at, &who);
        e.wet = Some(crate::model::Wet::Normal);
        let (f, mut a) = edit_form(&e, &z);
        assert_eq!(f.id, "edit");
        assert!(f
            .fields
            .iter()
            .any(|x| x.key == "day" && x.kind == FieldKind::Date));
        assert_eq!(a.get("wet").map(String::as_str), Some("normal"));
        a.insert("time".into(), "02:30".into());
        a.insert("wet".into(), "heavy".into());
        a.insert("dirty".into(), "on".into());
        a.insert("note".into(), "after the bath".into());
        apply_edit(&mut e, &a, at, &z).unwrap();
        assert_eq!(crate::time::minute_of_day(e.start, &z), 150);
        assert_eq!(e.wet, Some(crate::model::Wet::Heavy));
        assert_eq!(e.dirty, Some(true));
        assert_eq!(e.note.as_deref(), Some("after the bath"));
        // a bottle's amount, and a time that isn't one
        let mut b = crate::act::moment("c1", EntryType::Bottle, at, &who);
        b.ml = Some(120);
        let (_, mut a) = edit_form(&b, &z);
        a.insert("ml".into(), "150".into());
        apply_edit(&mut b, &a, at, &z).unwrap();
        assert_eq!(b.ml, Some(150));
        a.insert("time".into(), "25:99".into());
        assert!(apply_edit(&mut b, &a, at, &z).is_err());
    }

    #[test]
    fn saving_checks_values_and_makes_records() {
        let c = Child {
            id: "c1".into(),
            name: "Bub".into(),
            status: Status::OnTheWay,
            ..Child::default()
        };
        let who = Who {
            id: "p1".into(),
            name: "Emily".into(),
            device: "d".into(),
        };
        let z = tz();
        let r = crate::stash::UseBy::default();
        let s = save(
            "temperature",
            &ans(&[("temp", "37,9"), ("method", "arm"), ("time", "1:00")]),
            &c,
            &who,
            1_797_000_000_000,
            &z,
            &r,
        )
        .unwrap();
        let Record::Entry(e) = &s.records[0].1 else {
            panic!()
        };
        assert_eq!(e.tenths_c, Some(379));
        assert_eq!(crate::time::minute_of_day(e.start, &z), 60);
        assert!(save(
            "temperature",
            &ans(&[("temp", "98.6")]),
            &c,
            &who,
            0,
            &z,
            &r
        )
        .is_err());
        assert!(save("growth", &ans(&[]), &c, &who, 0, &z, &r).is_err());
        assert!(save(
            "note",
            &ans(&[("note", "x"), ("time", "25:00")]),
            &c,
            &who,
            0,
            &z,
            &r
        )
        .is_err());
        let s = save(
            "pump",
            &ans(&[("left", "60"), ("right", "40"), ("stash", "on")]),
            &c,
            &who,
            0,
            &z,
            &r,
        )
        .unwrap();
        assert_eq!(s.records.len(), 2);
        let s = save(
            "bubshere",
            &ans(&[("name", "Sam"), ("weight", "3.4")]),
            &c,
            &who,
            5,
            &z,
            &r,
        )
        .unwrap();
        let Record::Child(born) = &s.records[0].1 else {
            panic!()
        };
        assert_eq!(
            (born.status, born.name.as_str(), born.birth_weight_g),
            (Status::Born, "Sam", Some(3400))
        );
        assert_eq!(s.records[0].0.as_deref(), Some("c1"));
        let s = save(
            "nightplan",
            &ans(&[
                ("firstFrom", "19:00"),
                ("firstUntil", "3:00"),
                ("secondUntil", "7:00"),
                ("other", "p2"),
            ]),
            &c,
            &who,
            0,
            &z,
            &r,
        )
        .unwrap();
        let Record::NightPlan(p) = &s.records[0].1 else {
            panic!()
        };
        assert_eq!(p.shifts[1].from, 180);
    }
    #[test]
    fn the_time_picker_steps_and_a_photo_travels() {
        assert_eq!(step_time("", 182, 0, 1), "04:02");
        assert_eq!(step_time("23:58", 0, 1, 1), "00:03");
        assert_eq!(step_time("00:00", 0, 0, -1), "23:00");
        assert_eq!(set_half("03:05", 0, true), "15:05");
        assert_eq!(set_half("15:05", 0, false), "03:05");
        let c = Child {
            id: "c1".into(),
            ..Child::default()
        };
        let who = Who::default();
        let hash = "A".repeat(43);
        let s = save(
            "first",
            &ans(&[("what", "Smiled"), ("photo", &hash)]),
            &c,
            &who,
            0,
            &tz(),
            &crate::stash::UseBy::default(),
        )
        .unwrap();
        let Record::Entry(e) = &s.records[0].1 else {
            panic!()
        };
        assert_eq!(e.photo_hashes, vec![hash]);
        let s = save(
            "potty",
            &ans(&[("what", "wee")]),
            &c,
            &who,
            0,
            &tz(),
            &crate::stash::UseBy::default(),
        )
        .unwrap();
        let Record::Entry(e) = &s.records[0].1 else {
            panic!()
        };
        assert_eq!(e.kind, EntryType::Potty);
    }

    #[test]
    fn nappy_details_keep_how_wet_colour_rash_and_cream() {
        let c = Child {
            id: "c1".into(),
            ..Child::default()
        };
        let s = save(
            "nappy",
            &ans(&[
                ("wet", "heavy"),
                ("dirty", "on"),
                ("colour", "green"),
                ("rash", "on"),
            ]),
            &c,
            &Who::default(),
            0,
            &tz(),
            &crate::stash::UseBy::default(),
        )
        .unwrap();
        let Record::Entry(e) = &s.records[0].1 else {
            panic!()
        };
        assert_eq!(e.kind, EntryType::Nappy);
        assert_eq!(e.wet, Some(crate::model::Wet::Heavy));
        assert_eq!(e.dirty, Some(true));
        assert_eq!(e.colour.as_deref(), Some("green"));
        assert_eq!(e.extra.get("rash"), Some(&serde_json::Value::Bool(true)));
        assert!(e.extra.get("cream").is_none());
    }

    #[test]
    fn the_share_sheet_writes_log_only() {
        let s = child_share(&[
            ("emily".into(), 2),
            ("nan".into(), 1),
            ("care".into(), 3),
            ("x".into(), 0),
        ]);
        assert_eq!(s, "people:emily=edit,nan=view,care=log");
        assert_eq!(child_share(&[("care".into(), 3)]), "people:care=log");
        assert_eq!(child_share(&[]), "private");
        assert_eq!(
            crate::access::level("me", "care", Some(&s)),
            crate::access::Level::Log
        );
    }
}
