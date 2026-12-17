//! Your data and Backups (design handover §7.7, §7.8, §9.6): Little Joey's backup (Plenty Core's Export everything
//! zip: every record and the settings), bringing one back (adding only what isn't there), the CSV (Plenty Core's
//! formula guard on), Baby Buddy both ways, and the report for the nurse or GP as a PDF ("These are the family's own
//! records. They are not medical advice."). Daily backups go to the app's own `backups` folder, the newest 7 kept.

use std::collections::HashMap;
use std::io::Cursor;

use littlejoey::model::{Child, Record};
use plenty_backup::csv::{line, Quote};
use plenty_backup::everything::{self, Entry as ZipEntry, Info, Part};
use plenty_store::binfile;
use serde_json::{json, Value};

use crate::keep::Kept;
use crate::phone::{tz, Phone};

/// The backup file's name for now ("plenty-littlejoey-2026-12-16-0302.zip").
pub fn backup_name(phone: &dyn Phone) -> String {
    let z = littlejoey::time::zoned(phone.now(), &tz(phone));
    format!("plenty-littlejoey-{}.zip", z.strftime("%Y-%m-%d-%H%M"))
}

/// Little Joey's backup: every record (with its id and share), the recycle bin (Plenty Core's `bin.json`, each with
/// its deletion day) and the settings.
pub fn backup(k: &Kept, phone: &dyn Phone) -> Result<Vec<u8>, String> {
    let now = phone.now();
    let records: Vec<Value> = k
        .store
        .list(littlejoey::COLLECTION)
        .unwrap_or_default()
        .into_iter()
        .map(|s| json!({"id": s.id, "share": s.share, "deleted": s.deleted, "data": s.data}))
        .collect();
    let data =
        serde_json::to_vec(&json!({"collection": littlejoey::COLLECTION, "records": records}))
            .map_err(|e| e.to_string())?;
    let settings = k.settings.to_json().into_bytes();
    let parts = vec![
        Part::new("data:littlejoey", &["data"], move || {
            Ok(ZipEntry::bytes("data/littlejoey.json", data))
        }),
        Part::new("settings", &["settings"], move || {
            Ok(ZipEntry::bytes("settings.json", settings))
        }),
        everything::bin_part(|| {
            binfile::write(&k.store, &[littlejoey::COLLECTION], now).map_err(|e| e.to_string())
        }),
    ];
    let info = Info {
        app: crate::APP_ID.into(),
        app_name: crate::w("app_name"),
        version: Some(crate::VERSION.into()),
        made: phone.now(),
    };
    let mut out = Cursor::new(Vec::new());
    everything::write(&mut out, parts, &info).map_err(|e| e.to_string())?;
    Ok(out.into_inner())
}

/// Brings a backup back: records that aren't here are added, and the bin's go back into the bin with their own
/// deletion day (Plenty Core's `bin.json`; a backup made before it kept them in `data/littlejoey.json` marked as
/// deleted, and those still come back to the bin); settings are taken in. Gives how many records were added.
pub fn restore(k: &mut Kept, phone: &dyn Phone, zip: &[u8]) -> Result<usize, String> {
    let mut data = Vec::new();
    let Some(opened) = everything::open(Cursor::new(zip), &mut data).map_err(|e| e.to_string())?
    else {
        return Err(crate::w("lj_not_a_backup"));
    };
    let v: Value = serde_json::from_slice(&data).map_err(|_| crate::w("lj_not_a_backup"))?;
    let mut added = 0;
    for r in v
        .get("records")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let (Some(id), Some(d)) = (r.get("id").and_then(Value::as_str), r.get("data")) else {
            continue;
        };
        if id.is_empty()
            || id.len() > 128
            || k.store
                .get(littlejoey::COLLECTION, id)
                .ok()
                .flatten()
                .is_some()
        {
            continue;
        }
        if Record::from_value(d.clone()).is_err() {
            continue;
        }
        if k.store
            .put(littlejoey::COLLECTION, id, d.clone(), phone.now())
            .is_ok()
        {
            added += 1;
            // a backup made before bin.json kept the bin's records here, marked as deleted
            if r.get("deleted").and_then(Value::as_bool) == Some(true) {
                let _ = k.store.delete(littlejoey::COLLECTION, id, phone.now());
            }
        }
    }
    if let Some(bin) = opened.bin() {
        added +=
            binfile::restore(&k.store, bin, &[littlejoey::COLLECTION], phone.now()).unwrap_or(0);
    }
    let _ = k.save();
    Ok(added)
}

/// Whether a daily backup is due (the last over 24 hours ago).
pub fn backup_due(last: i64, now: i64) -> bool {
    now - last >= littlejoey::DAY
}

/// Writes a daily backup into `dir`, keeping the newest 7.
pub fn daily_backup(k: &Kept, phone: &dyn Phone, dir: &std::path::Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let bytes = backup(k, phone)?;
    std::fs::write(dir.join(backup_name(phone)), bytes).map_err(|e| e.to_string())?;
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.starts_with("plenty-littlejoey-") && n.ends_with(".zip"))
        .collect();
    names.sort();
    while names.len() > 7 {
        let old = names.remove(0);
        let _ = std::fs::remove_file(dir.join(old));
    }
    Ok(())
}

/// Little Joey's CSV (one file for every entry), each cell through Plenty Core's formula guard.
pub fn csv(k: &Kept, phone: &dyn Phone) -> String {
    let rows = littlejoey::export::csv_rows(&k.entries(), &k.children(), &tz(phone));
    rows.iter().map(|r| line(r, Quote::WhenNeeded)).collect()
}

/// Baby Buddy's files: (name, CSV).
pub fn baby_buddy(k: &Kept, phone: &dyn Phone) -> Vec<(String, String)> {
    littlejoey::export::baby_buddy_export(&k.entries(), &k.children(), &tz(phone))
}

/// Brings in a Baby Buddy CSV: entries matched to children by first name (a child made for a name not here), only
/// what isn't there already. Gives how many entries were added.
pub fn baby_buddy_import(
    k: &mut Kept,
    phone: &dyn Phone,
    prefix: &str,
    text: &str,
    me: &str,
) -> usize {
    let got = littlejoey::export::baby_buddy_import(text, me, &tz(phone));
    let have = k.entries();
    let mut ids: HashMap<String, String> = k
        .children()
        .into_iter()
        .map(|c| (c.name.to_lowercase(), c.id))
        .collect();
    let mut added = 0;
    for mut e in got.entries {
        let name = e.child_id.clone();
        let cid = match ids.get(&name.to_lowercase()) {
            Some(id) => id.clone(),
            None => {
                let id = crate::act::next_id(k, phone, prefix);
                let c = Child {
                    name: name.clone(),
                    born: Some(e.start),
                    ..Child::default()
                };
                if k.put(&id, &Record::Child(c), phone.now()).is_err() {
                    continue;
                }
                ids.insert(name.to_lowercase(), id.clone());
                id
            }
        };
        e.child_id = cid;
        if littlejoey::export::already_here(&e, &have) {
            continue;
        }
        let id = crate::act::next_id(k, phone, prefix);
        if k.put(&id, &Record::Entry(e), phone.now()).is_ok() {
            added += 1;
        }
    }
    added
}

/// The report for the nurse or GP: the last `days` days for `child`, as an A4 PDF.
pub fn report(k: &Kept, phone: &dyn Phone, child: &Child, days: i64) -> Result<Vec<u8>, String> {
    use plenty_pdf::document::{write, Block, Doc};
    let zone = tz(phone);
    let on = littlejoey::settings::Trackers::from(&k.settings);
    let entries = k.entries();
    let mut blocks = vec![Block::Paragraph {
        text: crate::w("lj_report_footer"),
    }];
    let today = littlejoey::time::date_of(phone.now(), &zone);
    let mut d = today;
    blocks.push(Block::Heading {
        level: 2,
        text: crate::w("lj_day_by_day"),
    });
    for _ in 0..days.clamp(1, 60) {
        let t = littlejoey::day::totals(&entries, &child.id, d, &zone, &on);
        let sleep = littlejoey::day::sleep_split(&entries, &child.id, d, &zone);
        blocks.push(Block::Item {
            depth: 0,
            marker: "•".into(),
            text: format!(
                "{}: {} · {} · {} · {} {}",
                d,
                crate::fill("lj_n_feeds", &[&t.feeds.to_string()]),
                crate::fill("lj_n_ml", &[&t.ml.to_string()]),
                crate::fill("lj_n_sleep", &[&littlejoey::time::span(sleep)]),
                t.wet,
                crate::w("lj_wet_dirty_short").replace("%1$s", &t.dirty.to_string())
            ),
            done: false,
        });
        let Ok(prev) = d.yesterday() else { break };
        d = prev;
    }
    let since = phone.now() - days.clamp(1, 60) * littlejoey::DAY;
    let mut growth: Vec<_> = entries
        .iter()
        .filter(|e| {
            e.child_id == child.id
                && e.start >= since
                && e.kind == littlejoey::model::EntryType::Growth
        })
        .collect();
    growth.sort_by_key(|e| e.start);
    if !growth.is_empty() {
        blocks.push(Block::Heading {
            level: 2,
            text: crate::w("lj_growth"),
        });
        for e in growth {
            blocks.push(Block::Item {
                depth: 0,
                marker: "•".into(),
                text: format!(
                    "{}: {}",
                    littlejoey::time::date_of(e.start, &zone),
                    littlejoey::view::entry_detail(e)
                ),
                done: false,
            });
        }
    }
    let mut meds: Vec<_> = entries
        .iter()
        .filter(|e| {
            e.child_id == child.id
                && e.start >= since
                && e.kind == littlejoey::model::EntryType::Medicine
        })
        .collect();
    meds.sort_by_key(|e| e.start);
    if !meds.is_empty() {
        blocks.push(Block::Heading {
            level: 2,
            text: crate::w("lj_medicines_given"),
        });
        for e in meds {
            let when = format!(
                "{} {}",
                littlejoey::time::date_of(e.start, &zone),
                littlejoey::time::clock(e.start, &zone, false)
            );
            blocks.push(Block::Item {
                depth: 0,
                marker: "•".into(),
                text: format!(
                    "{when}: {} {}",
                    e.name.clone().unwrap_or_default(),
                    e.given.clone().unwrap_or_default()
                ),
                done: false,
            });
        }
    }
    blocks.push(Block::Rule);
    blocks.push(Block::Paragraph {
        text: crate::w("lj_report_footer"),
    });
    let doc = Doc {
        title: crate::fill("lj_report_title", &[&child.name]),
        blocks,
    };
    write(&doc).map_err(|_| crate::w("lj_report_failed"))
}

/// Keeps a photo picked for a moment: where it was taken is taken out first (Plenty Core's `plenty-photo`), then
/// it's kept by its hash in the store's files. Gives the hash.
pub fn keep_photo(k: &Kept, mut bytes: Vec<u8>) -> Result<String, String> {
    if bytes.len() > 30 * 1024 * 1024 || littlejoey::book::jpeg_size(&bytes).is_none() {
        return Err(crate::w("lj_photo_not_jpeg"));
    }
    plenty_photo::exif::strip_location(&mut bytes);
    let (hash, _) = k
        .store
        .keep_file(&mut Cursor::new(bytes), 30 * 1024 * 1024)
        .map_err(|e| e.to_string())?;
    Ok(hash.as_str().to_string())
}

fn photo(k: &Kept, hash: &str) -> Option<(Vec<u8>, u32, u32)> {
    use std::io::Read;
    let h = plenty_model::source::FileHash::parse(hash)?;
    let mut f = k.store.open_kept(&h).ok()?;
    let mut b = Vec::new();
    f.read_to_end(&mut b).ok()?;
    let (w, h) = littlejoey::book::jpeg_size(&b)?;
    Some((b, w, h))
}

/// The baby book: every first, moment and journal entry, oldest first, with its photo, as an A4 PDF.
pub fn baby_book(k: &Kept, phone: &dyn Phone, child: &Child) -> Result<Vec<u8>, String> {
    use plenty_pdf::document::{write, Block, Doc};
    let mut blocks = Vec::new();
    for m in littlejoey::book::moments(&k.entries(), child, &tz(phone)) {
        blocks.push(Block::Heading {
            level: 2,
            text: m.title,
        });
        blocks.push(Block::Paragraph { text: m.when });
        if let Some((jpeg, width, height)) = m.photo.as_deref().and_then(|h| photo(k, h)) {
            blocks.push(Block::Picture {
                jpeg,
                width,
                height,
            });
        }
        if !m.note.is_empty() {
            blocks.push(Block::Paragraph { text: m.note });
        }
        blocks.push(Block::Rule);
    }
    let doc = Doc {
        title: crate::fill("lj_book_title", &[&child.name]),
        blocks,
    };
    write(&doc).map_err(|_| crate::w("lj_book_failed"))
}

/// The monthly photo card: the photo with "1 month old" and the day under it, a page of its own (the original
/// photo is kept as it was).
pub fn monthly_card(
    k: &Kept,
    phone: &dyn Phone,
    child: &Child,
    hash: &str,
) -> Result<Vec<u8>, String> {
    use plenty_pdf::document::{write, Block, Doc};
    let (big, day) = littlejoey::book::card_caption(child, phone.now(), &tz(phone));
    let mut blocks = Vec::new();
    if let Some((jpeg, width, height)) = photo(k, hash) {
        blocks.push(Block::Picture {
            jpeg,
            width,
            height,
        });
    }
    blocks.push(Block::Paragraph { text: day });
    write(&Doc { title: big, blocks }).map_err(|_| crate::w("lj_book_failed"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phone::Phone;
    use std::path::PathBuf;

    struct P;
    impl Phone for P {
        fn now(&self) -> i64 {
            1_797_000_000_000
        }
        fn zone(&self) -> String {
            "Australia/Sydney".into()
        }
        fn seed(&self) -> u64 {
            7
        }
        fn data_dir(&self) -> Option<PathBuf> {
            None
        }
    }

    #[test]
    fn backup_then_restore_adds_only_what_is_missing() {
        let a = tempfile::tempdir().unwrap();
        let mut k = Kept::open(a.path()).unwrap();
        let c = crate::act::add_child(
            &mut k,
            &P,
            "",
            "Bub",
            false,
            Some(0),
            None,
            littlejoey::model::Fed::Both,
        )
        .unwrap();
        let who = littlejoey::act::Who {
            id: "me".into(),
            name: "Me".into(),
            device: "d".into(),
        };
        crate::act::log(
            &mut k,
            &P,
            "",
            littlejoey::act::nappy(&c, "wet", P.now(), &who).unwrap(),
        )
        .unwrap();
        let zip = backup(&k, &P).unwrap();
        let b = tempfile::tempdir().unwrap();
        let mut k2 = Kept::open(b.path()).unwrap();
        assert_eq!(restore(&mut k2, &P, &zip).unwrap(), 2);
        assert_eq!(
            restore(&mut k2, &P, &zip).unwrap(),
            0,
            "only what isn't there"
        );
        assert!(restore(&mut k2, &P, b"not a zip").is_err());
        assert!(csv(&k2, &P).starts_with("Child,"));
        let pdf = report(&k2, &P, &k2.children()[0], 7).unwrap();
        assert!(pdf.starts_with(b"%PDF-"));
        let files = baby_buddy(&k2, &P);
        let back = tempfile::tempdir().unwrap();
        let mut k3 = Kept::open(back.path()).unwrap();
        let (_, text) = &files[0];
        assert_eq!(baby_buddy_import(&mut k3, &P, "", text, "me"), 1);
        assert_eq!(baby_buddy_import(&mut k3, &P, "", text, "me"), 0);
        assert_eq!(k3.children()[0].name, "Bub");
        let dir = back.path().join("backups");
        for _ in 0..9 {
            daily_backup(&k2, &P, &dir).unwrap();
        }
        assert!(std::fs::read_dir(&dir).unwrap().count() <= 7);
    }

    #[test]
    fn the_bin_goes_in_the_backup_and_comes_back_to_the_bin() {
        let a = tempfile::tempdir().unwrap();
        let mut k = Kept::open(a.path()).unwrap();
        let c = crate::act::add_child(
            &mut k,
            &P,
            "",
            "Bub",
            false,
            Some(0),
            None,
            littlejoey::model::Fed::Both,
        )
        .unwrap();
        let who = littlejoey::act::Who {
            id: "me".into(),
            name: "Me".into(),
            device: "d".into(),
        };
        let gone = crate::act::log(
            &mut k,
            &P,
            "",
            littlejoey::act::nappy(&c, "wet", P.now(), &who).unwrap(),
        )
        .unwrap();
        crate::act::delete(&mut k, &P, &gone);
        assert_eq!(k.bin().len(), 1);
        let zip = backup(&k, &P).unwrap();
        let b = tempfile::tempdir().unwrap();
        let mut k2 = Kept::open(b.path()).unwrap();
        assert_eq!(
            restore(&mut k2, &P, &zip).unwrap(),
            2,
            "the child and the binned nappy"
        );
        let bin = k2.bin();
        assert_eq!(bin.len(), 1, "the binned entry is back in the bin");
        assert_eq!(bin[0].0, gone);
        assert!(k2
            .store
            .list(littlejoey::COLLECTION)
            .unwrap()
            .iter()
            .all(|s| s.id != gone));
        // in Plenty Core's bin.json, not in the data file
        let mut data = Vec::new();
        let opened = everything::open(Cursor::new(&zip), &mut data)
            .unwrap()
            .unwrap();
        assert!(opened.bin().is_some());
        assert!(!String::from_utf8(data).unwrap().contains(&gone));
        // a backup made before bin.json: the bin's records in data/littlejoey.json, marked as deleted
        let records: Vec<Value> = k
            .store
            .list(littlejoey::COLLECTION)
            .unwrap()
            .into_iter()
            .chain(k.store.bin(littlejoey::COLLECTION).unwrap())
            .map(|s| json!({"id": s.id, "share": s.share, "deleted": s.deleted, "data": s.data}))
            .collect();
        let data =
            serde_json::to_vec(&json!({"collection": littlejoey::COLLECTION, "records": records}))
                .unwrap();
        let parts = vec![Part::new("data:littlejoey", &["data"], move || {
            Ok(ZipEntry::bytes("data/littlejoey.json", data))
        })];
        let info = Info {
            app: crate::APP_ID.into(),
            app_name: "Little Joey".into(),
            version: Some("0.1.0".into()),
            made: P.now(),
        };
        let mut old = Cursor::new(Vec::new());
        everything::write(&mut old, parts, &info).unwrap();
        let c = tempfile::tempdir().unwrap();
        let mut k3 = Kept::open(c.path()).unwrap();
        assert_eq!(restore(&mut k3, &P, &old.into_inner()).unwrap(), 2);
        assert_eq!(
            k3.bin().len(),
            1,
            "the old file's binned entry is in the bin"
        );
    }
}
