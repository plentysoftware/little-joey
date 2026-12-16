//! Other formats (design handover §9.6): the rows of Little Joey's CSV export (the app writes them through Plenty
//! Core's CSV, formula guard on), and **Baby Buddy** both ways. Baby Buddy (BSD-2-Clause; its formats only, no code)
//! imports and exports one CSV file per kind through its admin pages: `feeding`, `sleep`, `diaperchange`,
//! `tummytime`, `temperature`, `weight`, `height`, `headcircumference`, `note` and `pumping`, each starting `id`,
//! `child_id`, `child_first_name`, `child_last_name`. Its amounts carry no unit: Little Joey writes mL, kg and cm,
//! and reads them the same way.
//!
//! Imports check every value (known columns, sane ranges, sizes), never crash, and only add what isn't there.

use std::collections::HashMap;

use jiff::tz::TimeZone;

use crate::model::{Child, Entry, EntryType, Segment, Side, Wet};
use crate::time::zoned;

/// The biggest file an import reads (20 MB).
pub const MAX_IMPORT: usize = 20 * 1024 * 1024;

fn iso(ms: i64, tz: &TimeZone) -> String {
    zoned(ms, tz).strftime("%Y-%m-%dT%H:%M:%S%:z").to_string()
}

fn day(ms: i64, tz: &TimeZone) -> String {
    zoned(ms, tz).strftime("%Y-%m-%d").to_string()
}

/// Little Joey's own CSV: a header in plain words, then a row per entry (oldest first). Times are written in the
/// phone's zone; amounts in mL, grams, millimetres and °C.
pub fn csv_rows(entries: &[Entry], children: &[Child], tz: &TimeZone) -> Vec<Vec<String>> {
    let names: HashMap<&str, &str> = children
        .iter()
        .map(|c| (c.id.as_str(), c.name.as_str()))
        .collect();
    let mut out = vec![[
        "Child",
        "What",
        "Started",
        "Ended",
        "Minutes",
        "Left minutes",
        "Right minutes",
        "Milk",
        "mL",
        "Wet",
        "Dirty",
        "Temperature °C",
        "Medicine",
        "Given",
        "Weight g",
        "Length mm",
        "Head mm",
        "Note",
        "Logged by",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect::<Vec<String>>()];
    let mut sorted: Vec<&Entry> = entries.iter().collect();
    sorted.sort_by_key(|e| e.start);
    let opt = |v: Option<i64>| v.map(|n| n.to_string()).unwrap_or_default();
    for e in sorted {
        let (l, r) = e.side_totals();
        let sided = !e.segments.is_empty();
        out.push(vec![
            names
                .get(e.child_id.as_str())
                .copied()
                .unwrap_or("")
                .to_string(),
            e.kind.key().to_string(),
            iso(e.start, tz),
            e.end.map(|t| iso(t, tz)).unwrap_or_default(),
            if e.end.is_some() {
                (e.length() / 60_000).to_string()
            } else {
                String::new()
            },
            if sided {
                (l / 60_000).to_string()
            } else {
                String::new()
            },
            if sided {
                (r / 60_000).to_string()
            } else {
                String::new()
            },
            e.milk.clone().unwrap_or_default(),
            if e.milk_ml() > 0 {
                e.milk_ml().to_string()
            } else {
                String::new()
            },
            if e.kind == EntryType::Nappy {
                yes(e.is_wet())
            } else {
                String::new()
            },
            if e.kind == EntryType::Nappy {
                yes(e.is_dirty())
            } else {
                String::new()
            },
            e.tenths_c
                .map(|t| format!("{}.{}", t / 10, (t % 10).abs()))
                .unwrap_or_default(),
            if e.kind == EntryType::Medicine {
                e.name.clone().unwrap_or_default()
            } else {
                String::new()
            },
            e.given.clone().unwrap_or_default(),
            opt(e.weight_g),
            opt(e.length_mm),
            opt(e.head_mm),
            e.note.clone().unwrap_or_default(),
            e.by_name.clone(),
        ]);
    }
    out
}

fn yes(b: bool) -> String {
    if b { "yes" } else { "no" }.to_string()
}

fn write(rows: &[Vec<String>]) -> String {
    let mut w = csv::WriterBuilder::new()
        .terminator(csv::Terminator::CRLF)
        .from_writer(Vec::new());
    for r in rows {
        let _ = w.write_record(r);
    }
    w.into_inner()
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .unwrap_or_default()
}

/// One Baby Buddy file being made: its name, its header, its rows.
type BbFile = (&'static str, Vec<String>, Vec<Vec<String>>);

/// Baby Buddy's files for these entries: (file name, CSV), only kinds that have something.
pub fn baby_buddy_export(
    entries: &[Entry],
    children: &[Child],
    tz: &TimeZone,
) -> Vec<(String, String)> {
    let index: HashMap<&str, (usize, &str)> = children
        .iter()
        .enumerate()
        .map(|(i, c)| (c.id.as_str(), (i + 1, c.name.as_str())))
        .collect();
    let head = |extra: &[&str]| {
        let mut h: Vec<String> = ["id", "child_id", "child_first_name", "child_last_name"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        h.extend(extra.iter().map(|s| s.to_string()));
        h
    };
    let mut files: Vec<BbFile> = vec![
        (
            "feeding",
            head(&["start", "end", "type", "method", "amount", "notes"]),
            vec![],
        ),
        ("sleep", head(&["start", "end", "nap", "notes"]), vec![]),
        (
            "diaperchange",
            head(&["time", "wet", "solid", "color", "amount", "notes"]),
            vec![],
        ),
        (
            "tummytime",
            head(&["start", "end", "milestone", "notes"]),
            vec![],
        ),
        (
            "temperature",
            head(&["temperature", "time", "notes"]),
            vec![],
        ),
        ("weight", head(&["weight", "date", "notes"]), vec![]),
        ("height", head(&["height", "date", "notes"]), vec![]),
        (
            "headcircumference",
            head(&["head_circumference", "date", "notes"]),
            vec![],
        ),
        ("note", head(&["note", "time"]), vec![]),
        (
            "pumping",
            head(&["start", "end", "amount", "notes"]),
            vec![],
        ),
    ];
    let mut sorted: Vec<&Entry> = entries.iter().collect();
    sorted.sort_by_key(|e| e.start);
    let mut pending: Vec<(&'static str, usize, &str, Vec<String>)> = Vec::new();
    for e in sorted {
        let Some((cid, name)) = index.get(e.child_id.as_str()).copied() else {
            continue;
        };
        let end = iso(e.end.unwrap_or(e.start), tz);
        let note = e.note.clone().unwrap_or_default();
        let mut push =
            |file: &'static str, fields: Vec<String>| pending.push((file, cid, name, fields));
        match e.kind {
            EntryType::Breast => {
                let (l, r) = e.side_totals();
                let method = match (l > 0, r > 0) {
                    (true, false) => "left breast",
                    (false, true) => "right breast",
                    _ => "both breasts",
                };
                push(
                    "feeding",
                    vec![
                        iso(e.start, tz),
                        end,
                        "breast milk".into(),
                        method.into(),
                        String::new(),
                        note,
                    ],
                );
            }
            EntryType::Bottle => {
                let t = match e.milk.as_deref() {
                    Some("formula") => "formula",
                    _ => "breast milk",
                };
                push(
                    "feeding",
                    vec![
                        iso(e.start, tz),
                        end,
                        t.into(),
                        "bottle".into(),
                        e.ml.map(|m| m.to_string()).unwrap_or_default(),
                        note,
                    ],
                );
            }
            EntryType::Solids => {
                push(
                    "feeding",
                    vec![
                        iso(e.start, tz),
                        end,
                        "solid food".into(),
                        "parent fed".into(),
                        String::new(),
                        note,
                    ],
                );
            }
            EntryType::Sleep => {
                let nap = e.sleep_kind.as_deref() != Some("night");
                push(
                    "sleep",
                    vec![
                        iso(e.start, tz),
                        end,
                        if nap { "1" } else { "0" }.into(),
                        note,
                    ],
                );
            }
            EntryType::Nappy => {
                let wet = if e.is_wet() { "1" } else { "0" };
                let solid = if e.is_dirty() { "1" } else { "0" };
                push(
                    "diaperchange",
                    vec![
                        iso(e.start, tz),
                        wet.into(),
                        solid.into(),
                        e.colour.clone().unwrap_or_default(),
                        String::new(),
                        note,
                    ],
                );
            }
            EntryType::Tummy => {
                push(
                    "tummytime",
                    vec![iso(e.start, tz), end, String::new(), note],
                );
            }
            EntryType::Temperature => {
                if let Some(t) = e.tenths_c {
                    push(
                        "temperature",
                        vec![format!("{:.1}", t as f64 / 10.0), iso(e.start, tz), note],
                    );
                }
            }
            EntryType::Growth => {
                if let Some(g) = e.weight_g {
                    push(
                        "weight",
                        vec![
                            format!("{:.3}", g as f64 / 1000.0),
                            day(e.start, tz),
                            note.clone(),
                        ],
                    );
                }
                if let Some(mm) = e.length_mm {
                    push(
                        "height",
                        vec![
                            format!("{:.1}", mm as f64 / 10.0),
                            day(e.start, tz),
                            note.clone(),
                        ],
                    );
                }
                if let Some(mm) = e.head_mm {
                    push(
                        "headcircumference",
                        vec![format!("{:.1}", mm as f64 / 10.0), day(e.start, tz), note],
                    );
                }
            }
            EntryType::Note | EntryType::Journal => {
                push("note", vec![note, iso(e.start, tz)]);
            }
            EntryType::Pump => {
                let ml = e.left_ml.unwrap_or(0) + e.right_ml.unwrap_or(0);
                push("pumping", vec![iso(e.start, tz), end, ml.to_string(), note]);
            }
            _ => {}
        }
    }
    for (file, cid, name, fields) in pending {
        if let Some(f) = files.iter_mut().find(|f| f.0 == file) {
            let mut row = vec![
                (f.2.len() + 1).to_string(),
                cid.to_string(),
                name.to_string(),
                String::new(),
            ];
            row.extend(fields);
            f.2.push(row);
        }
    }
    files
        .into_iter()
        .filter(|f| !f.2.is_empty())
        .map(|(name, head, rows)| {
            let mut all = vec![head];
            all.extend(rows);
            (format!("{name}.csv"), write(&all))
        })
        .collect()
}

/// What a Baby Buddy import found: entries, the children's names it saw, and the rows it couldn't read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Imported {
    /// The entries, each with the Baby Buddy child's first name as its `child_id` until the app matches it.
    pub entries: Vec<Entry>,
    /// Rows skipped (a value out of range, a missing time).
    pub skipped: usize,
}

fn parse_time(s: &str, tz: &TimeZone) -> Option<i64> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    if let Ok(t) = s.parse::<jiff::Timestamp>() {
        return Some(t.as_millisecond());
    }
    let s2 = s.replace(' ', "T");
    if let Ok(t) = s2.parse::<jiff::Timestamp>() {
        return Some(t.as_millisecond());
    }
    let s3 = s2.split('.').next().unwrap_or(&s2);
    if let Ok(dt) = s3.parse::<jiff::civil::DateTime>() {
        return dt
            .to_zoned(tz.clone())
            .ok()
            .map(|z| z.timestamp().as_millisecond());
    }
    if let Ok(d) = s.parse::<jiff::civil::Date>() {
        return Some(crate::time::at_minute(d, 12 * 60, tz));
    }
    None
}

fn num(s: &str, lo: f64, hi: f64) -> Option<f64> {
    s.trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v >= lo && *v <= hi)
}

fn truthy(s: &str) -> bool {
    matches!(
        s.trim().to_ascii_lowercase().as_str(),
        "1" | "true" | "yes" | "t"
    )
}

/// Reads one Baby Buddy CSV file (its kind from the columns it has). The person's own id goes in `by`.
pub fn baby_buddy_import(text: &str, by: &str, tz: &TimeZone) -> Imported {
    let mut out = Imported::default();
    if text.len() > MAX_IMPORT {
        out.skipped = 1;
        return out;
    }
    let mut r = csv::ReaderBuilder::new()
        .flexible(true)
        .from_reader(text.as_bytes());
    let Ok(headers) = r.headers().cloned() else {
        return out;
    };
    let col: HashMap<String, usize> = headers
        .iter()
        .enumerate()
        .map(|(i, h)| (h.trim().to_ascii_lowercase(), i))
        .collect();
    let has = |k: &str| col.contains_key(k);
    let kind = if has("method") || has("type") && has("amount") && has("start") && !has("solid") {
        "feeding"
    } else if has("nap") {
        "sleep"
    } else if has("wet") || has("solid") {
        "diaperchange"
    } else if has("milestone") {
        "tummytime"
    } else if has("temperature") {
        "temperature"
    } else if has("weight") {
        "weight"
    } else if has("height") {
        "height"
    } else if has("head_circumference") {
        "headcircumference"
    } else if has("note") {
        "note"
    } else if has("amount") && has("start") {
        "pumping"
    } else {
        return out;
    };
    for rec in r.records() {
        let Ok(rec) = rec else {
            out.skipped += 1;
            continue;
        };
        let get = |k: &str| {
            col.get(k)
                .and_then(|i| rec.get(*i))
                .unwrap_or("")
                .to_string()
        };
        let child = {
            let n = get("child_first_name");
            if n.trim().is_empty() {
                get("child_id")
            } else {
                n
            }
        };
        let child = child.trim().chars().take(100).collect::<String>();
        let note = Some(get("notes"))
            .filter(|n| !n.trim().is_empty())
            .map(|n| n.chars().take(5000).collect());
        let start = parse_time(&get("start"), tz)
            .or_else(|| parse_time(&get("time"), tz))
            .or_else(|| parse_time(&get("date"), tz));
        let Some(start) = start else {
            out.skipped += 1;
            continue;
        };
        let end =
            parse_time(&get("end"), tz).filter(|e| *e >= start && *e - start < 2 * crate::DAY);
        let mut e = Entry::new(&child, EntryType::Note, start, by);
        e.end = end;
        e.note = note;
        let ok = match kind {
            "feeding" => {
                let method = get("method").to_ascii_lowercase();
                let t = get("type").to_ascii_lowercase();
                let amount = num(&get("amount"), 0.0, 1000.0).map(|v| v.round() as i64);
                if method.contains("breast") {
                    e.kind = EntryType::Breast;
                    let side = if method.starts_with("right") {
                        Side::Right
                    } else {
                        Side::Left
                    };
                    if let Some(end) = end {
                        e.segments = vec![Segment {
                            side,
                            start,
                            end: Some(end),
                        }];
                    }
                    true
                } else if t.contains("solid") {
                    e.kind = EntryType::Solids;
                    true
                } else {
                    e.kind = EntryType::Bottle;
                    e.ml = amount;
                    e.milk = Some(
                        if t.contains("formula") {
                            "formula"
                        } else {
                            "expressed"
                        }
                        .to_string(),
                    );
                    true
                }
            }
            "sleep" => {
                e.kind = EntryType::Sleep;
                e.sleep_kind = Some(if truthy(&get("nap")) { "nap" } else { "night" }.into());
                end.is_some()
            }
            "diaperchange" => {
                e.kind = EntryType::Nappy;
                e.wet = Some(if truthy(&get("wet")) {
                    Wet::Normal
                } else {
                    Wet::None
                });
                e.dirty = Some(truthy(&get("solid")));
                e.colour = Some(get("color")).filter(|c| !c.trim().is_empty());
                true
            }
            "tummytime" => {
                e.kind = EntryType::Tummy;
                end.is_some()
            }
            "temperature" => {
                e.kind = EntryType::Temperature;
                // °F written by a Baby Buddy set to Fahrenheit becomes °C
                let t = num(&get("temperature"), 30.0, 110.0).map(|v| {
                    if v > 45.0 {
                        (v - 32.0) / 1.8
                    } else {
                        v
                    }
                });
                e.tenths_c = t
                    .filter(|c| (30.0..=45.0).contains(c))
                    .map(|c| (c * 10.0).round() as i64);
                e.tenths_c.is_some()
            }
            "weight" => {
                e.kind = EntryType::Growth;
                e.weight_g = num(&get("weight"), 0.3, 60.0).map(|kg| (kg * 1000.0).round() as i64);
                e.weight_g.is_some()
            }
            "height" => {
                e.kind = EntryType::Growth;
                e.length_mm = num(&get("height"), 20.0, 150.0).map(|cm| (cm * 10.0).round() as i64);
                e.length_mm.is_some()
            }
            "headcircumference" => {
                e.kind = EntryType::Growth;
                e.head_mm = num(&get("head_circumference"), 20.0, 70.0)
                    .map(|cm| (cm * 10.0).round() as i64);
                e.head_mm.is_some()
            }
            "note" => {
                e.kind = EntryType::Note;
                e.note = Some(get("note").chars().take(5000).collect())
                    .filter(|n: &String| !n.trim().is_empty());
                e.note.is_some()
            }
            _ => {
                e.kind = EntryType::Pump;
                e.left_ml = num(&get("amount"), 0.0, 2000.0).map(|v| v.round() as i64);
                e.left_ml.is_some()
            }
        };
        if ok && !child.is_empty() {
            out.entries.push(e);
        } else {
            out.skipped += 1;
        }
    }
    out
}

/// Whether an imported entry is already here (same child, kind and start to the minute): imports only add what
/// isn't there.
pub fn already_here(new: &Entry, have: &[Entry]) -> bool {
    have.iter().any(|h| {
        h.child_id == new.child_id && h.kind == new.kind && (h.start - new.start).abs() < 60_000
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;

    fn tz() -> TimeZone {
        TimeZone::get("Australia/Sydney").unwrap()
    }

    fn bub() -> Child {
        Child {
            id: "c1".into(),
            name: "Bub".into(),
            ..Child::default()
        }
    }

    fn sample() -> Vec<Entry> {
        let base = 1_797_000_000_000;
        let mut f = Entry::new("c1", EntryType::Breast, base, "p");
        f.end = Some(base + 20 * 60_000);
        f.segments = vec![Segment {
            side: Side::Right,
            start: base,
            end: Some(base + 20 * 60_000),
        }];
        let mut b = Entry::new("c1", EntryType::Bottle, base + 3_600_000, "p");
        b.ml = Some(120);
        b.milk = Some("formula".into());
        let mut n = Entry::new("c1", EntryType::Nappy, base + 7_200_000, "p");
        n.wet = Some(Wet::Normal);
        n.dirty = Some(true);
        n.note = Some("=cmd|' /C calc'!A0".into());
        let mut s = Entry::new("c1", EntryType::Sleep, base + 9_000_000, "p");
        s.end = Some(base + 12_600_000);
        s.sleep_kind = Some("nap".into());
        let mut t = Entry::new("c1", EntryType::Temperature, base + 10_000_000, "p");
        t.tenths_c = Some(379);
        let mut g = Entry::new("c1", EntryType::Growth, base + 11_000_000, "p");
        g.weight_g = Some(4120);
        g.length_mm = Some(545);
        vec![f, b, n, s, t, g]
    }

    #[test]
    fn our_csv_has_a_plain_header_and_a_row_each() {
        let rows = csv_rows(&sample(), &[bub()], &tz());
        assert_eq!(rows.len(), 7);
        assert_eq!(rows[0][0], "Child");
        assert_eq!(rows[1][0], "Bub");
        assert_eq!(rows[1][6], "20");
        assert_eq!(rows[5][11], "37.9");
    }

    #[test]
    fn baby_buddy_round_trip() {
        let files = baby_buddy_export(&sample(), &[bub()], &tz());
        let names: Vec<&str> = files.iter().map(|f| f.0.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "feeding.csv",
                "sleep.csv",
                "diaperchange.csv",
                "temperature.csv",
                "weight.csv",
                "height.csv"
            ]
        );
        let mut back = Vec::new();
        for (_, text) in &files {
            let i = baby_buddy_import(text, "me", &tz());
            assert_eq!(i.skipped, 0);
            back.extend(i.entries);
        }
        assert_eq!(
            back.len(),
            7,
            "a growth entry becomes a weight and a height"
        );
        let feeds: Vec<&Entry> = back.iter().filter(|e| e.kind.is_feed()).collect();
        assert_eq!(feeds.len(), 2);
        assert_eq!(feeds[0].last_side(), Some(Side::Right));
        assert_eq!(feeds[1].ml, Some(120));
        assert!(back.iter().any(|e| e.is_dirty() && e.is_wet()));
        assert!(back.iter().any(|e| e.tenths_c == Some(379)));
        assert!(back.iter().any(|e| e.weight_g == Some(4120)));
        assert!(back.iter().any(|e| e.length_mm == Some(545)));
        assert!(back.iter().all(|e| e.child_id == "Bub"));
        for e in &back {
            assert!(already_here(e, &back));
        }
    }

    #[test]
    fn old_baby_buddy_files_and_bad_rows() {
        let text = "id,child_id,child_first_name,child_last_name,start,end,duration,type,method,amount,notes\n\
                    1,1,Sam,Smith,2024-05-01 03:02:00,2024-05-01 03:20:00,00:18:00,breast milk,left breast,,\n\
                    2,1,Sam,Smith,soon,,,formula,bottle,90,\n\
                    3,1,Sam,Smith,2024-05-01T05:00:00+10:00,,,formula,bottle,99999,\n";
        let i = baby_buddy_import(text, "me", &tz());
        assert_eq!(i.skipped, 1);
        assert_eq!(i.entries.len(), 2);
        assert_eq!(i.entries[1].ml, None, "an amount out of range is left out");
        let f = baby_buddy_import("temperature,time\n99.5,2024-05-01 01:00\n", "me", &tz());
        assert_eq!(f.skipped, 1, "no child");
        let f = baby_buddy_import(
            "child_first_name,temperature,time\nSam,99.5,2024-05-01 01:00\n",
            "me",
            &tz(),
        );
        assert_eq!(
            f.entries[0].tenths_c,
            Some(375),
            "Fahrenheit read as Celsius"
        );
        assert!(baby_buddy_import("not,a,known\n1,2,3", "me", &tz())
            .entries
            .is_empty());
        assert!(baby_buddy_import("\u{0}\u{1}garbage", "me", &tz())
            .entries
            .is_empty());
    }
}
