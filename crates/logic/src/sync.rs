//! Plenty Connect (design handover §9.4, §9.5): one round of push and pull for the `littlejoey` collection through
//! Plenty Core's engine, a sync 5 seconds after each change and when the app comes to the front, and the live
//! channel's news (`plenty_sync::live`): a change pulls at once; a Need a hand? call shows straight away.

use std::io::Read;

use littlejoey::model::{Nudge, Record};
use plenty_model::record::{Change, Record as SyncRecord};
use plenty_model::source::{FileHash, Pending, SourceError, SyncSource};
use plenty_store::Store;
use plenty_sync::{Client, Engine};

use crate::keep::Kept;
use crate::phone::{Notice, Phone};

/// The store, always syncing Little Joey's collection (even before anything is kept, so a new phone pulls).
pub struct Source<'a>(pub &'a Store);

impl SyncSource for Source<'_> {
    fn collections(&self) -> Vec<String> {
        vec![littlejoey::COLLECTION.to_string()]
    }
    fn pending(&self, collection: &str) -> Result<Vec<Pending>, SourceError> {
        self.0.pending(collection)
    }
    fn sent(&self, collection: &str, id: &str, rev: i64, mark: u64) -> Result<(), SourceError> {
        self.0.sent(collection, id, rev, mark)
    }
    fn apply(&self, record: &SyncRecord) -> Result<(), SourceError> {
        self.0.apply(record)
    }
    fn open_file(&self, hash: &FileHash) -> Result<Box<dyn Read + Send>, SourceError> {
        self.0.open_file(hash)
    }
    fn save_file(&self, hash: &FileHash, data: &mut dyn Read) -> Result<(), SourceError> {
        self.0.save_file(hash, data)
    }
    fn stays_here(&self, change: &Change) -> bool {
        self.0.stays_here(change)
    }
}

/// One round with the server: what was sent and fetched, or the problem in plain words.
pub fn round(client: &Client, k: &mut Kept, phone: &dyn Phone) -> Result<(usize, usize), String> {
    // who's on the server (so a child can be shared with them), as the server last says
    let _ = client.hello();
    let dir = k.dir().to_path_buf();
    if let Err(e) = ready(client, k) {
        crate::keep::SyncInfo::change(&dir, |i| i.problem = e.clone());
        return Err(e);
    }
    // your own things back first after a reinstall or on a new phone (Plenty Core 0.32.0)
    let prefix = client.prefix().unwrap_or_default();
    let back = plenty_store::StoreRestore::new(&k.store, &prefix, &[littlejoey::COLLECTION]);
    let report = match Engine::new(client, &Source(&k.store)).sync_restoring(&back) {
        Ok((r, _)) => r,
        Err(e) => {
            crate::keep::SyncInfo::change(&dir, |i| i.problem = e.message.clone());
            return Err(e.message);
        }
    };
    let now = phone.now();
    crate::keep::SyncInfo::change(&dir, |i| {
        i.last = now;
        i.problem.clear();
    });
    crate::notes::refresh(k, phone);
    phone.widgets_changed();
    phone.log(&format!(
        "sync: sent {} got {}",
        report.sent, report.received
    ));
    Ok((report.sent, report.received))
}

/// An id Little Joey made before the phone joined: 16 hex digits with no prefix (`littlejoey::act::new_id`). The two
/// fixed ids, `nightplan` and `checklist-bedtime`, aren't: each is the household's one record (one night plan with
/// every parent's shifts, one bedtime checklist), written by every parent's phone, the last change winning.
pub fn made_before_joining(id: &str) -> bool {
    id.len() == 16
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Records made before joining take this phone's ids (Plenty Core's `plenty_store::rekey`).
fn rekey(store: &Store, prefix: &str) -> Result<plenty_store::rekey::Moves, String> {
    plenty_store::rekey::on_join(store, littlejoey::COLLECTION, prefix, |id, _| {
        made_before_joining(id).then(|| format!("{prefix}{id}"))
    })
}

/// The child on Today follows its record when it moved.
fn follow_child(k: &mut Kept, moves: &plenty_store::rekey::Moves) {
    if let Some(to) = moves.get(&k.state.child) {
        k.state.child = to.clone();
        let _ = k.save();
    }
}

/// Records made before joining take this phone's ids; the child on Today follows its record.
pub fn own_ids(k: &mut Kept, prefix: &str) -> Result<plenty_store::rekey::Moves, String> {
    let moves = rekey(&k.store, prefix)?;
    follow_child(k, &moves);
    Ok(moves)
}

/// Before the first push to a server: what's there comes down first (a paired phone's records, already sent under
/// its prefix), then the records made before joining take this phone's ids. Nothing is sent until that's done.
fn ready(client: &Client, k: &mut Kept) -> Result<(), String> {
    let prefix = client.prefix().unwrap_or_default();
    let due = plenty_store::rekey::due(&k.store, littlejoey::COLLECTION, &prefix);
    let mut moved = None;
    Engine::new(client, &Source(&k.store))
        .ready_to_push(due, || {
            moved = Some(rekey(&k.store, &prefix)?);
            Ok(())
        })
        .map_err(|e| e.message)?;
    if let Some(m) = moved {
        follow_child(k, &m);
    }
    Ok(())
}

/// The notification number for Need a hand? calls.
pub const HELP_NOTE: i32 = 0x4C4A01;

/// "Need a hand?": a nudge record to the other parents (or whoever is on), kept and sent at once.
pub fn need_a_hand(
    k: &mut Kept,
    phone: &dyn Phone,
    prefix: &str,
    from: &str,
    from_name: &str,
    to: Vec<String>,
) -> Option<String> {
    let n = Nudge {
        from: from.into(),
        from_name: from_name.into(),
        to,
        at: phone.now(),
        ..Nudge::default()
    };
    let id = crate::act::next_id(k, phone, prefix);
    k.put(&id, &Record::Nudge(n), phone.now()).ok()?;
    phone.run_job(crate::phone::jobs::SYNC, true);
    Some(id)
}

/// "I'm coming": answers a call.
pub fn coming(k: &mut Kept, phone: &dyn Phone, nudge_id: &str, me: &str, my_name: &str) -> bool {
    let Some(Record::Nudge(mut n)) = k.record(nudge_id) else {
        return false;
    };
    n.answered_by = Some(me.into());
    n.answered_by_name = Some(my_name.into());
    n.answered_at = Some(phone.now());
    let ok = k.put(nudge_id, &Record::Nudge(n), phone.now()).is_ok();
    phone.hide(HELP_NOTE);
    phone.run_job(crate::phone::jobs::SYNC, true);
    ok
}

/// Shows the calls for `me` that are under 30 minutes old and not answered; and the answer to my own last call.
pub fn show_calls(k: &Kept, phone: &dyn Phone, me: &str) {
    let now = phone.now();
    let mut calls: Vec<Nudge> = k
        .records()
        .into_iter()
        .filter_map(|r| match r {
            Record::Nudge(n) => Some(n),
            _ => None,
        })
        .filter(|n| now - n.at < 30 * 60_000)
        .collect();
    calls.sort_by_key(|n| n.at);
    if let Some(n) = calls
        .iter()
        .rev()
        .find(|n| n.to.iter().any(|t| t == me) && n.answered_at.is_none())
    {
        phone.show(&Notice {
            id: HELP_NOTE,
            channel: "help".into(),
            title: crate::fill("lj_needs_hand", &[&n.from_name]),
            text: littlejoey::time::clock(n.at, &crate::phone::tz(phone), false),
            actions: vec![(format!("coming:{}", n.id), crate::w("lj_im_coming"))],
            ongoing: false,
            counts_from: None,
            open: "family".into(),
            silent: false,
        });
    } else if let Some(n) = calls
        .iter()
        .rev()
        .find(|n| n.from == me && n.answered_at.is_some())
    {
        let who = n.answered_by_name.clone().unwrap_or_default();
        phone.show(&Notice {
            id: HELP_NOTE,
            channel: "help".into(),
            title: crate::fill("lj_is_coming", &[&who]),
            text: String::new(),
            actions: Vec::new(),
            ongoing: false,
            counts_from: None,
            open: "family".into(),
            silent: false,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use littlejoey::act::new_id;
    use littlejoey::model::{Child, Entry, EntryType, NightPlan};
    use littlejoey::COLLECTION;
    use plenty_model::source::SyncSource;

    #[test]
    fn records_made_before_joining_sync_under_the_phones_prefix() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        // before joining: no prefix
        let child = new_id("", 7, 1);
        let entry = new_id("", 7, 2);
        assert!(made_before_joining(&child));
        let c = Child {
            name: "Bub".into(),
            ..Child::default()
        };
        k.put(&child, &Record::Child(c), 1).unwrap();
        let e = Entry::new(&child, EntryType::Nappy, 5, "me_1");
        k.put(&entry, &Record::Entry(e), 1).unwrap();
        let plan = NightPlan {
            child_ids: vec![child.clone()],
            ..NightPlan::default()
        };
        k.put("nightplan", &Record::NightPlan(plan), 1).unwrap();
        k.state.child = child.clone();
        let p = "dev_abcdefgh.";
        let moves = own_ids(&mut k, p).unwrap();
        assert_eq!(moves.len(), 2);
        let mut sent: Vec<String> = k
            .store
            .pending(COLLECTION)
            .unwrap()
            .into_iter()
            .map(|x| x.change.id)
            .collect();
        sent.sort();
        let mut want = vec![
            format!("{p}{child}"),
            format!("{p}{entry}"),
            "nightplan".to_string(),
        ];
        want.sort();
        assert_eq!(sent, want);
        // the entry still finds its child, Today still shows it, the household's night plan names it
        let children = k.children();
        let c = &children[0];
        assert_eq!(c.id, format!("{p}{child}"));
        assert_eq!(k.entries()[0].child_id, c.id);
        assert_eq!(k.state.child, c.id);
        match k.record("nightplan") {
            Some(Record::NightPlan(n)) => assert_eq!(n.child_ids, vec![c.id.clone()]),
            other => panic!("{other:?}"),
        }
        assert!(!made_before_joining("nightplan"));
        assert!(!made_before_joining("checklist-bedtime"));
    }
}
