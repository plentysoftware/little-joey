//! The growth chart's shaded band (design handover 5.17: "The shaded band is the WHO standard, to compare with. It
//! isn't a target."). The WHO Child Growth Standards' LMS tables for weight, length and head, 0 to 5 years, come
//! from the WHO's own `anthro` package (GPL-3.0, github.com/WorldHealthOrganization/anthro at b776d8a), kept every
//! 7th day (and the last, 1826 days) and read between (`data/who-*.tsv`). The band runs from the 3rd to the 97th percentile, with the median.
//! "Leave it out" (no chart sex) shows no band.
//!
//! ```
//! use littlejoey::growth::{band, Measure};
//! let (low, mid, high) = band(Measure::Weight, "boy", 0).unwrap();
//! assert_eq!(mid, 3346);
//! assert!(low < mid && mid < high);
//! ```

use std::sync::OnceLock;

/// What's measured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Measure {
    /// Weight, in grams.
    Weight,
    /// Length (height from 2 years), in millimetres.
    Length,
    /// Head, in millimetres.
    Head,
}

/// One row: sex (1 boy, 2 girl), age in days, L, M, S.
type Row = (u8, i64, f64, f64, f64);

fn parse(text: &str) -> Vec<Row> {
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .filter_map(|l| {
            let mut it = l.split('\t');
            let sex = it.next()?.trim().parse().ok()?;
            let age = it.next()?.trim().parse().ok()?;
            let lv = it.next()?.trim().parse().ok()?;
            let m = it.next()?.trim().parse().ok()?;
            let s = it.next()?.trim().parse().ok()?;
            Some((sex, age, lv, m, s))
        })
        .collect()
}

fn table(m: Measure) -> &'static [Row] {
    static W: OnceLock<Vec<Row>> = OnceLock::new();
    static L: OnceLock<Vec<Row>> = OnceLock::new();
    static H: OnceLock<Vec<Row>> = OnceLock::new();
    match m {
        Measure::Weight => W.get_or_init(|| parse(include_str!("../data/who-weight.tsv"))),
        Measure::Length => L.get_or_init(|| parse(include_str!("../data/who-length.tsv"))),
        Measure::Head => H.get_or_init(|| parse(include_str!("../data/who-head.tsv"))),
    }
}

/// The L, M and S at `day` days old (read between the kept rows), for `sex` (`boy` or `girl`). None past 1826 days,
/// before birth, or for anything else.
pub fn lms(m: Measure, sex: &str, day: i64) -> Option<(f64, f64, f64)> {
    let code = match sex {
        "boy" => 1,
        "girl" => 2,
        _ => return None,
    };
    let rows: Vec<&Row> = table(m).iter().filter(|r| r.0 == code).collect();
    let i = rows.iter().position(|r| r.1 >= day)?;
    let b = rows.get(i)?;
    if b.1 == day || i == 0 {
        return (b.1 == day).then_some((b.2, b.3, b.4));
    }
    let a = rows.get(i - 1)?;
    let f = (day - a.1) as f64 / (b.1 - a.1) as f64;
    let mix = |x: f64, y: f64| x + (y - x) * f;
    Some((mix(a.2, b.2), mix(a.3, b.3), mix(a.4, b.4)))
}

/// The value at z-score `z` from L, M and S.
pub fn at_z(l: f64, m: f64, s: f64, z: f64) -> f64 {
    if l.abs() < 1e-9 {
        m * (s * z).exp()
    } else {
        m * (1.0 + l * s * z).max(0.0).powf(1.0 / l)
    }
}

/// The z-score of 3rd and 97th percentiles.
const Z97: f64 = 1.880_793_6;

/// The band at `day` days old: (3rd percentile, median, 97th percentile), in grams or millimetres.
pub fn band(m: Measure, sex: &str, day: i64) -> Option<(i64, i64, i64)> {
    let (l, mm, s) = lms(m, sex, day)?;
    let unit = match m {
        Measure::Weight => 1000.0,
        Measure::Length | Measure::Head => 10.0,
    };
    let v = |z| (at_z(l, mm, s, z) * unit).round() as i64;
    Some((v(-Z97), v(0.0), v(Z97)))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn birth_weights_match_the_who_tables() {
        // WHO weight-for-age at birth: boys 3rd 2.5 kg, median 3.3 kg, 97th 4.4 kg; girls median 3.2 kg
        let (lo, mid, hi) = band(Measure::Weight, "boy", 0).unwrap();
        assert!((2490..=2520).contains(&lo), "{lo}");
        assert_eq!(mid, 3346);
        assert!((4350..=4450).contains(&hi), "{hi}");
        assert_eq!(band(Measure::Weight, "girl", 0).unwrap().1, 3232);
    }

    #[test]
    fn read_between_kept_rows_and_none_outside() {
        let a = band(Measure::Length, "girl", 7).unwrap().1;
        let b = band(Measure::Length, "girl", 14).unwrap().1;
        let mid = band(Measure::Length, "girl", 10).unwrap().1;
        assert!(a < mid && mid < b);
        assert!(band(Measure::Head, "boy", 1826).is_some());
        assert!(band(Measure::Head, "boy", 1827).is_none());
        assert!(band(Measure::Head, "boy", -1).is_none());
        assert!(
            band(Measure::Weight, "", 10).is_none(),
            "Leave it out: no band"
        );
    }

    #[test]
    fn each_table_has_both_sexes_to_five_years() {
        for m in [Measure::Weight, Measure::Length, Measure::Head] {
            assert_eq!(table(m).len(), 524);
        }
    }
}
