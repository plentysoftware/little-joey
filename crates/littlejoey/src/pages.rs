//! More's hubs and pages as plain data (design handover 5.15 to 5.24): Family, Health, Feeding, Memories, Last 24
//! hours, Night shifts, Babysitter mode and a child's page. Each is a list of items the app draws with one screen.
//! Records only, never advice: notes say so where it matters.

use jiff::tz::TimeZone;

use crate::access::{level, Level};
use crate::model::{Child, Entry, EntryType, NightPlan, Place, Record, StashBag};
use crate::settings::Settings;
use crate::time::{ago, clock, span, zoned};
use crate::view::{entry_detail, entry_title};
use crate::words::{fill, w};

/// What an item is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kind {
    /// A grey label over a group.
    #[default]
    Label,
    /// A row: title, line, value; it may open something.
    Row,
    /// A note in small words.
    Note,
    /// A big number card.
    Big,
    /// A button.
    Button,
    /// A red button.
    Danger,
}

impl Kind {
    /// Its number for the screen.
    pub fn code(self) -> i32 {
        match self {
            Kind::Label => 0,
            Kind::Row => 1,
            Kind::Note => 2,
            Kind::Big => 3,
            Kind::Button => 4,
            Kind::Danger => 5,
        }
    }
}

/// One item on a page.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Item {
    /// What it is.
    pub kind: Kind,
    /// What a tap does (`form:temperature`, `page:health`, `use:<id>`…), or "".
    pub id: String,
    /// Its words.
    pub title: String,
    /// The line under them.
    pub line: String,
    /// The value on the right (or a big card's number).
    pub value: String,
}

fn item(kind: Kind, id: &str, title: &str, line: &str, value: &str) -> Item {
    Item {
        kind,
        id: id.into(),
        title: title.into(),
        line: line.into(),
        value: value.into(),
    }
}

/// A page.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Page {
    /// Its id (`family`, `health`, `child:<id>`…).
    pub id: String,
    /// The bar's title.
    pub title: String,
    /// The line under it.
    pub subtitle: String,
    /// Chips under the bar (Health's Growth · Medicines…), and the one chosen.
    pub chips: Vec<String>,
    /// The chip chosen.
    pub chip: usize,
    /// What's on it.
    pub items: Vec<Item>,
    /// The pinned main button: (what it does, its words).
    pub main: Option<(String, String)>,
}

/// Everything a page is made from.
pub struct Book<'a> {
    /// The children.
    pub children: &'a [Child],
    /// Every entry.
    pub entries: &'a [Entry],
    /// Every other record (stash, stock, night plans, notes, info…).
    pub records: &'a [Record],
    /// Little Joey's settings.
    pub settings: &'a Settings,
    /// Each child's share and owner: (child id, owner, share).
    pub shares: &'a [(String, String, String)],
    /// The people Plenty Connect knows: (id, name).
    pub people: &'a [(String, String)],
    /// Me.
    pub me: &'a str,
    /// Now.
    pub now: i64,
    /// The phone's zone.
    pub tz: &'a TimeZone,
}

impl Book<'_> {
    fn name_of(&self, person: &str) -> String {
        // you are "You" when you've no name on the server yet (the Family page said ". Their parent")
        let named = self
            .people
            .iter()
            .find(|(id, _)| id == person)
            .map(|(_, n)| n.trim().to_string())
            .filter(|n| !n.is_empty());
        match named {
            Some(n) => n,
            None if person == self.me || person.is_empty() => w("lj_you"),
            None => w("lj_someone"),
        }
    }

    fn mine(&self, child: &str, kinds: &[EntryType]) -> Vec<&Entry> {
        let mut v: Vec<&Entry> = self
            .entries
            .iter()
            .filter(|e| e.child_id == child && kinds.contains(&e.kind))
            .collect();
        v.sort_by_key(|e| std::cmp::Reverse(e.start));
        v
    }

    fn rows_of(&self, child: &str, kinds: &[EntryType], max: usize) -> Vec<Item> {
        self.mine(child, kinds)
            .into_iter()
            .take(max)
            .map(|e| {
                item(
                    Kind::Row,
                    &format!("entry:{}", e.id),
                    &entry_title(e),
                    &entry_detail(e),
                    &ago(e.start, self.now),
                )
            })
            .collect()
    }

    fn plan(&self) -> Option<NightPlan> {
        self.records.iter().find_map(|r| match r {
            Record::NightPlan(p) => Some(p.clone()),
            _ => None,
        })
    }

    fn other(&self, kind: &str) -> Vec<&serde_json::Value> {
        self.records
            .iter()
            .filter_map(|r| match r {
                Record::Other(k, v) if k == kind => Some(v),
                _ => None,
            })
            .collect()
    }
}

fn day(ms: i64, tz: &TimeZone) -> String {
    zoned(ms, tz).strftime("%a %-d %b").to_string()
}

/// More's hubs, each with its live line (5.15), and Tools.
pub fn more(b: &Book, child: &Child) -> Vec<Item> {
    let on = crate::settings::Trackers::from(b.settings);
    let mut v = Vec::new();
    let s = crate::summary::last_24(b.entries, &child.id, b.now, &on);
    v.push(item(
        Kind::Row,
        "page:last24",
        &w("lj_last_24"),
        &if s.feeds == 1 {
            w("lj_n_feeds_one")
        } else {
            fill("lj_n_feeds", &[&s.feeds.to_string()])
        },
        "",
    ));
    if on.parents {
        let line = b
            .plan()
            .and_then(|p| crate::nudge::on_now(&p, b.now, b.tz))
            .map(|p| fill("lj_is_on_tonight", &[&b.name_of(&p)]))
            .unwrap_or_default();
        v.push(item(Kind::Row, "page:family", &w("lj_family"), &line, ""));
    }
    if on.growth || on.meds {
        let line = b
            .mine(&child.id, &[EntryType::Growth])
            .first()
            .and_then(|e| e.weight_g)
            .map(|g| format!("{:.2} kg", g as f64 / 1000.0))
            .unwrap_or_default();
        v.push(item(Kind::Row, "page:health", &w("lj_health"), &line, ""));
    }
    if on.pump || on.bottle || on.solids {
        let bags = stash(b);
        let n = bags
            .iter()
            .filter(|x| x.used_at.is_none() && x.use_by > b.now)
            .count();
        v.push(item(
            Kind::Row,
            "page:feeding",
            &w("lj_feeding"),
            &fill("lj_bags", &[&n.to_string()]),
            "",
        ));
    }
    if on.moments {
        let line = b
            .mine(&child.id, &[EntryType::First, EntryType::Moment])
            .first()
            .map(|e| entry_title(e))
            .unwrap_or_default();
        v.push(item(
            Kind::Row,
            "page:memories",
            &w("lj_memories"),
            &line,
            "",
        ));
    }
    v.push(item(Kind::Label, "", &w("lj_tools"), "", ""));
    if child.status == crate::model::Status::OnTheWay && on.before_baby {
        v.push(item(
            Kind::Row,
            "form:bubshere",
            &w("lj_before_baby"),
            &w("lj_tap_when_born"),
            "",
        ));
    }
    v.push(item(
        Kind::Row,
        "page:nightshifts",
        &w("lj_night_shifts"),
        "",
        "",
    ));
    v.push(item(Kind::Row, "page:routines", &w("lj_routines"), "", ""));
    if on.teething {
        v.push(item(Kind::Row, "page:teething", &w("lj_teething"), "", ""));
    }
    v.push(item(Kind::Row, "light", &w("lj_feeding_light"), "", ""));
    v.push(item(
        Kind::Row,
        "page:babysitter",
        &w("lj_babysitter"),
        "",
        "",
    ));
    v.push(item(Kind::Row, "page:both", &w("lj_feeding_both"), "", ""));
    v.push(item(Kind::Row, "report", &w("lj_report"), "", ""));
    v
}

/// The milk stash's bags.
pub fn stash(b: &Book) -> Vec<StashBag> {
    b.records
        .iter()
        .filter_map(|r| match r {
            Record::Stash(s) => Some(s.clone()),
            _ => None,
        })
        .collect()
}

/// A page by its id, for `child`; `chip` picks the chip on pages that have them.
pub fn page(b: &Book, id: &str, child: &Child, chip: usize) -> Page {
    let mut p = Page {
        id: id.into(),
        ..Page::default()
    };
    let lvl = b
        .shares
        .iter()
        .find(|(c, _, _)| *c == child.id)
        .map(|(_, owner, share)| level(owner, b.me, Some(share)))
        .unwrap_or(Level::Owner);
    match id {
        "last24" => {
            let s = crate::summary::last_24(
                b.entries,
                &child.id,
                b.now,
                &crate::settings::Trackers::from(b.settings),
            );
            p.title = w("lj_last_24");
            p.subtitle = child.name.clone();
            p.items
                .push(item(Kind::Note, "", &w("lj_last24_line"), "", ""));
            let last = s
                .last_feed
                .map(|(t, _)| fill("lj_last_at", &[&clock(t, b.tz, false)]))
                .unwrap_or_default();
            p.items.push(item(
                Kind::Big,
                "",
                &w("lj_feeds_word"),
                &if s.bottle_ml > 0 {
                    format!("{last} · {}", fill("lj_n_ml", &[&s.bottle_ml.to_string()]))
                } else {
                    last
                },
                &s.feeds.to_string(),
            ));
            let wet = s
                .last_wet
                .map(|t| fill("lj_last_wet_at", &[&clock(t, b.tz, false)]))
                .unwrap_or_default();
            p.items.push(item(
                Kind::Big,
                "",
                &w("lj_wet_dirty"),
                &wet,
                &format!("{} · {}", s.wet, s.dirty),
            ));
            if let Some((t, at, how)) = &s.highest {
                let line = format!(
                    "{}{}",
                    clock(*at, b.tz, false),
                    how.as_ref().map(|h| format!(", {h}")).unwrap_or_default()
                );
                p.items.push(item(
                    Kind::Big,
                    "",
                    &w("lj_highest_temp"),
                    &line,
                    &format!("{}.{}°", t / 10, t % 10),
                ));
            }
            for (name, at, by) in &s.medicines {
                let line = format!("{} · {}", fill("lj_given_by", &[by]), w("lj_logged_only"));
                p.items
                    .push(item(Kind::Big, "", name, &line, &clock(*at, b.tz, false)));
            }
            p.items.push(item(
                Kind::Big,
                "",
                &w("lj_sleep"),
                &fill("lj_longest", &[&span(s.longest_ms)]),
                &span(s.sleep_ms),
            ));
            p.main = Some(("call".into(), w("lj_call_healthdirect")));
        }
        "family" => {
            p.title = w("lj_family");
            if let Some(plan) = b.plan() {
                if let Some(on) = crate::nudge::on_now(&plan, b.now, b.tz) {
                    p.items.push(item(
                        Kind::Big,
                        "",
                        &fill("lj_is_on_tonight", &[&b.name_of(&on)]),
                        "",
                        "",
                    ));
                }
            }
            p.items
                .push(item(Kind::Button, "hand", &w("lj_need_hand"), "", ""));
            let since = b.now - 12 * crate::HOUR;
            let away: Vec<&Entry> = b
                .entries
                .iter()
                .filter(|e| e.child_id == child.id && e.by != b.me && e.start >= since)
                .collect();
            if !away.is_empty() {
                p.items.push(item(
                    Kind::Row,
                    "",
                    &w("lj_while_away"),
                    &fill("lj_n_entries", &[&away.len().to_string()]),
                    "",
                ));
            }
            for pin in b.records.iter().filter_map(|r| match r {
                Record::Pin(x) if x.until > b.now => Some(x),
                _ => None,
            }) {
                p.items.push(item(
                    Kind::Row,
                    &format!("entry:{}", pin.id),
                    &fill("lj_pinned", &[&pin.by_name, &pin.text]),
                    "",
                    "",
                ));
            }
            p.items
                .push(item(Kind::Row, "form:pin", &w("lj_pin_tonight"), "", ""));
            p.items.push(item(
                Kind::Label,
                "",
                &fill("lj_who_looks_after", &[&child.name]),
                "",
                "",
            ));
            for (cid, owner, share) in b.shares.iter().filter(|(c, _, _)| *c == child.id) {
                let _ = cid;
                p.items.push(item(
                    Kind::Row,
                    "",
                    &b.name_of(owner),
                    &w("lj_level_owner"),
                    "",
                ));
                for (pid, name) in b.people.iter().filter(|(pid, _)| pid != owner) {
                    let l = level(owner, pid, Some(share));
                    if l != Level::None {
                        p.items.push(item(Kind::Row, "", name, &l.words(), ""));
                    }
                }
            }
            if lvl.can_manage() {
                p.items.push(item(
                    Kind::Row,
                    "share",
                    &w("lj_add_someone"),
                    &w("lj_log_only_hint"),
                    "",
                ));
            }
            p.items.push(item(
                Kind::Row,
                "page:nightshifts",
                &w("lj_night_shifts"),
                "",
                "",
            ));
            p.items
                .push(item(Kind::Row, "form:info", &w("lj_key_info"), "", ""));
        }
        "health" => {
            p.title = w("lj_health");
            p.subtitle = child.name.clone();
            p.chips = vec![
                w("lj_growth"),
                w("lj_medicines"),
                w("lj_vaccines"),
                w("lj_visits"),
            ];
            p.chip = chip.min(3);
            if !lvl.sees_trends() {
                p.items
                    .push(item(Kind::Note, "", &w("lj_log_only_hidden"), "", ""));
                return p;
            }
            match p.chip {
                0 => {
                    let growth = b.mine(&child.id, &[EntryType::Growth]);
                    if let Some(g) = growth.iter().find(|e| e.weight_g.is_some()) {
                        let kg = g.weight_g.unwrap_or(0) as f64 / 1000.0;
                        let prev = growth
                            .iter()
                            .filter(|e| e.weight_g.is_some() && e.start < g.start)
                            .map(|e| e.weight_g.unwrap_or(0))
                            .next();
                        let change = prev
                            .map(|pv| {
                                fill(
                                    "lj_change_g",
                                    &[&(g.weight_g.unwrap_or(0) - pv).to_string()],
                                )
                            })
                            .unwrap_or_default();
                        p.items.push(item(
                            Kind::Big,
                            "",
                            &w("lj_weight"),
                            &format!("{} {change}", day(g.start, b.tz)),
                            &format!("{kg:.2} kg"),
                        ));
                        if let (Some(sex), Some(born)) = (child.chart_sex.as_deref(), child.born) {
                            let days = (g.start - born) / crate::DAY;
                            if let Some((lo, mid, hi)) =
                                crate::growth::band(crate::growth::Measure::Weight, sex, days)
                            {
                                let line = format!(
                                    "{:.2} – {:.2} kg",
                                    lo as f64 / 1000.0,
                                    hi as f64 / 1000.0
                                );
                                p.items.push(item(
                                    Kind::Row,
                                    "",
                                    &w("lj_who_middle"),
                                    &line,
                                    &format!("{:.2} kg", mid as f64 / 1000.0),
                                ));
                                p.items
                                    .push(item(Kind::Note, "", &w("lj_who_band"), "", ""));
                            }
                        }
                    }
                    p.items.extend(b.rows_of(
                        &child.id,
                        &[EntryType::Growth, EntryType::Teeth],
                        30,
                    ));
                    p.main = Some(("form:growth".into(), w("lj_add_weight")));
                }
                1 => {
                    p.items.extend(b.rows_of(
                        &child.id,
                        &[
                            EntryType::Medicine,
                            EntryType::Temperature,
                            EntryType::Symptom,
                        ],
                        40,
                    ));
                    p.items
                        .push(item(Kind::Note, "", &w("lj_medicine_never"), "", ""));
                    p.main = Some(("form:medicine".into(), w("lj_add_medicine")));
                }
                2 => {
                    p.items
                        .extend(b.rows_of(&child.id, &[EntryType::Vaccine], 40));
                    p.items
                        .push(item(Kind::Note, "", &w("lj_nip_note"), "", ""));
                    p.main = Some(("form:vaccine".into(), w("lj_add_vaccine")));
                }
                _ => {
                    p.items.extend(b.rows_of(
                        &child.id,
                        &[EntryType::Visit, EntryType::Question],
                        40,
                    ));
                    p.main = Some(("form:visit".into(), w("lj_add_visit")));
                }
            }
            p.items
                .push(item(Kind::Note, "", &w("lj_health_note"), "", ""));
        }
        "feeding" => {
            p.title = w("lj_feeding");
            p.chips = vec![
                w("lj_milk_stash"),
                w("lj_formula_stock"),
                w("lj_solids"),
                w("lj_pump"),
            ];
            p.chip = chip.min(3);
            match p.chip {
                0 => {
                    let bags = stash(b);
                    for place in [Place::Fridge, Place::Freezer] {
                        let (n, ml, oldest) = crate::stash::counts(&bags, b.now, place);
                        let title = w(if place == Place::Fridge {
                            "lj_fridge"
                        } else {
                            "lj_freezer"
                        });
                        let line = oldest
                            .map(|o| fill("lj_oldest", &[&day(o, b.tz)]))
                            .unwrap_or_default();
                        p.items.push(item(
                            Kind::Big,
                            "",
                            &title,
                            &format!("{} · {line}", fill("lj_n_ml", &[&ml.to_string()])),
                            &fill("lj_bags", &[&n.to_string()]),
                        ));
                    }
                    p.items
                        .push(item(Kind::Label, "", &w("lj_use_first"), "", ""));
                    for bag in crate::stash::use_first(&bags, b.now).into_iter().take(10) {
                        let what = if bag.place == Place::Freezer {
                            "thaw"
                        } else {
                            "use"
                        };
                        let line = fill("lj_use_by_line", &[&day(bag.use_by, b.tz)]);
                        p.items.push(item(
                            Kind::Row,
                            &format!("{what}:{}", bag.id),
                            &fill("lj_n_ml", &[&bag.ml.to_string()]),
                            &line,
                            &w(if what == "thaw" { "lj_thaw" } else { "lj_use" }),
                        ));
                    }
                    p.items
                        .push(item(Kind::Note, "", &w("lj_stash_note"), "", ""));
                    p.main = Some(("form:stash".into(), w("lj_add_stash")));
                }
                1 => {
                    for v in b.other("stock") {
                        let what = v.get("what").and_then(|x| x.as_str()).unwrap_or("");
                        let n = v.get("count").and_then(|x| x.as_i64()).unwrap_or(0);
                        let low = v.get("lowAt").and_then(|x| x.as_i64()).unwrap_or(0);
                        let line = if n <= low {
                            w("lj_running_low")
                        } else {
                            String::new()
                        };
                        p.items.push(item(
                            Kind::Row,
                            "",
                            &w(&format!("lj_stock_{what}")),
                            &line,
                            &n.to_string(),
                        ));
                    }
                    p.main = Some(("form:stock".into(), w("lj_add_stock")));
                }
                2 => {
                    p.items
                        .extend(b.rows_of(&child.id, &[EntryType::Solids], 40));
                    p.main = Some(("form:solids".into(), w("lj_add_solids")));
                }
                _ => {
                    let pumps = b.mine(&child.id, &[EntryType::Pump]);
                    let (l, r) = pumps
                        .iter()
                        .filter(|e| e.start > b.now - 7 * crate::DAY)
                        .fold((0, 0), |(l, r), e| {
                            (l + e.left_ml.unwrap_or(0), r + e.right_ml.unwrap_or(0))
                        });
                    p.items.push(item(
                        Kind::Big,
                        "",
                        &w("lj_pumped_week"),
                        &format!("{} {l} · {} {r}", w("lj_left"), w("lj_right")),
                        &fill("lj_n_ml", &[&(l + r).to_string()]),
                    ));
                    p.items.extend(b.rows_of(&child.id, &[EntryType::Pump], 30));
                    p.main = Some(("form:pump".into(), w("lj_add_pump")));
                }
            }
        }
        "memories" => {
            p.title = w("lj_memories");
            p.chips = vec![w("lj_all"), w("lj_firsts"), w("lj_journal")];
            p.chip = chip.min(2);
            if !lvl.sees_trends() {
                p.items
                    .push(item(Kind::Note, "", &w("lj_log_only_hidden"), "", ""));
                return p;
            }
            let kinds: &[EntryType] = match p.chip {
                1 => &[EntryType::First],
                2 => &[EntryType::Journal],
                _ => &[EntryType::First, EntryType::Moment, EntryType::Journal],
            };
            p.items.push(item(
                Kind::Button,
                "book",
                &w("lj_baby_book"),
                &w("lj_baby_book_line"),
                "",
            ));
            if let Some(born) = child.born {
                let months = crate::age::months_between(
                    crate::time::date_of(born, b.tz),
                    crate::time::date_of(b.now, b.tz),
                );
                p.items.push(item(
                    Kind::Row,
                    "card",
                    &w("lj_monthly_card"),
                    &fill("lj_months_old_card", &[&months.max(0).to_string()]),
                    "",
                ));
            }
            for e in b.mine(&child.id, kinds).into_iter().take(60) {
                let photos = if e.photo_hashes.is_empty() {
                    String::new()
                } else {
                    w("lj_has_photo")
                };
                let when = format!("{} {photos}", ago(e.start, b.now))
                    .trim()
                    .to_string();
                p.items.push(item(
                    Kind::Row,
                    &format!("entry:{}", e.id),
                    &entry_title(e),
                    &entry_detail(e),
                    &when,
                ));
            }
            p.items
                .push(item(Kind::Note, "", &w("lj_photos_stay"), "", ""));
            p.main = Some((
                if p.chip == 2 {
                    "form:journal"
                } else {
                    "form:first"
                }
                .into(),
                w("lj_add_moment"),
            ));
        }
        "nightshifts" => {
            p.title = w("lj_night_shifts");
            p.items
                .push(item(Kind::Note, "", &w("lj_night_shifts_line"), "", ""));
            if let Some(plan) = b.plan() {
                for s in &plan.shifts {
                    let hours = format!(
                        "{} – {}",
                        crate::time::clock_of(s.from, false),
                        crate::time::clock_of(s.until, false)
                    );
                    p.items
                        .push(item(Kind::Row, "", &b.name_of(&s.person_id), &hours, ""));
                }
                p.items
                    .push(item(Kind::Button, "swap", &w("lj_swap_tonight"), "", ""));
            }
            p.main = Some(("form:nightplan".into(), w("lj_set_shifts")));
        }
        "babysitter" => {
            p.title = w("lj_babysitter");
            p.subtitle = child.name.clone();
            for (k, t) in [
                ("tile:feed", "lj_feed"),
                ("tile:sleep", "lj_sleep"),
                ("tile:nappy", "lj_nappy"),
            ] {
                p.items.push(item(Kind::Button, k, &w(t), "", ""));
            }
            if let Some(info) = b
                .other("info")
                .into_iter()
                .find(|v| v.get("childId").and_then(|c| c.as_str()) == Some(child.id.as_str()))
            {
                p.items
                    .push(item(Kind::Label, "", &w("lj_key_info"), "", ""));
                for (k, label) in [
                    ("gp", "lj_gp"),
                    ("allergies", "lj_allergies"),
                    ("contacts", "lj_contacts"),
                    ("notes", "lj_note"),
                ] {
                    if let Some(t) = info
                        .get(k)
                        .and_then(|x| x.as_str())
                        .filter(|t| !t.is_empty())
                    {
                        p.items.push(item(Kind::Big, "", &w(label), t, ""));
                    }
                }
            }
            p.items.push(item(
                Kind::Danger,
                "leave",
                &w("lj_leave_babysitter"),
                "",
                "",
            ));
        }
        "routines" => {
            p.title = w("lj_routines");
            p.items
                .push(item(Kind::Label, "", &w("lj_white_noise"), "", ""));
            for (k, word) in crate::noise::Kind::all() {
                p.items
                    .push(item(Kind::Row, &format!("noise:{k}"), &w(word), "", ""));
            }
            // the stop row says only that; how the sound is made is a note under it
            p.items
                .push(item(Kind::Row, "noise:stop", &w("lj_noise_stop"), "", ""));
            p.items
                .push(item(Kind::Note, "", &w("lj_noise_line"), "", ""));
            p.items
                .push(item(Kind::Label, "", &w("lj_bedtime"), "", ""));
            for (i, (t, done)) in bedtime(b).iter().enumerate() {
                p.items.push(item(
                    Kind::Row,
                    &format!("check:{i}"),
                    t,
                    "",
                    if *done { "✓" } else { "" },
                ));
            }
            p.items.push(item(
                Kind::Row,
                "check:reset",
                &w("lj_bedtime_again"),
                "",
                "",
            ));
            p.items
                .push(item(Kind::Label, "", &w("lj_helped_settle"), "", ""));
            let settle = w("lj_helped_settle");
            for e in b
                .mine(&child.id, &[EntryType::Note])
                .into_iter()
                .filter(|e| e.name.as_deref() == Some(settle.as_str()))
                .take(10)
            {
                p.items.push(item(
                    Kind::Row,
                    &format!("entry:{}", e.id),
                    e.note.as_deref().unwrap_or(""),
                    "",
                    &ago(e.start, b.now),
                ));
            }
            p.main = Some(("form:settle".into(), w("lj_add_settle")));
        }
        "teething" => {
            p.title = w("lj_teething");
            p.subtitle = child.name.clone();
            p.chips = vec![w("lj_teeth"), w("lj_potty")];
            p.chip = chip.min(1);
            if p.chip == 0 {
                p.items
                    .extend(b.rows_of(&child.id, &[EntryType::Teeth], 40));
                p.main = Some(("form:teeth".into(), w("lj_add_tooth")));
            } else {
                p.items
                    .extend(b.rows_of(&child.id, &[EntryType::Potty], 60));
                p.main = Some(("form:potty".into(), w("lj_add_potty")));
            }
        }
        "both" => {
            p.title = w("lj_feeding_both");
            p.items
                .push(item(Kind::Note, "", &w("lj_both_line"), "", ""));
            for c in b
                .children
                .iter()
                .filter(|c| c.status == crate::model::Status::Born)
            {
                let next = crate::day::next_side(b.entries, &c.id);
                p.items.push(item(
                    Kind::Button,
                    &format!("both:{}", c.id),
                    &c.name,
                    &fill("lj_next_side", &[&crate::view::side_word(next)]),
                    "",
                ));
            }
        }
        _ => {
            // a child's page (7.2)
            p.title = child.name.clone();
            let born = child
                .born
                .map(|t| day(t, b.tz))
                .or_else(|| child.due.clone())
                .unwrap_or_default();
            p.items.push(item(
                Kind::Row,
                "form:child",
                &w("lj_name"),
                &born,
                &child.name,
            ));
            if let Some(g) = child.birth_weight_g {
                // opens the child's form, where it's changed (it did nothing)
                p.items.push(item(
                    Kind::Row,
                    "form:child",
                    &w("lj_birth_weight"),
                    "",
                    &format!("{:.2} kg", g as f64 / 1000.0),
                ));
            }
            let sex = match child.chart_sex.as_deref() {
                Some("boy") => w("lj_boy"),
                Some("girl") => w("lj_girl"),
                _ => w("lj_leave_out"),
            };
            p.items
                .push(item(Kind::Row, "form:child", &w("lj_chart_for"), "", &sex));
            if lvl.can_manage() {
                p.items.push(item(
                    Kind::Row,
                    "share",
                    &w("lj_who_looks"),
                    &w("lj_log_only_hint"),
                    "",
                ));
                p.items.push(item(
                    Kind::Danger,
                    "delete_child",
                    &w("lj_delete_child"),
                    "",
                    "",
                ));
            }
        }
    }
    p
}

/// The bedtime checklist people start with (they change it).
pub fn bedtime_default() -> Vec<(String, bool)> {
    [
        "lj_bed_bath",
        "lj_bed_feed",
        "lj_bed_teeth",
        "lj_bed_story",
        "lj_bed_noise",
    ]
    .iter()
    .map(|k| (w(k), false))
    .collect()
}

/// The bedtime checklist as kept (its `checklist` record named `bedtime`), else the starting one.
pub fn bedtime(b: &Book) -> Vec<(String, bool)> {
    b.other("checklist")
        .into_iter()
        .find(|v| v.get("name").and_then(|n| n.as_str()) == Some("bedtime"))
        .and_then(|v| v.get("items").and_then(|i| i.as_array()).cloned())
        .map(|a| {
            a.iter()
                .map(|x| {
                    (
                        x.get("text")
                            .and_then(|t| t.as_str())
                            .unwrap_or("")
                            .to_string(),
                        x.get("done").and_then(|d| d.as_bool()).unwrap_or(false),
                    )
                })
                .collect()
        })
        .unwrap_or_else(bedtime_default)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;

    fn tz() -> TimeZone {
        TimeZone::get("Australia/Sydney").unwrap()
    }

    #[test]
    fn every_page_builds_and_log_only_sees_no_health() {
        let child = Child {
            id: "c1".into(),
            name: "Bub".into(),
            born: Some(0),
            chart_sex: Some("girl".into()),
            ..Child::default()
        };
        let mut g = Entry::new("c1", EntryType::Growth, 30 * crate::DAY, "p");
        g.id = "g".into();
        g.weight_g = Some(4120);
        let entries = vec![g];
        let bag = crate::stash::new_bag(120, Place::Freezer, 0, &crate::stash::UseBy::default());
        let records = vec![
            Record::Stash(bag),
            Record::Other(
                "stock".into(),
                serde_json::json!({"what": "nappies", "count": 3, "lowAt": 10}),
            ),
        ];
        let settings = Settings::default();
        let shares = vec![(
            "c1".to_string(),
            "me".to_string(),
            "people:care=log".to_string(),
        )];
        let people = vec![
            ("me".to_string(), "Declan".to_string()),
            ("care".to_string(), "Daycare".to_string()),
        ];
        let z = tz();
        let b = Book {
            children: std::slice::from_ref(&child),
            entries: &entries,
            records: &records,
            settings: &settings,
            shares: &shares,
            people: &people,
            me: "me",
            now: 31 * crate::DAY,
            tz: &z,
        };
        for id in [
            "last24",
            "family",
            "health",
            "feeding",
            "memories",
            "nightshifts",
            "babysitter",
            "both",
            "routines",
            "teething",
            "child:c1",
        ] {
            for chip in 0..4 {
                let p = page(&b, id, &child, chip);
                assert!(!p.title.is_empty(), "{id}");
                for i in &p.items {
                    assert!(
                        !i.title.starts_with("lj_"),
                        "{id}: missing word {}",
                        i.title
                    );
                }
            }
        }
        let health = page(&b, "health", &child, 0);
        assert!(health.items.iter().any(|i| i.value == "4.12 kg"));
        assert!(health.items.iter().any(|i| i.title == w("lj_who_middle")));
        let family = page(&b, "family", &child, 0);
        assert!(family
            .items
            .iter()
            .any(|i| i.title == "Daycare" && i.line == "Log only"));
        let feeding = page(&b, "feeding", &child, 1);
        assert!(feeding.items.iter().any(|i| i.line == w("lj_running_low")));
        assert!(!more(&b, &child).is_empty());
        // the daycare's view of Health: hidden
        let care = Book { me: "care", ..b };
        assert_eq!(
            page(&care, "health", &child, 0).items[0].title,
            w("lj_log_only_hidden")
        );
    }

    #[test]
    fn feeding_both_lists_each_born_child_with_their_own_next_side() {
        use crate::model::{Segment, Side, Status};
        let a = Child {
            id: "a".into(),
            name: "Bub".into(),
            born: Some(0),
            ..Child::default()
        };
        let b2 = Child {
            id: "b".into(),
            name: "Sam".into(),
            born: Some(0),
            ..Child::default()
        };
        let due = Child {
            id: "c".into(),
            name: "Next".into(),
            status: Status::OnTheWay,
            ..Child::default()
        };
        let mut fed = Entry::new("a", EntryType::Breast, 0, "p");
        fed.end = Some(600_000);
        fed.segments = vec![Segment {
            side: Side::Left,
            start: 0,
            end: Some(600_000),
        }];
        let children = vec![a.clone(), b2, due];
        let entries = vec![fed];
        let settings = Settings::default();
        let z = tz();
        let book = Book {
            children: &children,
            entries: &entries,
            records: &[],
            settings: &settings,
            shares: &[],
            people: &[],
            me: "p",
            now: crate::DAY,
            tz: &z,
        };
        let p = page(&book, "both", &a, 0);
        let buttons: Vec<&Item> = p.items.iter().filter(|i| i.kind == Kind::Button).collect();
        assert_eq!(buttons.len(), 2, "only the born children");
        assert_eq!(buttons[0].id, "both:a");
        assert_eq!(buttons[0].line, "Next side: Right");
        assert_eq!(buttons[1].id, "both:b");
        assert_eq!(buttons[1].line, "Next side: Left");
    }

    #[test]
    fn two_feeds_at_once_each_keep_their_own_time_and_done_on_one_leaves_the_other() {
        use crate::model::{Side, TimerType};
        use crate::timer::{start, Action};
        let mut a = start("a", TimerType::Breast, Some(Side::Right), 0, "p", "", "d");
        let mut b = start(
            "b",
            TimerType::Breast,
            Some(Side::Left),
            60_000,
            "p",
            "",
            "d",
        );
        a.group_id = Some("g".into());
        b.group_id = Some("g".into());
        a.apply(Action::Pause, 5 * 60_000, "d");
        let done = a.finish(6 * 60_000);
        assert_eq!(done.group_id.as_deref(), Some("g"));
        assert_eq!(done.side_totals(), (0, 5 * 60_000));
        assert_eq!(b.elapsed(11 * 60_000), 10 * 60_000, "the other runs on");
        assert!(!b.is_paused());
    }
}
