//! On Android: the app's start, the shell's hooks (the running timer notification's buttons, Need a hand?'s I'm
//! coming, background sync, listening again after a restart) and the phone's side of the logic's `Phone` and the
//! screens' [`crate::AppPhone`], all through Plenty Core's shell.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use littlejoey_logic::keep::Kept;
use littlejoey_logic::phone::{jobs, Notice, Phone};
use littlejoey_logic::{act, sync, w};
use plenty_shell::phone::Phone as ShellPhone;
use plenty_sync::calendar_bridge::Zone as _;
use plenty_sync::{AppInfo, Client, SystemClock};

use crate::JoeyWindow;

/// Plenty Connect's client, made once.
static CLIENT: OnceLock<Option<Arc<Client>>> = OnceLock::new();
/// The live channel's thread is running.
static LISTENING: AtomicBool = AtomicBool::new(false);
/// Asks the live channel's thread to stop.
static STOP: AtomicBool = AtomicBool::new(false);
/// One change at a time from the hooks (the notification's buttons, background sync).
static HOOKS: Mutex<()> = Mutex::new(());

/// The client: its details in a store in the app's own folder (`connect`), signing with a Keystore key.
fn client(p: &ShellPhone) -> Option<Arc<Client>> {
    CLIENT
        .get_or_init(|| {
            let files = p.files()?;
            let store = Arc::new(plenty_store::Store::open(&files.join("connect")).ok()?);
            let key = plenty_shell::android::KeystoreKey::for_phone(
                p,
                &plenty_shell::key_alias(littlejoey_logic::APP),
            )
            .ok()?;
            let info = AppInfo {
                app: littlejoey_logic::APP.into(),
                version: littlejoey_logic::VERSION.into(),
                group: plenty_shell::phone::group(p),
                install: plenty_shell::phone::install(p),
            };
            Some(Arc::new(Client::new(
                info,
                Arc::new(plenty_sync::http::UreqHttp::new()),
                Arc::new(key),
                store,
                Arc::new(SystemClock),
            )))
        })
        .clone()
}

/// Little Joey's channels (handover §10), made once each start.
fn channels(p: &ShellPhone) {
    use plenty_shell::notify::{make_channel, Channel, Importance};
    for (id, name, loud) in littlejoey_logic::notes::CHANNELS {
        let importance = if *loud {
            Importance::High
        } else if *id == "timers" {
            Importance::Low
        } else {
            Importance::Default
        };
        let quiet = *id == "timers";
        let _ = make_channel(
            p,
            &Channel {
                sound: !quiet,
                vibrate: !quiet,
                ..Channel::new(id, &w(name), importance)
            },
        );
    }
}

/// The shell's phone, as the logic and the screens ask of it.
struct Android<'a>(&'a ShellPhone);

fn random() -> u64 {
    use std::io::Read;
    let mut b = [0u8; 8];
    let ok = std::fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut b))
        .is_ok();
    if ok {
        u64::from_le_bytes(b)
    } else {
        crate::now_ms() as u64
    }
}

impl Phone for Android<'_> {
    fn now(&self) -> i64 {
        crate::now_ms()
    }
    fn zone(&self) -> String {
        plenty_shell::zone::PhoneZone::new(self.0).id()
    }
    fn seed(&self) -> u64 {
        random()
    }
    fn data_dir(&self) -> Option<PathBuf> {
        self.0.files().map(|f| f.join("rust"))
    }
    fn show(&self, n: &Notice) {
        let note = plenty_shell::notify::Notice {
            id: n.id,
            channel: n.channel.clone(),
            title: n.title.clone(),
            text: n.text.clone(),
            actions: n.actions.clone(),
            ongoing: n.ongoing,
            clock: n.counts_from.map(|at| (at, false)),
            open: n.open.clone(),
            silent: n.silent,
            ..plenty_shell::notify::Notice::default()
        };
        let _ = plenty_shell::notify::show_notice(self.0, &note);
    }
    fn hide(&self, id: i32) {
        let _ = plenty_shell::notify::cancel(self.0, id);
    }
    fn run_job(&self, job: &str, network: bool) {
        // a sync 5 seconds after a change (handover §9.5), so a run of taps goes in one
        let _ = plenty_shell::background::schedule(
            self.0,
            job,
            plenty_shell::background::When::Once(5),
            network,
        );
    }
    fn every(&self, job: &str, minutes: i64) {
        let name = format!("{job}_every");
        if minutes > 0 {
            let _ = plenty_shell::background::schedule(
                self.0,
                &name,
                plenty_shell::background::When::Every(minutes.max(15)),
                true,
            );
        } else {
            let _ = plenty_shell::background::cancel(self.0, &name);
        }
    }
    fn log(&self, line: &str) {
        self.0.log(line);
    }
}

impl crate::AppPhone for Android<'_> {
    fn open_link(&self, url: &str) {
        let _ = plenty_shell::files::open_link(self.0, url);
    }
    fn open_system(&self, page: &str) {
        let _ = plenty_shell::files::open_system(self.0, page);
    }
    fn secure_screen(&self, on: bool) {
        let _ = plenty_shell::files::secure_screen(self.0, on);
    }
    fn ask(&self, permission: &str) {
        if permission == "notifications" && !plenty_shell::notify::allowed(self.0) {
            let _ =
                plenty_shell::permission::ask(self.0, &[plenty_shell::permission::NOTIFICATIONS]);
        }
    }
    fn country(&self) -> String {
        plenty_shell::phone::country(self.0).unwrap_or_else(|| "AU".into())
    }
    fn client(&self) -> Option<Arc<Client>> {
        client(self.0)
    }
    fn device_name(&self) -> String {
        plenty_shell::phone::device_name(self.0)
    }
    fn listen(&self, on: bool) {
        if on {
            let words = plenty_shell::listen::Listening {
                channel: "listening".into(),
                channel_name: w("lj_ch_listening"),
                title: w("lj_listening"),
                text: String::new(),
                open: "family".into(),
            };
            let _ = plenty_shell::listen::start(self.0, &words);
            start_listening(self.0);
        } else {
            let _ = plenty_shell::listen::stop(self.0);
            STOP.store(true, Ordering::Relaxed);
        }
    }
}

fn kept(p: &ShellPhone) -> Option<Kept> {
    Kept::open(&p.files()?.join("rust")).ok()
}

fn who(k: &mut Kept, p: &ShellPhone) -> littlejoey::act::Who {
    let c = client(p);
    let joined = c
        .as_ref()
        .filter(|c| c.is_joined())
        .and_then(|c| Some((c.person_id()?, c.person_name().unwrap_or_default())));
    let device = c.and_then(|c| c.device_id()).unwrap_or_default();
    act::who(k, &Android(p), joined, &device)
}

fn prefix(p: &ShellPhone) -> String {
    client(p).and_then(|c| c.prefix()).unwrap_or_default()
}

/// The live channel, on its own thread while the app is open or listening is on: a change pulls at once, a call for
/// help shows straight away. An older server (no `live`) ends it; syncing every 15 minutes carries on.
fn start_listening(p: &ShellPhone) {
    let Some(c) = client(p).filter(|c| c.is_joined()) else {
        return;
    };
    if LISTENING.swap(true, Ordering::SeqCst) {
        return;
    }
    STOP.store(false, Ordering::Relaxed);
    let Ok(phone) = p.without_screen() else {
        LISTENING.store(false, Ordering::SeqCst);
        return;
    };
    std::thread::spawn(move || {
        let me = c.person_id().unwrap_or_default();
        let _ = plenty_sync::live::listen(&c, &[littlejoey::COLLECTION], 0, &STOP, |heard| {
            let Ok(_one) = HOOKS.lock() else { return };
            if let Some(mut k) = kept(&phone) {
                let android = Android(&phone);
                let _ = sync::round(&c, &mut k, &android);
                if !heard.nudges.is_empty() || !heard.changed.is_empty() {
                    sync::show_calls(&k, &android, &me);
                }
            }
        });
        LISTENING.store(false, Ordering::SeqCst);
    });
}

/// Background jobs: a sync (then the calls for help), and listening again after a restart.
fn background_hook(job: &str, p: &ShellPhone) -> bool {
    if job == plenty_shell::listen::JOB {
        start_listening(p);
        return true;
    }
    if job.starts_with(jobs::SYNC) {
        let Ok(_one) = HOOKS.lock() else { return false };
        let Some(c) = client(p).filter(|c| c.is_joined()) else {
            return true;
        };
        if let Some(mut k) = kept(p) {
            let android = Android(p);
            let _ = sync::round(&c, &mut k, &android);
            sync::show_calls(&k, &android, &c.person_id().unwrap_or_default());
        }
    }
    true
}

/// The running timer notification's buttons, and I'm coming, without opening the app.
fn notification_hook(action: &str, _note: i32, p: &ShellPhone) {
    let Ok(_one) = HOOKS.lock() else { return };
    let Some(mut k) = kept(p) else { return };
    let android = Android(p);
    if let Some(id) = action.strip_prefix("coming:") {
        let (me, name) = client(p)
            .and_then(|c| Some((c.person_id()?, c.person_name().unwrap_or_default())))
            .unwrap_or_default();
        sync::coming(&mut k, &android, id, &me, &name);
        return;
    }
    let who = who(&mut k, p);
    act::button(&mut k, &android, &prefix(p), action, &who);
}

fn door_hook(_p: &ShellPhone) -> Option<Box<dyn plenty_sync::family::Door + '_>> {
    None
}

// The name android-activity's NativeActivity looks for (reviewed: it only starts the app).
#[allow(unsafe_code)]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    let app2 = app.clone();
    if slint::android::init(app).is_err() {
        return;
    }
    let Ok(phone) = ShellPhone::kept(&app2) else {
        return;
    };
    channels(phone);
    if let Ok(win) = JoeyWindow::new() {
        crate::run(&win, Rc::new(Android(phone)));
        start_listening(phone);
        let _ = slint::ComponentHandle::run(&win);
    }
}

plenty_shell::app_hooks! {
    background: background_hook,
    door: door_hook,
    notification: notification_hook,
}
