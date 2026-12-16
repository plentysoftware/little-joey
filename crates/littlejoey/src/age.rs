//! Ages (Settings › Children › Show age as) and corrected age for babies born early (design handover §8.8):
//! corrected age = real age − (40 weeks − weeks along at birth), only with Corrected age on and under 37 weeks,
//! shown until 2 years corrected.
//!
//! ```
//! use littlejoey::age::{age_words, AgeFormat};
//! assert_eq!(age_words(21, AgeFormat::WeeksThenMonths), "3 weeks old");
//! ```

use jiff::civil::Date;
use jiff::tz::TimeZone;

use crate::time::date_of;
use crate::words::{fill, w};

/// How ages are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AgeFormat {
    /// Weeks, then months (the default).
    #[default]
    WeeksThenMonths,
    /// Days, then weeks, then months.
    DaysWeeksMonths,
    /// Months only.
    MonthsOnly,
}

impl AgeFormat {
    /// From the setting `children.ageFormat`.
    pub fn from_key(k: &str) -> AgeFormat {
        match k {
            "days" => AgeFormat::DaysWeeksMonths,
            "months" => AgeFormat::MonthsOnly,
            _ => AgeFormat::WeeksThenMonths,
        }
    }
}

/// Whole calendar months from `born` to `today` (a birthday on the 31st counts at the month's end).
pub fn months_between(born: Date, today: Date) -> i32 {
    let mut m = (i32::from(today.year()) - i32::from(born.year())) * 12 + i32::from(today.month())
        - i32::from(born.month());
    if i32::from(today.day()) < i32::from(born.day()) && today.day() != today.days_in_month() {
        m -= 1;
    }
    m.max(0)
}

fn plural(n: i64, one: &str, many: &str) -> String {
    if n == 1 {
        fill(one, &[&n.to_string()])
    } else {
        fill(many, &[&n.to_string()])
    }
}

/// The words for an age given in days (months counted as 30.44 days when only days are known).
pub fn age_words(days: i64, format: AgeFormat) -> String {
    let months = (days as f64 / 30.4375).floor() as i64;
    age_words_with_months(days, months, format)
}

fn age_words_with_months(days: i64, months: i64, format: AgeFormat) -> String {
    let days = days.max(0);
    let weeks = days / 7;
    if days == 0 {
        return w("lj_age_newborn");
    }
    if months >= 24 {
        let (y, m) = (months / 12, months % 12);
        return if m == 0 {
            plural(y, "lj_age_years_one", "lj_age_years")
        } else {
            fill(
                "lj_age_years_months",
                &[
                    &plural(y, "lj_n_year", "lj_n_years"),
                    &plural(m, "lj_n_month", "lj_n_months"),
                ],
            )
        };
    }
    match format {
        AgeFormat::MonthsOnly if months >= 1 => {
            plural(months, "lj_age_months_one", "lj_age_months")
        }
        AgeFormat::MonthsOnly => plural(weeks.max(0), "lj_age_weeks_one", "lj_age_weeks"),
        AgeFormat::DaysWeeksMonths if days < 14 => plural(days, "lj_age_days_one", "lj_age_days"),
        AgeFormat::WeeksThenMonths if days < 7 => plural(days, "lj_age_days_one", "lj_age_days"),
        _ if weeks < 13 => plural(weeks, "lj_age_weeks_one", "lj_age_weeks"),
        _ => plural(months, "lj_age_months_one", "lj_age_months"),
    }
}

/// The child's age on the day `now` falls on, in words ("3 weeks old").
pub fn age_now(born: i64, now: i64, tz: &TimeZone, format: AgeFormat) -> String {
    let (b, t) = (date_of(born, tz), date_of(now, tz));
    let days = b.until(t).map(|s| i64::from(s.get_days())).unwrap_or(0);
    age_words_with_months(days, i64::from(months_between(b, t)), format)
}

/// Corrected age in days, when it applies: Corrected age on, born under 37 weeks, and under 2 years corrected.
pub fn corrected_days(real_days: i64, weeks_at_birth: f64, on: bool) -> Option<i64> {
    if !on || !(20.0..37.0).contains(&weeks_at_birth) {
        return None;
    }
    let early = ((40.0 - weeks_at_birth) * 7.0).round() as i64;
    let c = real_days - early;
    (c < 2 * 365).then_some(c)
}

/// Both ages, when corrected age applies: "8 weeks old · 4 weeks corrected", or before the due date "3 weeks old ·
/// corrected: due in 2 weeks". Otherwise the real age alone.
pub fn age_with_corrected(
    real_days: i64,
    weeks_at_birth: Option<f64>,
    on: bool,
    format: AgeFormat,
) -> String {
    let real = age_words(real_days, format);
    let Some(c) = weeks_at_birth.and_then(|w| corrected_days(real_days, w, on)) else {
        return real;
    };
    let corrected = if c < 0 {
        let weeks = (-c + 6) / 7;
        fill(
            "lj_corrected_due_in",
            &[&plural(weeks, "lj_n_week", "lj_n_weeks")],
        )
    } else {
        let a = age_words(c, format);
        fill(
            "lj_corrected",
            &[a.trim_end_matches(&*w("lj_age_old_suffix"))],
        )
    };
    format!("{real} · {corrected}")
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        let f = AgeFormat::WeeksThenMonths;
        assert_eq!(age_words(0, f), "Newborn");
        assert_eq!(age_words(1, f), "1 day old");
        assert_eq!(age_words(6, f), "6 days old");
        assert_eq!(age_words(7, f), "1 week old");
        assert_eq!(age_words(90, f), "12 weeks old");
        assert_eq!(age_words(95, f), "3 months old");
        assert_eq!(age_words(10, AgeFormat::DaysWeeksMonths), "10 days old");
        assert_eq!(age_words(20, AgeFormat::MonthsOnly), "2 weeks old");
        assert_eq!(age_words(70, AgeFormat::MonthsOnly), "2 months old");
        assert_eq!(age_words(800, f), "2 years 2 months old");
        assert_eq!(age_words(731, f), "2 years old");
    }

    #[test]
    fn calendar_months() {
        let d = |y, m, day| Date::new(y, m, day).unwrap();
        assert_eq!(months_between(d(2027, 1, 31), d(2027, 2, 28)), 1);
        assert_eq!(months_between(d(2027, 3, 15), d(2027, 4, 14)), 0);
        assert_eq!(months_between(d(2027, 3, 15), d(2027, 4, 15)), 1);
    }

    #[test]
    fn corrected_age() {
        // born at 32 weeks: 8 weeks early
        assert_eq!(corrected_days(56, 32.0, true), Some(0));
        assert_eq!(corrected_days(56, 32.0, false), None);
        assert_eq!(
            corrected_days(56, 38.0, true),
            None,
            "37 weeks or more: real age only"
        );
        assert_eq!(
            corrected_days(56 + 2 * 365, 32.0, true),
            None,
            "until 2 years corrected"
        );
        assert_eq!(
            age_with_corrected(56, Some(36.0), true, AgeFormat::WeeksThenMonths),
            "8 weeks old · 4 weeks corrected"
        );
        assert_eq!(
            age_with_corrected(21, Some(35.0), true, AgeFormat::WeeksThenMonths),
            "3 weeks old · corrected: due in 2 weeks"
        );
        assert_eq!(
            age_with_corrected(21, Some(39.0), true, AgeFormat::WeeksThenMonths),
            "3 weeks old"
        );
    }

    #[test]
    fn today_in_a_zone() {
        let tz = TimeZone::get("Australia/Sydney").unwrap();
        let born = crate::time::at_minute(Date::new(2027, 3, 1).unwrap(), 23 * 60, &tz);
        let now = crate::time::at_minute(Date::new(2027, 3, 22).unwrap(), 60, &tz);
        assert_eq!(
            age_now(born, now, &tz, AgeFormat::WeeksThenMonths),
            "3 weeks old"
        );
    }
}
