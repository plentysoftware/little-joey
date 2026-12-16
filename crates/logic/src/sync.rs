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
    let report = match Engine::new(client, &Source(&k.store)).sync() {
        Ok(r) => r,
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
