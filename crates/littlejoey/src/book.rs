//! The baby book and the monthly photo card (design handover 5.19 and §6 #9): what goes in, in order, and a JPEG's
//! size for laying out its photos. The app writes them as PDFs with Plenty Core's `plenty-pdf`. Photos stay on this
//! phone; the PDF is made here and only leaves when the person shares it.
//!
//! ```
//! assert_eq!(littlejoey::book::jpeg_size(&[0xFF, 0xD8, 0xFF, 0xD9]), None);
//! ```

use jiff::tz::TimeZone;

use crate::model::{Child, Entry, EntryType};
use crate::words::{fill, w};

/// One page's worth: a moment or a first.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Moment {
    /// What it was ("First smile").
    pub title: String,
    /// When ("Thu 12 Feb 2027 · 6 weeks old").
    pub when: String,
    /// The family's words.
    pub note: String,
    /// The photo's hash, if it has one.
    pub photo: Option<String>,
}

/// The book's moments for `child`, oldest first.
pub fn moments(entries: &[Entry], child: &Child, tz: &TimeZone) -> Vec<Moment> {
    let mut v: Vec<&Entry> = entries
        .iter()
        .filter(|e| {
            e.child_id == child.id
                && matches!(
                    e.kind,
                    EntryType::First | EntryType::Moment | EntryType::Journal
                )
        })
        .collect();
    v.sort_by_key(|e| e.start);
    v.into_iter()
        .map(|e| {
            let day = crate::time::zoned(e.start, tz)
                .strftime("%a %-d %b %Y")
                .to_string();
            let age = child
                .born
                .map(|b| {
                    crate::age::age_now(b, e.start, tz, crate::age::AgeFormat::WeeksThenMonths)
                })
                .map(|a| format!(" · {a}"))
                .unwrap_or_default();
            Moment {
                title: e
                    .name
                    .clone()
                    .unwrap_or_else(|| crate::view::entry_title(e)),
                when: format!("{day}{age}"),
                note: e.note.clone().unwrap_or_default(),
                photo: e.photo_hashes.first().cloned(),
            }
        })
        .collect()
}

/// The monthly card's words: "1 month old" and the day.
pub fn card_caption(child: &Child, now: i64, tz: &TimeZone) -> (String, String) {
    let months = child
        .born
        .map(|b| {
            crate::age::months_between(crate::time::date_of(b, tz), crate::time::date_of(now, tz))
        })
        .unwrap_or(0)
        .max(0);
    let big = if months == 1 {
        w("lj_one_month_old")
    } else {
        fill("lj_months_old", &[&months.to_string()])
    };
    (
        format!("{} · {big}", child.name),
        crate::time::zoned(now, tz)
            .strftime("%-d %B %Y")
            .to_string(),
    )
}

/// A JPEG's width and height, from its frame header; None for anything that isn't one.
pub fn jpeg_size(b: &[u8]) -> Option<(u32, u32)> {
    if b.get(..2)? != [0xFF, 0xD8] {
        return None;
    }
    let mut i = 2usize;
    while i + 4 <= b.len() {
        if *b.get(i)? != 0xFF {
            return None;
        }
        let marker = *b.get(i + 1)?;
        if marker == 0xD9 || marker == 0xDA {
            return None;
        }
        let len = usize::from(*b.get(i + 2)?) << 8 | usize::from(*b.get(i + 3)?);
        if matches!(marker, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF) {
            let h = u32::from(*b.get(i + 5)?) << 8 | u32::from(*b.get(i + 6)?);
            let wdt = u32::from(*b.get(i + 7)?) << 8 | u32::from(*b.get(i + 8)?);
            return (h > 0 && wdt > 0).then_some((wdt, h));
        }
        i += 2 + len;
    }
    None
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn a_jpeg_frame_header_gives_its_size() {
        // SOI, an APP0 of 4 bytes, SOF0 with height 300 and width 400
        let j = [
            0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x04, 0x00, 0x00, 0xFF, 0xC0, 0x00, 0x11, 0x08, 0x01,
            0x2C, 0x01, 0x90, 0x03,
        ];
        assert_eq!(jpeg_size(&j), Some((400, 300)));
        assert_eq!(jpeg_size(b"PNG"), None);
        assert_eq!(jpeg_size(&[0xFF, 0xD8, 0xFF]), None);
    }

    #[test]
    fn moments_in_order_with_ages_and_the_card() {
        let tz = TimeZone::get("Australia/Sydney").unwrap();
        let c = Child {
            id: "c".into(),
            name: "Bub".into(),
            born: Some(0),
            ..Child::default()
        };
        let mut a = Entry::new("c", EntryType::First, 50 * crate::DAY, "p");
        a.name = Some("First smile".into());
        a.photo_hashes = vec!["h".into()];
        let b = Entry::new("c", EntryType::Journal, 10 * crate::DAY, "p");
        let m = moments(&[a, b], &c, &tz);
        assert_eq!(m.len(), 2);
        assert_eq!(m[1].title, "First smile");
        assert_eq!(m[1].photo.as_deref(), Some("h"));
        assert!(m[1].when.contains("weeks old") || m[1].when.contains("month"));
        let (big, _) = card_caption(&c, 35 * crate::DAY, &tz);
        assert_eq!(big, "Bub · 1 month old");
    }
}
