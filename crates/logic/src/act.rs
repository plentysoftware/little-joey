//! The changes people make (design handover §5 and §8): children from first open and Bub's here!, timers started,
//! paused, switched and finished (from the app or the notification), one-tap logs with Undo, deleting to the bin and
//! bringing back. After each change the timers' notifications are drawn again and a sync is asked for soon.

use littlejoey::act::{finished, new_id, Who};
use littlejoey::model::{Child, Entry, Fed, Record, Side, Status, Timer, TimerType};

use littlejoey::timer::{start, Action};

use crate::keep::{Kept, Problem};
use crate::phone::{jobs, Phone};

/// A new id for a record made on this phone.
pub fn next_id(k: &mut Kept, phone: &dyn Phone, prefix: &str) -> String {
    k.state.n += 1;
    let id = new_id(prefix, phone.seed() ^ phone.now() as u64, k.state.n);
    let _ = k.save();
    id
}

/// Who is logging on this phone: the person Plenty Connect knows (`joined`), else this phone's own id.
pub fn who(k: &mut Kept, phone: &dyn Phone, joined: Option<(String, String)>, device: &str) -> Who {
    if let Some((id, name)) = joined {
        if k.state.person != id {
            k.state.person = id.clone();
            let _ = k.save();
        }
        return Who {
            id,
            name,
            device: device.to_string(),
        };
    }
    if k.state.me.is_empty() {
        k.state.me = new_id("me_", phone.seed(), 0);
        let _ = k.save();
    }
    Who {
        id: k.state.me.clone(),
        name: k.state.my_name.clone(),
        device: device.to_string(),
    }
}

fn changed(k: &mut Kept, phone: &dyn Phone) {
    crate::notes::refresh(k, phone);
    phone.run_job(jobs::SYNC, true);
    phone.widgets_changed();
}

/// A child from Step 1 (or Add a child): born or on the way.
#[allow(clippy::too_many_arguments)]
pub fn add_child(
    k: &mut Kept,
    phone: &dyn Phone,
    prefix: &str,
    name: &str,
    on_the_way: bool,
    born: Option<i64>,
    due: Option<String>,
    fed: Fed,
) -> Result<String, Problem> {
    let name = name.trim();
    let order = k.children().len() as i32;
    let c = Child {
        name: if name.is_empty() {
            crate::w("lj_default_name")
        } else {
            name.chars().take(60).collect()
        },
        status: if on_the_way {
            Status::OnTheWay
        } else {
            Status::Born
        },
        born: if on_the_way { None } else { born },
        due: if on_the_way { due } else { None },
        fed,
        order,
        ..Child::default()
    };
    let id = next_id(k, phone, prefix);
    k.put(&id, &Record::Child(c), phone.now())?;
    if k.state.child.is_empty() {
        k.state.child = id.clone();
        let _ = k.save();
    }
    changed(k, phone);
    Ok(id)
}

/// Bub's here!: the child is born now (or at `born`), with what's known.
pub fn bub_here(
    k: &mut Kept,
    phone: &dyn Phone,
    child: &str,
    name: &str,
    born: i64,
) -> Result<(), Problem> {
    let Some(Record::Child(mut c)) = k.record(child) else {
        return Err(Problem("no child".into()));
    };
    c.status = Status::Born;
    c.born = Some(born);
    if !name.trim().is_empty() {
        c.name = name.trim().chars().take(60).collect();
    }
    k.put(child, &Record::Child(c), phone.now())?;
    changed(k, phone);
    Ok(())
}

/// Starts a timer for `child` (a feed on `side`; the next side if none). A timer of the same kind already running for
/// the child is given back instead of a second.
pub fn start_timer(
    k: &mut Kept,
    phone: &dyn Phone,
    prefix: &str,
    child: &str,
    kind: TimerType,
    side: Option<Side>,
    who: &Who,
) -> Result<String, Problem> {
    if let Some(t) = k
        .timers()
        .into_iter()
        .find(|t| t.child_id == child && t.kind == kind)
    {
        return Ok(t.id);
    }
    let side = side.or_else(|| {
        (kind == TimerType::Breast).then(|| littlejoey::day::next_side(&k.entries(), child))
    });
    let t = start(
        child,
        kind,
        side,
        phone.now(),
        &who.id,
        &who.name,
        &who.device,
    );
    let id = next_id(k, phone, prefix);
    k.put(&id, &Record::Timer(t), phone.now())?;
    changed(k, phone);
    Ok(id)
}

fn timer(k: &Kept, id: &str) -> Option<Timer> {
    match k.record(id) {
        Some(Record::Timer(t)) => Some(t),
        _ => None,
    }
}

/// Pause, carry on or switch a running timer. False when it isn't running (stopped on another phone).
pub fn timer_action(
    k: &mut Kept,
    phone: &dyn Phone,
    id: &str,
    action: Action,
    device: &str,
) -> bool {
    let Some(mut t) = timer(k, id) else {
        return false;
    };
    if !t.apply(action, phone.now(), device) {
        return false;
    }
    let ok = k.put(id, &Record::Timer(t), phone.now()).is_ok();
    changed(k, phone);
    ok
}

/// Done (or Woke): the timer becomes an entry; gives the entry's id.
pub fn timer_done(
    k: &mut Kept,
    phone: &dyn Phone,
    prefix: &str,
    id: &str,
    who: &Who,
) -> Option<String> {
    let t = timer(k, id)?;
    let mut e = finished(t.finish(phone.now()), who);
    if e.kind == littlejoey::model::EntryType::Sleep {
        let tz = crate::phone::tz(phone);
        let from = k.settings.night().from;
        e.sleep_kind = Some(littlejoey::day::sleep_kind(e.start, &tz, from, 5 * 60).to_string());
    }
    let eid = next_id(k, phone, prefix);
    k.put(&eid, &Record::Entry(e), phone.now()).ok()?;
    let _ = k.store.delete(littlejoey::COLLECTION, id, phone.now());
    changed(k, phone);
    Some(eid)
}

/// The notification's buttons (`pause:<id>`, `resume:<id>`, `switch:<id>`, `done:<id>`), without opening the app.
pub fn button(k: &mut Kept, phone: &dyn Phone, prefix: &str, action: &str, who: &Who) -> bool {
    let Some((a, id)) = littlejoey::view::read_button(action) else {
        return false;
    };
    match a {
        "pause" => timer_action(k, phone, id, Action::Pause, &who.device),
        "resume" => timer_action(k, phone, id, Action::Resume, &who.device),
        "switch" => timer_action(k, phone, id, Action::Switch, &who.device),
        _ => timer_done(k, phone, prefix, id, who).is_some(),
    }
}

/// Keeps a new entry (a nappy from the panel, a bottle): its id, for Undo.
pub fn log(k: &mut Kept, phone: &dyn Phone, prefix: &str, e: Entry) -> Result<String, Problem> {
    let id = next_id(k, phone, prefix);
    k.put(&id, &Record::Entry(e), phone.now())?;
    changed(k, phone);
    Ok(id)
}

/// Undo a save straight after it (or Use Sarah's): a record never sent goes without a trace; one already sent goes
/// to the bin, so other phones hear it's gone.
pub fn undo(k: &mut Kept, phone: &dyn Phone, id: &str) {
    let sent = k
        .store
        .get(littlejoey::COLLECTION, id)
        .ok()
        .flatten()
        .is_some_and(|s| s.rev > 0);
    if sent {
        let _ = k.store.delete(littlejoey::COLLECTION, id, phone.now());
    } else {
        let _ = k.store.forget(littlejoey::COLLECTION, id);
    }
    changed(k, phone);
}

/// Delete: to the bin, with Undo (family answer 36).
pub fn delete(k: &mut Kept, phone: &dyn Phone, id: &str) {
    let _ = k.store.delete(littlejoey::COLLECTION, id, phone.now());
    changed(k, phone);
}

/// Bring it back from the bin.
pub fn put_back(k: &mut Kept, phone: &dyn Phone, id: &str) {
    let _ = k.store.put_back(littlejoey::COLLECTION, id);
    changed(k, phone);
}

/// Ends first open.
pub fn welcomed(k: &mut Kept) {
    k.state.welcomed = true;
    let _ = k.save();
}

/// Who looks after any of this person's children, at can edit: the share for records that aren't under one child
/// (the stash, stock, night shifts, Need a hand?), handover §9.4.
pub fn family_share(k: &Kept) -> String {
    let mut people: Vec<String> = Vec::new();
    for s in k.store.list(littlejoey::COLLECTION).unwrap_or_default() {
        if s.data.get("kind").and_then(serde_json::Value::as_str) != Some("child") || s.deleted {
            continue;
        }
        let share = plenty_model::share::Share::parse(Some(&s.share));
        for (p, _) in share.people {
            if !people.contains(&p) {
                people.push(p);
            }
        }
    }
    if people.is_empty() {
        "private".into()
    } else {
        format!(
            "people:{}",
            people
                .iter()
                .map(|p| format!("{p}=edit"))
                .collect::<Vec<_>>()
                .join(",")
        )
    }
}

/// Saves a short form (`littlejoey::forms`): its records kept, records without a child shared with the family.
/// Gives the first new record's id (for Undo), or the problem in plain words.
#[allow(clippy::too_many_arguments)]
pub fn save_form(
    k: &mut Kept,
    phone: &dyn Phone,
    prefix: &str,
    form: &str,
    answers: &std::collections::HashMap<String, String>,
    child: &Child,
    who: &Who,
) -> Result<Option<String>, String> {
    let tz = crate::phone::tz(phone);
    let rules = k.settings.use_by();
    let saved = littlejoey::forms::save(form, answers, child, who, phone.now(), &tz, &rules)?;
    let mut first = None;
    let family = family_share(k);
    for (id, r) in saved.records {
        let new = id.is_none();
        let id = id.unwrap_or_else(|| next_id(k, phone, prefix));
        let under_child = r.child_id().is_some() || matches!(r, Record::Child(_));
        k.put(&id, &r, phone.now()).map_err(|e| e.0)?;
        if new && !under_child {
            let _ = k.store.set_share(littlejoey::COLLECTION, &id, &family);
        }
        if new && first.is_none() {
            first = Some(id);
        }
    }
    changed(k, phone);
    Ok(first)
}

/// Who looks after a child (the share sheet, with log only).
pub fn set_child_share(k: &mut Kept, phone: &dyn Phone, child: &str, share: &str) {
    let _ = k.store.set_share(littlejoey::COLLECTION, child, share);
    changed(k, phone);
}

/// A child's owner and share, for each child: (id, owner, share).
pub fn shares(k: &Kept, me: &str) -> Vec<(String, String, String)> {
    k.store
        .list(littlejoey::COLLECTION)
        .unwrap_or_default()
        .into_iter()
        .filter(|s| {
            !s.deleted && s.data.get("kind").and_then(serde_json::Value::as_str) == Some("child")
        })
        .map(|s| {
            (
                s.id,
                if s.owner.is_empty() {
                    me.to_string()
                } else {
                    s.owner
                },
                s.share,
            )
        })
        .collect()
}

/// Use or thaw a bag from the stash.
pub fn stash_bag(k: &mut Kept, phone: &dyn Phone, id: &str, thaw: bool) {
    if let Some(Record::Stash(mut b)) = k.record(id) {
        if thaw {
            littlejoey::stash::thaw(&mut b, phone.now(), &k.settings.use_by());
        } else {
            b.used_at = Some(phone.now());
        }
        let _ = k.put(id, &Record::Stash(b), phone.now());
        changed(k, phone);
    }
}

/// Swap tonight on the night shifts.
pub fn swap_tonight(k: &mut Kept, phone: &dyn Phone) {
    let day = littlejoey::time::date_of(
        phone.now() - 12 * littlejoey::HOUR,
        &crate::phone::tz(phone),
    )
    .to_string();
    if let Some(Record::NightPlan(mut p)) = k.record("nightplan") {
        p.swap = if p.swap.as_deref() == Some(day.as_str()) {
            None
        } else {
            Some(day)
        };
        let _ = k.put("nightplan", &Record::NightPlan(p), phone.now());
        changed(k, phone);
    }
}

/// Ticks (or unticks) a bedtime checklist item; `None` starts the checklist again.
pub fn bedtime(k: &mut Kept, phone: &dyn Phone, item: Option<usize>) {
    let children = k.children();
    let entries = k.entries();
    let records = k.records();
    let settings = littlejoey::settings::Settings::default();
    let zone = crate::phone::tz(phone);
    let book = littlejoey::pages::Book {
        children: &children,
        entries: &entries,
        records: &records,
        settings: &settings,
        shares: &[],
        people: &[],
        me: "",
        now: phone.now(),
        tz: &zone,
    };
    let mut items = littlejoey::pages::bedtime(&book);
    match item {
        Some(i) => {
            if let Some(x) = items.get_mut(i) {
                x.1 = !x.1;
            }
        }
        None => items.iter_mut().for_each(|x| x.1 = false),
    }
    let v = serde_json::json!({
        "name": "bedtime",
        "items": items.iter().map(|(t, d)| serde_json::json!({"text": t, "done": d})).collect::<Vec<_>>(),
    });
    let _ = k.put(
        "checklist-bedtime",
        &Record::Other("checklist".into(), v),
        phone.now(),
    );
    let family = family_share(k);
    let _ = k
        .store
        .set_share(littlejoey::COLLECTION, "checklist-bedtime", &family);
    changed(k, phone);
}

/// What a sticker (or a tile, a shortcut) did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sticker {
    /// An entry was logged: its id and the words to say.
    Logged(String, String),
    /// A timer started (its id).
    Started(String),
    /// A timer ended into an entry (its id).
    Ended(String),
    /// The app should open this (the feed panel, sleep's tile, the family page…).
    Open(String),
    /// Nothing (no child yet, or not a sticker this app knows).
    Nothing,
}

/// A sticker's `<what>` (`log/nappy-wet`), a tile's or a shortcut's place: logs it at once, starts or ends its timer,
/// or says what to open. The app's `more::opened` hands every opening here.
pub fn sticker(k: &mut Kept, phone: &dyn Phone, prefix: &str, place: &str, who: &Who) -> Sticker {
    use littlejoey::model::TimerType;
    let Some(child) = k.current_child() else {
        return Sticker::Nothing;
    };
    let toggle = |k: &mut Kept, kind: TimerType| match k
        .timers()
        .into_iter()
        .find(|t| t.child_id == child.id && t.kind == kind)
    {
        Some(t) => timer_done(k, phone, prefix, &t.id, who)
            .map(Sticker::Ended)
            .unwrap_or(Sticker::Nothing),
        None => start_timer(k, phone, prefix, &child.id, kind, None, who)
            .map(Sticker::Started)
            .unwrap_or(Sticker::Nothing),
    };
    match place {
        "log/nappy-wet" | "log/nappy-dirty" | "tile:nappy" | "nappy" => {
            let which = if place == "log/nappy-dirty" {
                "dirty"
            } else {
                "wet"
            };
            let Some(e) = littlejoey::act::nappy(&child.id, which, phone.now(), who) else {
                return Sticker::Nothing;
            };
            let what = crate::w(if which == "dirty" {
                "lj_dirty"
            } else {
                "lj_wet"
            });
            log(k, phone, prefix, e)
                .map(|id| Sticker::Logged(id, crate::fill("lj_nappy_saved", &[&what])))
                .unwrap_or(Sticker::Nothing)
        }
        "log/bottle" => {
            let d = k.settings.get("bottle.default");
            let ml = d
                .get("ml")
                .and_then(serde_json::Value::as_i64)
                .unwrap_or(120);
            let milk = d
                .get("milk")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("formula")
                .to_string();
            let Some(e) = littlejoey::act::bottle(&child.id, ml, &milk, phone.now(), who) else {
                return Sticker::Nothing;
            };
            log(k, phone, prefix, e)
                .map(|id| Sticker::Logged(id, crate::w("lj_saved_undo")))
                .unwrap_or(Sticker::Nothing)
        }
        "log/sleep" => toggle(k, TimerType::Sleep),
        "log/pump" => toggle(k, TimerType::Pump),
        "log/tummy" => toggle(k, TimerType::Tummy),
        "log/feed" => start_timer(k, phone, prefix, &child.id, TimerType::Breast, None, who)
            .map(Sticker::Started)
            .unwrap_or(Sticker::Nothing),
        "tile:feed" | "feed" => Sticker::Open("feed".into()),
        "tile:sleep" | "sleep" => Sticker::Open("sleep".into()),
        "tile:night" => Sticker::Open("night".into()),
        "family" => Sticker::Open("family".into()),
        _ => Sticker::Nothing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phone::Notice;
    use std::cell::RefCell;
    use std::path::PathBuf;

    struct Fake {
        now: std::cell::Cell<i64>,
        shown: RefCell<Vec<Notice>>,
        hidden: RefCell<Vec<i32>>,
    }

    impl Phone for Fake {
        fn now(&self) -> i64 {
            self.now.get()
        }
        fn zone(&self) -> String {
            "Australia/Sydney".into()
        }
        fn seed(&self) -> u64 {
            42
        }
        fn data_dir(&self) -> Option<PathBuf> {
            None
        }
        fn show(&self, n: &Notice) {
            self.shown.borrow_mut().push(n.clone());
        }
        fn hide(&self, id: i32) {
            self.hidden.borrow_mut().push(id);
        }
    }

    fn fake() -> Fake {
        Fake {
            now: std::cell::Cell::new(1_797_000_000_000),
            shown: RefCell::new(vec![]),
            hidden: RefCell::new(vec![]),
        }
    }

    #[test]
    fn a_feed_from_start_to_done_with_its_notification() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        let p = fake();
        let who = who(
            &mut k,
            &p,
            Some(("per_sarah001".into(), "Sarah".into())),
            "dev",
        );
        let child = add_child(&mut k, &p, "", "Bub", false, Some(0), None, Fed::Both).unwrap();
        let t = start_timer(&mut k, &p, "", &child, TimerType::Breast, None, &who).unwrap();
        assert_eq!(
            start_timer(&mut k, &p, "", &child, TimerType::Breast, None, &who).unwrap(),
            t,
            "one feed timer"
        );
        let n = p.shown.borrow().last().cloned().unwrap();
        assert_eq!(n.title, "Feeding · Left");
        assert!(n.ongoing && n.counts_from.is_some());
        p.now.set(p.now.get() + 10 * 60_000);
        assert!(button(&mut k, &p, "", &format!("switch:{t}"), &who));
        p.now.set(p.now.get() + 5 * 60_000);
        assert!(button(&mut k, &p, "", &format!("done:{t}"), &who));
        assert!(k.timers().is_empty());
        let es = k.entries();
        let e = &es[0];
        assert_eq!(e.side_totals(), (10 * 60_000, 5 * 60_000));
        assert_eq!(e.by_name, "Sarah");
        assert!(!p.hidden.borrow().is_empty(), "the notification went");
        // the bin doesn't list the finished timer
        assert!(k.bin().is_empty());
        assert!(
            !button(&mut k, &p, "", &format!("pause:{t}"), &who),
            "it's gone"
        );
    }

    #[test]
    fn undo_and_the_bin() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        let p = fake();
        let who = who(&mut k, &p, None, "dev");
        assert!(who.id.starts_with("me_"));
        let e = littlejoey::act::nappy("c1", "wet", p.now(), &who).unwrap();
        let id = log(&mut k, &p, "", e.clone()).unwrap();
        undo(&mut k, &p, &id);
        assert!(k.entries().is_empty());
        assert!(k.bin().is_empty(), "never sent: no trace");
        let id = log(&mut k, &p, "", e).unwrap();
        delete(&mut k, &p, &id);
        assert_eq!(k.bin().len(), 1);
        put_back(&mut k, &p, &id);
        assert_eq!(k.entries().len(), 1);
    }

    #[test]
    fn every_sticker_logs_or_toggles_once() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        let p = fake();
        let who = who(&mut k, &p, None, "dev");
        assert_eq!(
            sticker(&mut k, &p, "", "log/nappy-wet", &who),
            Sticker::Nothing,
            "no child yet"
        );
        add_child(&mut k, &p, "", "Bub", false, Some(0), None, Fed::Both).unwrap();
        assert!(
            matches!(sticker(&mut k, &p, "", "log/nappy-wet", &who), Sticker::Logged(_, ref w) if w == "Wet nappy saved")
        );
        assert!(
            matches!(sticker(&mut k, &p, "", "log/nappy-dirty", &who), Sticker::Logged(_, ref w) if w == "Dirty nappy saved")
        );
        assert!(matches!(
            sticker(&mut k, &p, "", "log/bottle", &who),
            Sticker::Logged(..)
        ));
        let es = k.entries();
        assert_eq!(es.len(), 3);
        assert!(es.iter().any(|e| e.ml == Some(120)), "the default bottle");
        for t in ["log/sleep", "log/pump", "log/tummy"] {
            assert!(
                matches!(sticker(&mut k, &p, "", t, &who), Sticker::Started(_)),
                "{t} starts"
            );
            p.now.set(p.now.get() + 60_000);
            assert!(
                matches!(sticker(&mut k, &p, "", t, &who), Sticker::Ended(_)),
                "{t} ends"
            );
        }
        assert!(matches!(
            sticker(&mut k, &p, "", "log/feed", &who),
            Sticker::Started(_)
        ));
        assert_eq!(k.timers().len(), 1);
        assert_eq!(
            sticker(&mut k, &p, "", "tile:feed", &who),
            Sticker::Open("feed".into())
        );
        assert_eq!(
            sticker(&mut k, &p, "", "log/unknown", &who),
            Sticker::Nothing
        );
    }

    #[test]
    fn feeding_both_twins_each_with_their_own_timer() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        let p = fake();
        let who = who(&mut k, &p, None, "dev");
        let a = add_child(&mut k, &p, "", "Bub", false, Some(0), None, Fed::Both).unwrap();
        let b = add_child(&mut k, &p, "", "Sam", false, Some(0), None, Fed::Both).unwrap();
        let ta = start_timer(&mut k, &p, "", &a, TimerType::Breast, None, &who).unwrap();
        let tb = start_timer(&mut k, &p, "", &b, TimerType::Breast, None, &who).unwrap();
        assert_ne!(ta, tb);
        assert_eq!(k.timers().len(), 2);
        assert_eq!(
            p.shown
                .borrow()
                .iter()
                .map(|n| n.id)
                .collect::<std::collections::HashSet<_>>()
                .len(),
            2,
            "a notification each"
        );
        p.now.set(p.now.get() + 10 * 60_000);
        assert!(button(&mut k, &p, "", &format!("done:{ta}"), &who));
        let left = k.timers();
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].child_id, b, "the other keeps running");
        let es = k.entries();
        assert_eq!(es.len(), 1);
        assert_eq!(es[0].child_id, a);
    }
}
