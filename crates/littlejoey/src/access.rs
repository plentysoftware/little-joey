//! Who may do what with a child and the records that follow it (design handover §8.5, Declan's answer of 16 December:
//! daycare logs on their own phone as a **log only** person). A child's share says who looks after them: can edit,
//! view only, or log only (`<person>=log`, read with Plenty Core's `share::log_people`).
//!
//! Log only means: add entries and see Today for that child; never change or delete someone else's entries; no
//! Health, Memories or Trends.
//!
//! ```
//! use littlejoey::access::{level, Level};
//! let share = Some("people:per_emily0001=edit,per_daycare01=log");
//! assert_eq!(level("per_declan001", "per_declan001", share), Level::Owner);
//! assert_eq!(level("per_declan001", "per_daycare01", share), Level::Log);
//! assert!(Level::Log.can_add());
//! assert!(!Level::Log.sees_trends());
//! ```

use plenty_model::share::{log_people, Right, Share};

/// What someone can do with a child.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Nothing (not shared with them).
    None,
    /// Log only.
    Log,
    /// View only.
    View,
    /// Can edit.
    Edit,
    /// Their own child.
    Owner,
}

/// The level of `person` for a child owned by `owner` and shared as `share`.
pub fn level(owner: &str, person: &str, share: Option<&str>) -> Level {
    if !owner.is_empty() && owner == person {
        return Level::Owner;
    }
    if log_people(share).iter().any(|p| p == person) {
        return Level::Log;
    }
    match Share::parse(share).right_of(person) {
        Some(Right::Edit) => Level::Edit,
        Some(Right::View) => Level::View,
        None => Level::None,
    }
}

impl Level {
    /// Sees the child and Today.
    pub fn sees(self) -> bool {
        self >= Level::Log
    }

    /// Adds entries (and starts or stops timers).
    pub fn can_add(self) -> bool {
        matches!(self, Level::Log | Level::Edit | Level::Owner)
    }

    /// Changes or deletes an entry logged by `by`, being `me`.
    pub fn can_change(self, by: &str, me: &str) -> bool {
        match self {
            Level::Owner | Level::Edit => true,
            Level::Log => !by.is_empty() && by == me,
            _ => false,
        }
    }

    /// Sees Trends, Health and Memories (not log only).
    pub fn sees_trends(self) -> bool {
        self >= Level::View
    }

    /// Changes the child's details and who looks after them.
    pub fn can_manage(self) -> bool {
        matches!(self, Level::Owner | Level::Edit)
    }

    /// The words for the level, as on Family's list ("Can edit · View only · Log only").
    pub fn words(self) -> String {
        crate::words::w(match self {
            Level::Owner => "lj_level_owner",
            Level::Edit => "lj_level_edit",
            Level::View => "lj_level_view",
            Level::Log => "lj_level_log",
            Level::None => "lj_level_none",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_from_shares() {
        let s = Some("people:per_emily0001=edit,per_nan00001=view,per_daycare01=log");
        assert_eq!(level("per_me", "per_emily0001", s), Level::Edit);
        assert_eq!(level("per_me", "per_nan00001", s), Level::View);
        assert_eq!(level("per_me", "per_daycare01", s), Level::Log);
        assert_eq!(level("per_me", "per_stranger", s), Level::None);
        assert_eq!(level("per_me", "per_x", Some("household")), Level::Edit);
        assert_eq!(
            level(
                "per_me",
                "per_daycare01",
                Some("household;per_daycare01=log")
            ),
            Level::Log
        );
        assert_eq!(level("per_me", "per_x", None), Level::None);
    }

    #[test]
    fn log_only_adds_and_changes_only_their_own() {
        let l = Level::Log;
        assert!(l.sees() && l.can_add());
        assert!(l.can_change("per_daycare01", "per_daycare01"));
        assert!(!l.can_change("per_emily0001", "per_daycare01"));
        assert!(!l.can_change("", "per_daycare01"));
        assert!(!l.sees_trends());
        assert!(!l.can_manage());
        assert!(!Level::View.can_add());
        assert!(Level::View.sees_trends());
        assert!(Level::Edit.can_change("anyone", "me"));
        assert_eq!(Level::Log.words(), "Log only");
    }
}
