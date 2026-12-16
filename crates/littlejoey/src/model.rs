//! The records in the `littlejoey` collection (design handover §9.3): one collection, a `kind` in each record's data.
//! Every record keeps the fields it doesn't know (`extra`), so a newer phone's fields survive an older one. Times are
//! ms since 1970; volumes whole mL, weights grams, lengths millimetres, temperatures tenths of a degree (§8.3).
//!
//! ```
//! use littlejoey::model::{Entry, EntryType, Record};
//! let json = r#"{"kind":"entry","childId":"c1","type":"nappy","start":1000,"wet":"normal","by":"p1","future":7}"#;
//! let Record::Entry(e) = Record::read(json).unwrap() else { unreachable!() };
//! assert_eq!(e.kind, EntryType::Nappy);
//! assert!(Record::Entry(e).to_json().contains("\"future\":7"));
//! ```

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Unknown fields, kept as they came.
pub type Extra = Map<String, Value>;

/// Left or right.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    /// The left side.
    Left,
    /// The right side.
    Right,
}

impl Side {
    /// The other side.
    pub fn other(self) -> Side {
        match self {
            Side::Left => Side::Right,
            Side::Right => Side::Left,
        }
    }
}

/// Born or on the way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Status {
    /// Born.
    #[default]
    #[serde(rename = "born")]
    Born,
    /// On the way.
    #[serde(rename = "onTheWay")]
    OnTheWay,
}

/// How a child is fed (it only picks which feed buttons come first).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Fed {
    /// Breastfed.
    Breast,
    /// Bottle-fed.
    Bottle,
    /// Both.
    #[default]
    Both,
}

/// A child (or one on the way).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Child {
    /// The record's id (not in its data; set by the store).
    #[serde(skip)]
    pub id: String,
    /// Name or nickname.
    pub name: String,
    /// Born or on the way.
    #[serde(default)]
    pub status: Status,
    /// When they were born (ms).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub born: Option<i64>,
    /// The due date, `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due: Option<String>,
    /// Weeks along at birth (corrected age).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weeks_at_birth: Option<f64>,
    /// Birth weight in grams.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub birth_weight_g: Option<i64>,
    /// Birth length in mm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub birth_length_mm: Option<i64>,
    /// Head at birth in mm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub birth_head_mm: Option<i64>,
    /// For the growth chart: `boy`, `girl`, or none (no band).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chart_sex: Option<String>,
    /// How they're fed.
    #[serde(default)]
    pub fed: Fed,
    /// Their colour (0xRRGGBB) for chips and Timeline marks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colour: Option<u32>,
    /// Their photo's hash, only when it's shared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_hash: Option<String>,
    /// Their place in the chips.
    #[serde(default)]
    pub order: i32,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// What an entry is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(missing_docs)]
pub enum EntryType {
    Breast,
    Bottle,
    Pump,
    Solids,
    Sleep,
    Nappy,
    Tummy,
    Bath,
    Play,
    Temperature,
    Medicine,
    Growth,
    Symptom,
    Vaccine,
    Visit,
    First,
    Moment,
    Journal,
    Question,
    Contraction,
    Kick,
    Custom,
    Teeth,
    Potty,
    ParentSleep,
    ParentMed,
    Note,
    /// A type a newer version added: kept, shown as a note.
    #[serde(other)]
    Other,
}

impl EntryType {
    /// A feed for "Feeds a day" (breastfeeds and bottles, §8.3).
    pub fn is_feed(self) -> bool {
        matches!(self, EntryType::Breast | EntryType::Bottle)
    }

    /// The kind Already logged compares (feeds count as one kind, §8.9); `None` for kinds it never asks about.
    pub fn dupe_group(self) -> Option<&'static str> {
        match self {
            EntryType::Breast | EntryType::Bottle => Some("feed"),
            EntryType::Nappy => Some("nappy"),
            EntryType::Medicine => Some("medicine"),
            _ => None,
        }
    }

    /// Its name in records.
    pub fn key(self) -> &'static str {
        match self {
            EntryType::Breast => "breast",
            EntryType::Bottle => "bottle",
            EntryType::Pump => "pump",
            EntryType::Solids => "solids",
            EntryType::Sleep => "sleep",
            EntryType::Nappy => "nappy",
            EntryType::Tummy => "tummy",
            EntryType::Bath => "bath",
            EntryType::Play => "play",
            EntryType::Temperature => "temperature",
            EntryType::Medicine => "medicine",
            EntryType::Growth => "growth",
            EntryType::Symptom => "symptom",
            EntryType::Vaccine => "vaccine",
            EntryType::Visit => "visit",
            EntryType::First => "first",
            EntryType::Moment => "moment",
            EntryType::Journal => "journal",
            EntryType::Question => "question",
            EntryType::Contraction => "contraction",
            EntryType::Kick => "kick",
            EntryType::Custom => "custom",
            EntryType::Teeth => "teeth",
            EntryType::Potty => "potty",
            EntryType::ParentSleep => "parentSleep",
            EntryType::ParentMed => "parentMed",
            EntryType::Note => "note",
            EntryType::Other => "other",
        }
    }
}

/// One side's stretch of a breastfeed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Segment {
    /// Which side.
    pub side: Side,
    /// When it started (ms).
    pub start: i64,
    /// When it ended (ms); none while it runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<i64>,
}

impl Segment {
    /// How long it ran, up to `now` if still open.
    pub fn length(&self, now: i64) -> i64 {
        (self.end.unwrap_or(now) - self.start).max(0)
    }
}

/// How wet a nappy was.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[allow(missing_docs)]
pub enum Wet {
    None,
    Bit,
    Normal,
    Heavy,
}

/// Something logged: a feed, a sleep, a nappy… The type's own fields are optional; fields of other types stay empty.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    /// The record's id.
    #[serde(skip)]
    pub id: String,
    /// The child it's for.
    pub child_id: String,
    /// What it is.
    #[serde(rename = "type")]
    pub kind: EntryType,
    /// When it started (or happened).
    pub start: i64,
    /// When it ended.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<i64>,
    /// Who logged it (person id; for a phone that isn't joined, this phone's own id).
    #[serde(default)]
    pub by: String,
    /// Their name when they logged it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub by_name: String,
    /// The device it was logged on.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub device: String,
    /// Logged for both twins at once.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    /// A note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Photos, by hash.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub photo_hashes: Vec<String>,
    /// Breastfeed: each side's stretches.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub segments: Vec<Segment>,
    /// Breastfeed: a bottle top-up (part of the same feed).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_up_ml: Option<i64>,
    /// Bottle: `formula`, `expressed`, `mixed` or `donor`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub milk: Option<String>,
    /// Bottle: what was drunk (mL).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ml: Option<i64>,
    /// Bottle: what was left over (mL).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left_over_ml: Option<i64>,
    /// Bottle: when the formula was made (drives the hour-old reminder).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub made_at: Option<i64>,
    /// Bottle: the stash bag it came from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stash_id: Option<String>,
    /// Pump: left side (mL).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left_ml: Option<i64>,
    /// Pump: right side (mL).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub right_ml: Option<i64>,
    /// Sleep: time paused inside it (ms).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pauses: Option<i64>,
    /// Sleep: `nap` or `night` (worked out from the start; the person can change it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sleep_kind: Option<String>,
    /// Sleep: where (cot, pram, arms…).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#where: Option<String>,
    /// Nappy: how wet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wet: Option<Wet>,
    /// Nappy: dirty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dirty: Option<bool>,
    /// Nappy: colour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colour: Option<String>,
    /// Temperature in tenths of a degree Celsius.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tenths_c: Option<i64>,
    /// Temperature: how it was taken.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// Medicine (or vaccine, symptom, first…): its name or what it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Medicine: what was given, as the person typed it (never worked out).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub given: Option<String>,
    /// Growth: weight in grams.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight_g: Option<i64>,
    /// Growth: length in mm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length_mm: Option<i64>,
    /// Growth: head in mm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head_mm: Option<i64>,
    /// Kicks: how many.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// Your own tracker: which one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracker_id: Option<String>,
    /// Your own tracker: its value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

impl Entry {
    /// A new entry with only the must-haves.
    pub fn new(child_id: &str, kind: EntryType, start: i64, by: &str) -> Entry {
        Entry {
            id: String::new(),
            child_id: child_id.to_string(),
            kind,
            start,
            end: None,
            by: by.to_string(),
            by_name: String::new(),
            device: String::new(),
            group_id: None,
            note: None,
            photo_hashes: Vec::new(),
            segments: Vec::new(),
            top_up_ml: None,
            milk: None,
            ml: None,
            left_over_ml: None,
            made_at: None,
            stash_id: None,
            left_ml: None,
            right_ml: None,
            pauses: None,
            sleep_kind: None,
            r#where: None,
            wet: None,
            dirty: None,
            colour: None,
            tenths_c: None,
            method: None,
            name: None,
            given: None,
            weight_g: None,
            length_mm: None,
            head_mm: None,
            count: None,
            tracker_id: None,
            value: None,
            extra: Extra::new(),
        }
    }

    /// How long it lasted, less its pauses (0 for something that happened at a moment).
    pub fn length(&self) -> i64 {
        match self.end {
            Some(e) => (e - self.start - self.pauses.unwrap_or(0)).max(0),
            None => 0,
        }
    }

    /// The milk it counts towards the day's mL: a bottle's, or a breastfeed's top-up.
    pub fn milk_ml(&self) -> i64 {
        match self.kind {
            EntryType::Bottle => self.ml.unwrap_or(0).max(0),
            EntryType::Breast => self.top_up_ml.unwrap_or(0).max(0),
            _ => 0,
        }
    }

    /// A wet nappy (any wetness but none).
    pub fn is_wet(&self) -> bool {
        self.kind == EntryType::Nappy
            && matches!(self.wet, Some(Wet::Bit | Wet::Normal | Wet::Heavy))
    }

    /// A dirty nappy.
    pub fn is_dirty(&self) -> bool {
        self.kind == EntryType::Nappy && self.dirty == Some(true)
    }

    /// The side a breastfeed ended on.
    pub fn last_side(&self) -> Option<Side> {
        self.segments.iter().max_by_key(|s| s.start).map(|s| s.side)
    }

    /// The minutes each side had, (left, right).
    pub fn side_totals(&self) -> (i64, i64) {
        let end = self.end.unwrap_or(self.start);
        self.segments.iter().fold((0, 0), |(l, r), s| match s.side {
            Side::Left => (l + s.length(end), r),
            Side::Right => (l, r + s.length(end)),
        })
    }
}

/// What a timer times.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[allow(missing_docs)]
pub enum TimerType {
    Breast,
    Sleep,
    Pump,
    Tummy,
    Bath,
    Contraction,
    Custom,
}

impl TimerType {
    /// The entry it becomes when it's done.
    pub fn entry_type(self) -> EntryType {
        match self {
            TimerType::Breast => EntryType::Breast,
            TimerType::Sleep => EntryType::Sleep,
            TimerType::Pump => EntryType::Pump,
            TimerType::Tummy => EntryType::Tummy,
            TimerType::Bath => EntryType::Bath,
            TimerType::Contraction => EntryType::Contraction,
            TimerType::Custom => EntryType::Custom,
        }
    }

    /// Its name in records.
    pub fn key(self) -> &'static str {
        match self {
            TimerType::Breast => "breast",
            TimerType::Sleep => "sleep",
            TimerType::Pump => "pump",
            TimerType::Tummy => "tummy",
            TimerType::Bath => "bath",
            TimerType::Contraction => "contraction",
            TimerType::Custom => "custom",
        }
    }
}

/// A running timer: its start and paused spans, never a running count (§8.2).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Timer {
    /// The record's id.
    #[serde(skip)]
    pub id: String,
    /// The child it's for.
    pub child_id: String,
    /// What it times.
    #[serde(rename = "type")]
    pub kind: TimerType,
    /// When it started.
    pub started_at: i64,
    /// When it was paused, while it's paused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paused_at: Option<i64>,
    /// Time spent paused before now (ms).
    #[serde(default)]
    pub paused_ms: i64,
    /// Breastfeed: each side's stretches (the open one has no end).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub segments: Vec<Segment>,
    /// Breastfeed: the side now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side: Option<Side>,
    /// Who started it.
    #[serde(default)]
    pub started_by: String,
    /// Their name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub started_by_name: String,
    /// Feeding both twins.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    /// Your own tracker it times.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracker_id: Option<String>,
    /// When it was last changed, and on which device (the last change wins).
    #[serde(default)]
    pub changed_at: i64,
    /// The device that changed it last.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub changed_on: String,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// Where a bag of milk is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    /// The fridge.
    Fridge,
    /// The freezer.
    Freezer,
}

/// A bag (or bottle) of expressed milk in the stash.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StashBag {
    /// The record's id.
    #[serde(skip)]
    pub id: String,
    /// How much (mL).
    pub ml: i64,
    /// Fridge or freezer.
    pub place: Place,
    /// When it was pumped.
    pub pumped_at: i64,
    /// Use by (ms).
    pub use_by: i64,
    /// A label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// When it was thawed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thawed_at: Option<i64>,
    /// When it was used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub used_at: Option<i64>,
    /// The bottle it went into.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry_id: Option<String>,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// One parent's shift.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Shift {
    /// Who.
    pub person_id: String,
    /// From (minutes since midnight).
    pub from: i32,
    /// Until (minutes since midnight; earlier than `from` means the next morning).
    pub until: i32,
}

/// Night shifts (5.23).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct NightPlan {
    /// The record's id.
    #[serde(skip)]
    pub id: String,
    /// The children it's for.
    #[serde(default)]
    pub child_ids: Vec<String>,
    /// Each parent's hours.
    #[serde(default)]
    pub shifts: Vec<Shift>,
    /// The nights it runs (0 Monday to 6 Sunday); empty is every night.
    #[serde(default)]
    pub days: Vec<u8>,
    /// A night swapped (`YYYY-MM-DD`, the evening it starts).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub swap: Option<String>,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// "Need a hand?": a call from one parent to another, and its answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Nudge {
    /// The record's id.
    #[serde(skip)]
    pub id: String,
    /// Who asked.
    pub from: String,
    /// Their name.
    #[serde(default)]
    pub from_name: String,
    /// Who it goes to.
    #[serde(default)]
    pub to: Vec<String>,
    /// When.
    pub at: i64,
    /// Who said "I'm coming".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answered_by: Option<String>,
    /// Their name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answered_by_name: Option<String>,
    /// When.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answered_at: Option<i64>,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// A note pinned for tonight.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Pin {
    /// The record's id.
    #[serde(skip)]
    pub id: String,
    /// The child.
    #[serde(default)]
    pub child_id: String,
    /// What it says.
    pub text: String,
    /// It shows until (ms).
    pub until: i64,
    /// Who pinned it.
    #[serde(default)]
    pub by_name: String,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// Any record in the collection, by its `kind`. Kinds without their own shape here (stock, tracker, reminder,
/// checklist, appointment, name, info, and any a newer version adds) are kept whole as [`Record::Other`].
#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum Record {
    /// A child.
    Child(Child),
    /// Something logged.
    Entry(Entry),
    /// A running timer.
    Timer(Timer),
    /// A bag of milk.
    Stash(StashBag),
    /// Night shifts.
    NightPlan(NightPlan),
    /// Need a hand?
    Nudge(Nudge),
    /// A pinned note.
    Pin(Pin),
    /// Any other kind: its `kind` and its data.
    Other(String, Value),
}

/// Why a record couldn't be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unreadable(pub String);

fn with_kind<T: Serialize>(kind: &str, v: &T) -> Value {
    let mut m = match serde_json::to_value(v) {
        Ok(Value::Object(m)) => m,
        _ => Map::new(),
    };
    m.shift_insert(0, "kind".into(), Value::String(kind.into()));
    Value::Object(m)
}

fn known_type(data: &Value) -> bool {
    let t = data.get("type").and_then(Value::as_str).unwrap_or("");
    serde_json::from_value::<EntryType>(Value::String(t.to_string()))
        .map(|k| k != EntryType::Other)
        .unwrap_or(false)
}

impl Record {
    /// Reads a record's data (JSON). Never panics: something that isn't a record is [`Unreadable`].
    pub fn read(json: &str) -> Result<Record, Unreadable> {
        let v: Value = serde_json::from_str(json).map_err(|e| Unreadable(e.to_string()))?;
        Record::from_value(v)
    }

    /// Reads a record's data from JSON already parsed.
    pub fn from_value(v: Value) -> Result<Record, Unreadable> {
        let kind = v
            .get("kind")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let mut data = v;
        if let Some(m) = data.as_object_mut() {
            m.shift_remove("kind");
        }
        let bad = |e: serde_json::Error| Unreadable(format!("{kind}: {e}"));
        Ok(match kind.as_str() {
            "child" => Record::Child(serde_json::from_value(data).map_err(bad)?),
            // an entry of a type a newer version added is kept whole, never rewritten
            "entry" if !known_type(&data) => Record::Other(kind, data),
            "entry" => Record::Entry(serde_json::from_value(data).map_err(bad)?),
            "timer" => Record::Timer(serde_json::from_value(data).map_err(bad)?),
            "stash" => Record::Stash(serde_json::from_value(data).map_err(bad)?),
            "nightplan" => Record::NightPlan(serde_json::from_value(data).map_err(bad)?),
            "nudge" => Record::Nudge(serde_json::from_value(data).map_err(bad)?),
            "pin" => Record::Pin(serde_json::from_value(data).map_err(bad)?),
            "" => return Err(Unreadable("no kind".into())),
            _ => Record::Other(kind, data),
        })
    }

    /// The record's data as JSON, `kind` first.
    pub fn to_value(&self) -> Value {
        match self {
            Record::Child(c) => with_kind("child", c),
            Record::Entry(e) => with_kind("entry", e),
            Record::Timer(t) => with_kind("timer", t),
            Record::Stash(s) => with_kind("stash", s),
            Record::NightPlan(n) => with_kind("nightplan", n),
            Record::Nudge(n) => with_kind("nudge", n),
            Record::Pin(p) => with_kind("pin", p),
            Record::Other(k, v) => {
                let mut m = v.as_object().cloned().unwrap_or_default();
                m.shift_insert(0, "kind".into(), Value::String(k.clone()));
                Value::Object(m)
            }
        }
    }

    /// The record's data as a JSON string.
    pub fn to_json(&self) -> String {
        self.to_value().to_string()
    }

    /// The child it belongs to, if any (records with one follow that child's share, §9.4).
    pub fn child_id(&self) -> Option<&str> {
        match self {
            Record::Entry(e) => Some(&e.child_id),
            Record::Timer(t) => Some(&t.child_id),
            Record::Pin(p) if !p.child_id.is_empty() => Some(&p.child_id),
            Record::Other(_, v) => v.get("childId").and_then(Value::as_str),
            _ => None,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_reads_and_writes_back_with_unknown_fields() {
        let cases = [
            r#"{"kind":"child","name":"Bub","status":"onTheWay","due":"2027-03-01","fed":"both","order":0,"newThing":[1,2]}"#,
            r#"{"kind":"timer","childId":"c1","type":"breast","startedAt":1000,"pausedMs":0,"segments":[{"side":"left","start":1000}],"side":"left","startedBy":"p1","changedAt":1000,"x":true}"#,
            r#"{"kind":"stash","ml":120,"place":"freezer","pumpedAt":5,"useBy":9,"later":"y"}"#,
            r#"{"kind":"nudge","from":"p1","fromName":"Declan","to":["p2"],"at":7}"#,
            r#"{"kind":"stock","what":"nappies","count":40}"#,
        ];
        for c in cases {
            let r = Record::read(c).unwrap();
            let back: Value = serde_json::from_str(&r.to_json()).unwrap();
            let want: Value = serde_json::from_str(c).unwrap();
            for (k, v) in want.as_object().unwrap() {
                assert_eq!(back.get(k), Some(v), "{k} in {c}");
            }
        }
    }

    #[test]
    fn a_newer_entry_type_is_kept_whole() {
        let src = r#"{"kind":"entry","childId":"c","type":"hologram","start":1}"#;
        let r = Record::read(src).unwrap();
        assert!(matches!(r, Record::Other(ref k, _) if k == "entry"));
        assert_eq!(r.child_id(), Some("c"));
        assert_eq!(r.to_json(), src);
    }

    #[test]
    fn rubbish_is_an_error_not_a_crash() {
        assert!(Record::read("not json").is_err());
        assert!(Record::read("{}").is_err());
        assert!(
            Record::read(r#"{"kind":"entry","childId":"c","type":"nappy","start":"soon"}"#)
                .is_err()
        );
        assert!(Record::read("[1,2]").is_err());
    }

    #[test]
    fn side_totals_and_last_side() {
        let mut e = Entry::new("c", EntryType::Breast, 0, "p");
        e.end = Some(30 * 60_000);
        e.segments = vec![
            Segment {
                side: Side::Left,
                start: 0,
                end: Some(10 * 60_000),
            },
            Segment {
                side: Side::Right,
                start: 10 * 60_000,
                end: None,
            },
        ];
        assert_eq!(e.side_totals(), (10 * 60_000, 20 * 60_000));
        assert_eq!(e.last_side(), Some(Side::Right));
    }
}
