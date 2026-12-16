//! What Little Joey keeps on the phone: its records in Plenty Core's store (one collection, `littlejoey`), the
//! settings file (`littlejoey-settings.json`, Little Joey's keys) and the app's own state (`littlejoey-app.json`:
//! first open done, the child on Today, this phone's own person id when it isn't joined). Every read is fresh from the
//! store, so a sync or another thread's change is always seen.

use std::path::{Path, PathBuf};

use littlejoey::model::{Child, Entry, Record, Timer};
use littlejoey::settings::Settings;
use littlejoey::COLLECTION;
use plenty_store::Store;
use serde_json::{json, Value};

/// The app's own state, beside the store.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct State {
    /// First open is done.
    pub welcomed: bool,
    /// The child shown on Today (an id), or "both" for twins.
    pub child: String,
    /// This phone's own id for "who logged it" while it isn't joined.
    pub me: String,
    /// The name people gave themselves on this phone (used while not joined).
    pub my_name: String,
    /// A count for new ids.
    pub n: u64,
    /// Notifications shown for running timers (their numbers), so stopped ones can go.
    pub shown: Vec<i32>,
    /// The person's shared Plenty Core settings (look, accessibility, region), as Plenty Core keeps them.
    pub shared: serde_json::Map<String, Value>,
    /// The backup folder the person picked (Android's address for it), or "" for the app's own folder.
    pub backup_tree: String,
    /// The person Plenty Connect knows on this phone, once joined ("" before).
    pub person: String,
}

impl State {
    fn read(v: &Value) -> State {
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        State {
            welcomed: v.get("welcomed").and_then(Value::as_bool).unwrap_or(false),
            child: s("child"),
            me: s("me"),
            my_name: s("myName"),
            n: v.get("n").and_then(Value::as_u64).unwrap_or(0),
            shown: v
                .get("shown")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_i64)
                        .map(|i| i as i32)
                        .collect()
                })
                .unwrap_or_default(),
            shared: v
                .get("shared")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default(),
            backup_tree: s("backupTree"),
            person: s("person"),
        }
    }

    fn to_value(&self) -> Value {
        json!({
            "welcomed": self.welcomed,
            "child": self.child,
            "me": self.me,
            "myName": self.my_name,
            "n": self.n,
            "shown": self.shown,
            "shared": self.shared,
            "backupTree": self.backup_tree,
            "person": self.person,
        })
    }
}

/// Plenty Connect's own small file (`littlejoey-sync.json`): when the last sync worked, the last problem in plain
/// words, and how often to sync. Only the sync job and the Plenty Connect page write it, so it never undoes the rest
/// of what's kept (the job keeps its own copy of it).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SyncInfo {
    /// When the last sync worked (ms since 1970), 0 for never.
    pub last: i64,
    /// What went wrong the last time, or "".
    pub problem: String,
    /// Minutes between syncs (0: the usual 15).
    pub minutes: i64,
}

impl SyncInfo {
    /// Reads the file in `dir` (nothing yet: all empty).
    pub fn read(dir: &Path) -> SyncInfo {
        let v: Value = std::fs::read_to_string(dir.join("littlejoey-sync.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or(Value::Null);
        SyncInfo {
            last: v.get("last").and_then(Value::as_i64).unwrap_or(0),
            problem: v
                .get("problem")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            minutes: v.get("minutes").and_then(Value::as_i64).unwrap_or(0),
        }
    }

    /// Changes the file in `dir`: reads it fresh, lets `f` change it, writes it.
    pub fn change(dir: &Path, f: impl FnOnce(&mut SyncInfo)) {
        let mut i = SyncInfo::read(dir);
        f(&mut i);
        let v = json!({"last": i.last, "problem": i.problem, "minutes": i.minutes});
        let _ = std::fs::write(dir.join("littlejoey-sync.json"), v.to_string());
    }
}

/// Everything kept, open.
pub struct Kept {
    /// The store.
    pub store: Store,
    /// Little Joey's settings.
    pub settings: Settings,
    /// The app's own state.
    pub state: State,
    dir: PathBuf,
}

/// Why something couldn't be kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem(pub String);

impl Kept {
    /// The folder everything is kept in.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Opens (or makes) what's kept in `dir`.
    pub fn open(dir: &Path) -> Result<Kept, Problem> {
        std::fs::create_dir_all(dir).map_err(|e| Problem(e.to_string()))?;
        let store = Store::open(&dir.join("store")).map_err(|e| Problem(e.to_string()))?;
        let settings = std::fs::read_to_string(dir.join("littlejoey-settings.json"))
            .map(|t| Settings::read(&t))
            .unwrap_or_default();
        let state = std::fs::read_to_string(dir.join("littlejoey-app.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .map(|v| State::read(&v))
            .unwrap_or_default();
        Ok(Kept {
            store,
            settings,
            state,
            dir: dir.to_path_buf(),
        })
    }

    /// Writes the settings file and the state (written whole, through a temporary file).
    pub fn save(&self) -> Result<(), Problem> {
        write_whole(
            &self.dir.join("littlejoey-settings.json"),
            &self.settings.to_json(),
        )?;
        write_whole(
            &self.dir.join("littlejoey-app.json"),
            &self.state.to_value().to_string(),
        )
    }

    /// Every record in the collection, read (records that can't be read are left alone, never a crash).
    pub fn records(&self) -> Vec<Record> {
        self.store
            .list(COLLECTION)
            .unwrap_or_default()
            .into_iter()
            .filter(|s| !s.deleted)
            .filter_map(|s| {
                let mut r = Record::from_value(s.data).ok()?;
                set_id(&mut r, &s.id);
                Some(r)
            })
            .collect()
    }

    /// The children, in their order.
    pub fn children(&self) -> Vec<Child> {
        let mut v: Vec<Child> = self
            .records()
            .into_iter()
            .filter_map(|r| match r {
                Record::Child(c) => Some(c),
                _ => None,
            })
            .collect();
        v.sort_by(|a, b| a.order.cmp(&b.order).then(a.name.cmp(&b.name)));
        v
    }

    /// Every entry.
    pub fn entries(&self) -> Vec<Entry> {
        self.records()
            .into_iter()
            .filter_map(|r| match r {
                Record::Entry(e) => Some(e),
                _ => None,
            })
            .collect()
    }

    /// Every running timer.
    pub fn timers(&self) -> Vec<Timer> {
        self.records()
            .into_iter()
            .filter_map(|r| match r {
                Record::Timer(t) => Some(t),
                _ => None,
            })
            .collect()
    }

    /// One record.
    pub fn record(&self, id: &str) -> Option<Record> {
        let s = self
            .store
            .get(COLLECTION, id)
            .ok()
            .flatten()
            .filter(|s| !s.deleted)?;
        let mut r = Record::from_value(s.data).ok()?;
        set_id(&mut r, id);
        Some(r)
    }

    /// Keeps a record under `id` (it's marked to be sent).
    pub fn put(&self, id: &str, r: &Record, now: i64) -> Result<(), Problem> {
        self.store
            .put(COLLECTION, id, r.to_value(), now)
            .map_err(|e| Problem(e.to_string()))
    }

    /// The person on this phone: Plenty Connect's id once joined, else this phone's own.
    pub fn me(&self) -> String {
        if self.state.person.is_empty() {
            self.state.me.clone()
        } else {
            self.state.person.clone()
        }
    }

    /// The child shown on Today: the chosen one, else the first.
    pub fn current_child(&self) -> Option<Child> {
        let all = self.children();
        all.iter()
            .find(|c| c.id == self.state.child)
            .cloned()
            .or_else(|| all.into_iter().next())
    }

    /// What's in the bin from Little Joey (entries and children; finished timers never show).
    pub fn bin(&self) -> Vec<(String, Record, i64)> {
        self.store
            .bin(COLLECTION)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|s| {
                let mut r = Record::from_value(s.data).ok()?;
                set_id(&mut r, &s.id);
                matches!(r, Record::Entry(_) | Record::Child(_)).then_some((
                    s.id,
                    r,
                    s.deleted_at.unwrap_or(0),
                ))
            })
            .collect()
    }
}

fn set_id(r: &mut Record, id: &str) {
    match r {
        Record::Child(c) => c.id = id.to_string(),
        Record::Entry(e) => e.id = id.to_string(),
        Record::Timer(t) => t.id = id.to_string(),
        Record::Stash(s) => s.id = id.to_string(),
        Record::NightPlan(n) => n.id = id.to_string(),
        Record::Nudge(n) => n.id = id.to_string(),
        Record::Pin(p) => p.id = id.to_string(),
        Record::Other(..) => {}
    }
}

fn write_whole(path: &Path, text: &str) -> Result<(), Problem> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, text).map_err(|e| Problem(e.to_string()))?;
    std::fs::rename(&tmp, path).map_err(|e| Problem(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use littlejoey::model::EntryType;

    #[test]
    fn records_round_trip_through_the_store() {
        let dir = tempfile::tempdir().unwrap();
        let k = Kept::open(dir.path()).unwrap();
        let c = Child {
            name: "Bub".into(),
            ..Child::default()
        };
        k.put("c1", &Record::Child(c), 1).unwrap();
        let e = Entry::new("c1", EntryType::Nappy, 5, "p1");
        k.put("e1", &Record::Entry(e), 1).unwrap();
        k.put(
            "x",
            &Record::Other("stock".into(), json!({"what": "nappies"})),
            1,
        )
        .unwrap();
        assert_eq!(k.children().len(), 1);
        assert_eq!(k.children()[0].id, "c1");
        assert_eq!(k.entries()[0].id, "e1");
        assert_eq!(k.records().len(), 3);
        assert_eq!(k.current_child().unwrap().name, "Bub");
        let mut k2 = k;
        k2.state.welcomed = true;
        k2.settings.put("night.mode", json!("always"));
        k2.save().unwrap();
        drop(k2);
        let back = Kept::open(dir.path()).unwrap();
        assert!(back.state.welcomed);
        assert_eq!(back.settings.text("night.mode"), "always");
    }
}
