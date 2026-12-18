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
/// White noise: stop, and which sound is the current one.
static NOISE_STOP: AtomicBool = AtomicBool::new(false);
static NOISE_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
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

/// The widget's provider (a one-line stub of plenty-shell's `PlentyWidget`).
const WIDGET_CLASS: &str = "org.plentysoftware.littlejoey.TodayWidget";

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

impl crate::AppPhone for Android<'static> {
    fn join_link_opened(&self) -> Option<String> {
        plenty_shell::widget::opened_link(self.0, "plentyconnect")
    }
    fn join_host(&self) -> Option<Rc<dyn plenty_ui::join_start::Host>> {
        let p: &'static ShellPhone = self.0;
        let host = plenty_shell::join::ShellJoin::new(
            p,
            &w("app_name"),
            move || client(p).is_some_and(|c| c.is_joined() && !c.needs_rejoin()),
            move |link, _now| {
                let c = client(p).ok_or_else(|| w("plenty_connect_bad_link"))?;
                let name = plenty_shell::phone::device_name(p);
                c.join(&link, &name, None).map_err(|e| e.message)?;
                let _ = slint::invoke_from_event_loop(|| {
                    let Some(win) = crate::window() else { return };
                    crate::with_state(|st, phone| crate::joined_now(&win, st, phone));
                });
                Ok(())
            },
        )
        .with_syncs(vec![w("lj_syncs")]);
        Some(Rc::new(host))
    }
    fn about_phone(&self) -> (String, i32, String) {
        let sdk = plenty_shell::phone::sdk(self.0);
        (
            crate::android_version(sdk),
            sdk,
            plenty_shell::phone::device_name(self.0),
        )
    }
    fn clear_sent(&self) {
        plenty_shell::privacy_round::clear_sent();
    }
    fn privacy_apply(&self, shared: &plenty_ui::shared::Shared) -> Option<String> {
        privacy_on(self.0, shared)
    }
    fn privacy(&self, now: i64) -> plenty_ui::privacy::Privacy {
        let offset = jiff::Timestamp::from_millisecond(now)
            .map(|t| {
                i64::from(
                    t.to_zoned(littlejoey_logic::phone::tz(self))
                        .offset()
                        .seconds(),
                ) * 1000
            })
            .unwrap_or(0);
        plenty_shell::privacy_round::privacy(
            plenty_shell::privacy_round::online_pieces(true),
            plenty_shell::privacy_round::genuine(self.0),
            now,
            offset,
        )
    }
    fn lock_screen(&self, id: &str) {
        lock_words(id);
    }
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
    fn start_live(&self) {
        start_listening(self.0);
    }
    fn backup_to_folder(&self, k: &Kept, tree: &str) -> Result<(), String> {
        backup_to_tree(self.0, k, tree)
    }
    fn notifications_allowed(&self) -> bool {
        plenty_shell::notify::allowed(self.0)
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
    fn keep_on(&self, on: bool) {
        let _ = plenty_shell::screen::keep_on(self.0, on);
    }
    fn brightness(&self, level: Option<f32>) {
        let _ = plenty_shell::screen::brightness(self.0, level);
    }
    fn share_files(&self, files: &[(String, String, Vec<u8>)]) -> Result<(), String> {
        let mut paths = Vec::new();
        for (name, mime, bytes) in files {
            let path = plenty_shell::files::shared_file(self.0, name)
                .ok_or_else(|| w("plenty_move_failed"))?;
            std::fs::write(&path, bytes).map_err(|_| w("plenty_move_failed"))?;
            paths.push((path, mime.clone()));
        }
        plenty_shell::files::share_files(self.0, &paths, "Little Joey")
    }
    fn save_file(
        &self,
        name: &str,
        mime: &str,
        bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        let p: &'static ShellPhone = self.0;
        let _ =
            plenty_shell::files::pick(
                p,
                &plenty_shell::files::Pick::Create(mime.into(), name.into()),
                move |got| {
                    then(got.is_some_and(|address| {
                        plenty_shell::files::write(p, &address, &bytes).is_ok()
                    }))
                },
            );
    }
    fn pick_date(&self, at: (i32, u32, u32), then: crate::DateThen) {
        let _ = plenty_shell::pickers::date(self.0, at, then);
    }
    fn nearby(&self) -> Option<(String, String)> {
        let host = plenty_shell::net::local_address(self.0)?.to_string();
        Some((host, plenty_shell::phone::package(self.0)?))
    }
    fn pick_file(&self, mime: &str, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        let p: &'static ShellPhone = self.0;
        let _ = plenty_shell::files::pick(
            p,
            &plenty_shell::files::Pick::Open(mime.into()),
            move |got| {
                then(
                    got.and_then(|address| plenty_shell::files::read(p, &address).ok())
                        .filter(|b| b.len() < 64 * 1024 * 1024),
                );
            },
        );
    }
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(bool) + Send>) {
        let title = plenty_ui::words::word("plenty_core_lock_fingerprint").to_string();
        let cancel = plenty_ui::words::word("cancel").to_string();
        let _ = plenty_shell::biometric::ask(self.0, &title, &cancel, move |a| {
            then(matches!(a, plenty_shell::biometric::Answer::Yes))
        });
    }
    fn add_widget(&self) -> bool {
        plenty_shell::widget::can_pin(self.0)
            && plenty_shell::widget::request_pin(self.0, WIDGET_CLASS)
    }
    fn nfc_available(&self) -> bool {
        plenty_shell::nfc::available(self.0)
    }
    fn nfc_write(&self, link: &str) {
        let _ = plenty_shell::nfc::write(self.0, link);
    }
    fn nfc_result(&self) -> i32 {
        match plenty_shell::nfc::write_result(self.0) {
            plenty_shell::nfc::Written::Waiting => 0,
            plenty_shell::nfc::Written::Done => 1,
            plenty_shell::nfc::Written::Failed => 2,
        }
    }
    fn phone_dark(&self) -> bool {
        plenty_shell::screen::phone_dark(self.0)
    }
    fn dark_since(&self) -> Option<i64> {
        plenty_shell::screen::dark_since(self.0)
    }
    fn opened_at(&self) -> Option<String> {
        static FIRST: AtomicBool = AtomicBool::new(true);
        if !FIRST.swap(false, Ordering::SeqCst) && !plenty_shell::widget::took_new_intent(self.0) {
            return None;
        }
        plenty_shell::nfc::opened_with(self.0, littlejoey::APP_KEY)
            .or_else(|| plenty_shell::widget::opened_at(self.0, &[]))
    }
    fn set_shortcuts(&self) {
        let list = [
            ("feed", w("lj_shortcut_feed"), "plenty_notification", "feed"),
            (
                "nappy",
                w("lj_shortcut_nappy"),
                "plenty_notification",
                "nappy",
            ),
            (
                "sleep",
                w("lj_shortcut_sleep"),
                "plenty_notification",
                "sleep",
            ),
        ];
        let refs: Vec<(&str, &str, &str, &str)> = list
            .iter()
            .map(|(a, b, c, d)| (*a, b.as_str(), *c, *d))
            .collect();
        let _ = plenty_shell::widget::set_shortcuts(self.0, &refs);
    }
    fn play_noise(&self, kind: Option<&str>) {
        NOISE_STOP.store(true, Ordering::SeqCst);
        let Some(kind) = kind.and_then(littlejoey::noise::Kind::from_key) else {
            return;
        };
        let generation = NOISE_GEN.fetch_add(1, Ordering::SeqCst) + 1;
        NOISE_STOP.store(false, Ordering::SeqCst);
        std::thread::spawn(move || {
            let Ok(out) = plenty_shell::audio::Output::open(littlejoey::noise::RATE, 1) else {
                return;
            };
            if out.start().is_err() {
                return;
            }
            let mut noise = littlejoey::noise::Noise::new(kind, random());
            let mut block = vec![0i16; 2_400];
            // it stops by itself after 45 minutes (the line on Routines says so)
            let until = crate::now_ms() + 45 * 60_000;
            while !NOISE_STOP.load(Ordering::SeqCst)
                && NOISE_GEN.load(Ordering::SeqCst) == generation
                && crate::now_ms() < until
            {
                noise.fill(&mut block);
                if out
                    .write(&block, std::time::Duration::from_millis(200))
                    .is_err()
                {
                    break;
                }
            }
            let _ = out.pause();
        });
    }
    fn pick_photo(&self, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        let p: &'static ShellPhone = self.0;
        let _ = plenty_shell::files::pick(p, &plenty_shell::files::Pick::Image, move |got| {
            then(
                got.and_then(|address| plenty_shell::files::read(p, &address).ok())
                    .filter(|b| b.len() < 64 * 1024 * 1024),
            );
        });
    }
    fn other_sync_status(&self) -> Option<plenty_ui::settings::OtherSync> {
        let keep = sync_keep(self.0)?;
        let now = crate::now_ms();
        let s = keep.status();
        let paired = keep
            .pairs(now)
            .into_iter()
            .map(|p| plenty_ui::settings::Paired {
                last: s.pair_sync.get(&p.id).copied().unwrap_or(0),
                problem: s.pair_problem.get(&p.id).cloned(),
                name: p.name,
            })
            .collect();
        Some(plenty_ui::settings::OtherSync {
            app: w("app_name"),
            phone: true,
            folder: false,
            paired,
            running: plenty_sync::phone::runner::running(&keep),
            folder_name: None,
            lock: keep.lock().name().into(),
            folder_last: 0,
            folder_problem: None,
            every: 60,
            now,
        })
    }
    fn pair(
        &self,
        scanned: Option<String>,
        show: Box<dyn Fn(String) + Send + Sync>,
        check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        stop: Arc<AtomicBool>,
        then: Box<dyn FnOnce(Result<String, String>) + Send>,
    ) {
        use plenty_sync::phone::runner::{pair_scan, pair_show, PairProblem};
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || {
            let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
                then(Err(w("plenty_sync_no_wifi")));
                return;
            };
            let name = plenty_shell::phone::device_name(p);
            let ask = |n: &str, c: &str| check(n.to_string(), c.to_string());
            let now = crate::now_ms;
            let r = match scanned {
                Some(text) => pair_scan(
                    &keep,
                    littlejoey_logic::devices::APP,
                    &name,
                    &wifi,
                    &text,
                    &ask,
                    &now,
                ),
                None => pair_show(
                    &keep,
                    littlejoey_logic::devices::APP,
                    &name,
                    &wifi,
                    &|l| show(l.to_string()),
                    &ask,
                    &stop,
                    &now,
                ),
            };
            then(
                r.map(|n| {
                    if n.is_empty() {
                        w("plenty_sync_phone")
                    } else {
                        n
                    }
                })
                .map_err(|e| match e {
                    PairProblem::NoWifi => w("plenty_sync_no_wifi"),
                    PairProblem::NotACode => w("plenty_sync_not_a_code"),
                    PairProblem::OtherApp(a) => {
                        littlejoey_logic::fill("plenty_sync_other_app", &[&a])
                    }
                    PairProblem::CantConnect => w("plenty_sync_cant_connect"),
                    PairProblem::Itself => w("plenty_sync_itself"),
                    PairProblem::Stopped => String::new(),
                    PairProblem::NotPaired => w("plenty_sync_not_paired"),
                }),
            );
        });
    }
    fn other_sync(&self, manual: bool, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || {
            let ran = other_sync_here(
                p,
                if manual {
                    plenty_sync::phone::runner::NOW_MS
                } else {
                    plenty_sync::phone::runner::BACKGROUND_MS
                },
                manual,
            );
            then(ran.problem);
        });
    }
    fn scan_code(&self, prompt: &str, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let _ = plenty_shell::files::pick(
            self.0,
            &plenty_shell::files::Pick::Code(prompt.into()),
            then,
        );
    }
    fn unpair(&self, row: usize) {
        if let Some(keep) = sync_keep(self.0) {
            if let Some(p) = keep.pairs(crate::now_ms()).into_iter().nth(row) {
                keep.remove_pair(&p.id, true, crate::now_ms());
            }
        }
    }
    fn pick_folder(&self, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let _ = plenty_shell::files::pick(self.0, &plenty_shell::files::Pick::Folder, move |got| {
            then(got)
        });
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

/// A backup into the folder the person picked (Android's document tree), keeping the newest 7 there.
fn backup_to_tree(p: &ShellPhone, k: &Kept, tree: &str) -> Result<(), String> {
    use plenty_sync::phone::folder::Folder;
    use std::io::Write;
    let android = Android(p);
    let bytes = littlejoey_logic::data::backup(k, &android)?;
    let folder = plenty_shell::files::TreeFolder::new(p, tree);
    let name = littlejoey_logic::data::backup_name(&android);
    let mut out = folder.write(None, &name).map_err(|e| e.to_string())?;
    out.write_all(&bytes).map_err(|e| e.to_string())?;
    drop(out);
    let mut names: Vec<String> = folder
        .list(None)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|l| l.name)
        .filter(|n| n.starts_with("plenty-littlejoey-") && n.ends_with(".zip"))
        .collect();
    names.sort();
    while names.len() > 7 {
        let old = names.remove(0);
        let _ = folder.remove(None, &old);
    }
    Ok(())
}

/// Other ways to sync's place (`<no-backup>/plenty_sync`), made once.
fn sync_keep(p: &ShellPhone) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
    static KEEP: OnceLock<Arc<plenty_sync::phone::keep::Keep>> = OnceLock::new();
    if let Some(k) = KEEP.get() {
        return Some(k.clone());
    }
    let dir = p.no_backup()?.join("plenty_sync");
    let sealer = plenty_shell::secret::KeystoreSealer::sync(p).ok()?;
    let keep = plenty_sync::phone::keep::Keep::new(dir, Box::new(sealer));
    Some(KEEP.get_or_init(|| Arc::new(keep)).clone())
}

/// One sync with the paired phones, here and now; then the next one is set.
fn other_sync_here(
    p: &ShellPhone,
    listen_ms: i64,
    manual: bool,
) -> plenty_sync::phone::runner::Ran {
    use plenty_sync::phone::runner::{self, App};
    let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
        return runner::Ran::default();
    };
    let Ok(_one) = HOOKS.lock() else {
        return runner::Ran::default();
    };
    let Some(k) = kept(p) else {
        return runner::Ran::default();
    };
    let joined = client(p).is_some_and(|c| c.is_joined());
    let store = littlejoey_logic::devices::Phones {
        store: &k.store,
        joined,
    };
    let name = plenty_shell::phone::device_name(p);
    let app = App {
        app: littlejoey_logic::devices::APP,
        name: &name,
        collections: vec![littlejoey::COLLECTION.to_string()],
        store: &store,
        phone: true,
        folder: false,
        files: true,
    };
    let open = |_: &str| -> Option<Box<dyn plenty_sync::phone::folder::Folder>> { None };
    let ran = runner::run(
        &keep,
        &app,
        &wifi,
        &open,
        &|| None,
        listen_ms,
        manual,
        &crate::now_ms,
    );
    if keep.is_set_up(crate::now_ms()) {
        let _ = plenty_shell::background::schedule(
            p,
            littlejoey_logic::devices::JOB,
            plenty_shell::background::When::Once(littlejoey_logic::devices::next_in(
                crate::now_ms(),
                60,
            )),
            false,
        );
    }
    ran
}

/// The privacy round (Plenty Core 0.33.0): Little Joey goes online (Plenty Connect) and shares files (exports, the
/// nurse's PDF), so every online piece.
fn privacy_on(p: &ShellPhone, shared: &plenty_ui::shared::Shared) -> Option<String> {
    plenty_shell::privacy_round::start(p.files(), plenty_shell::privacy_round::online_pieces(true));
    plenty_shell::privacy_round::apply(shared)
}

/// What notifications show on a locked phone (Settings › Notifications › On the lock screen).
fn lock_words(id: &str) {
    plenty_shell::lockscreen::set_lock_screen(plenty_shell::lockscreen::from_setting(
        id,
        &w("app_name"),
        &w("lj_lock_words"),
    ));
}

/// Background jobs: a sync (then the calls for help), and listening again after a restart.
fn background_hook(job: &str, p: &ShellPhone) -> bool {
    // the privacy round and the lock screen's words before a background job (it may show notifications)
    if let Some(k) = kept(p) {
        let _ = privacy_on(p, &plenty_ui::shared::Shared::from_prefs(&k.state.shared));
        lock_words(&k.settings.lock_screen());
    }
    if job == plenty_shell::listen::JOB {
        start_listening(p);
        return true;
    }
    if job == littlejoey_logic::devices::JOB {
        let _ = other_sync_here(p, plenty_sync::phone::runner::BACKGROUND_MS, false);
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
    // a backup a day into the app's own backups folder, the newest 7 kept
    if let (Some(k), Some(files)) = (kept(p), p.files()) {
        let dir = files.join("rust").join("backups");
        let last = std::fs::read_dir(&dir)
            .ok()
            .and_then(|d| {
                d.filter_map(|e| e.ok()?.metadata().ok()?.modified().ok())
                    .max()
            })
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        if littlejoey_logic::data::backup_due(last, crate::now_ms()) {
            let _ = littlejoey_logic::data::daily_backup(&k, &Android(p), &dir);
            // and into the folder the person picked, if they did (the newest 7 kept there too)
            if !k.state.backup_tree.is_empty() {
                let _ = backup_to_tree(p, &k, &k.state.backup_tree);
            }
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

/// The Today widget (5.36): the child, when they last fed, asleep or awake, the next side, and four one-tap buttons.
fn widget_hook(
    _widget: i32,
    tap: Option<&str>,
    p: &ShellPhone,
) -> Option<plenty_shell::widget::WidgetView> {
    let mut k = kept(p)?;
    let android = Android(p);
    if let (Some(t), Some(child)) = (tap, k.current_child()) {
        let _one = HOOKS.lock();
        let who = who(&mut k, p);
        match t {
            "nappy" => {
                if let Some(e) = littlejoey::act::nappy(&child.id, "wet", android.now(), &who) {
                    let _ = act::log(&mut k, &android, &prefix(p), e);
                }
            }
            "sleep" => {
                let running = k.timers().into_iter().find(|x| {
                    x.child_id == child.id && x.kind == littlejoey::model::TimerType::Sleep
                });
                match running {
                    Some(x) => {
                        let _ = act::timer_done(&mut k, &android, &prefix(p), &x.id, &who);
                    }
                    None => {
                        let _ = act::start_timer(
                            &mut k,
                            &android,
                            &prefix(p),
                            &child.id,
                            littlejoey::model::TimerType::Sleep,
                            None,
                            &who,
                        );
                    }
                }
            }
            "pump" => {
                let _ = act::start_timer(
                    &mut k,
                    &android,
                    &prefix(p),
                    &child.id,
                    littlejoey::model::TimerType::Pump,
                    None,
                    &who,
                );
            }
            _ => {}
        }
    }
    let Some(child) = k.current_child() else {
        return Some(
            plenty_shell::widget::WidgetView::new("lj_widget")
                .text("lj_widget_child", &w("lj_widget_empty"))
                .open("lj_widget_child", ""),
        );
    };
    let zone = littlejoey_logic::phone::tz(&android);
    let t = littlejoey::view::today(
        &child,
        &k.entries(),
        &k.timers(),
        &k.settings,
        android.now(),
        &zone,
        &k.me(),
    );
    let line = |key: &str| {
        t.tiles
            .iter()
            .find(|x| x.key == key)
            .map(|x| format!("{} · {}", x.title, x.when))
            .unwrap_or_default()
    };
    let next = t
        .tiles
        .iter()
        .find(|x| x.key == "feed")
        .map(|x| x.line.clone())
        .unwrap_or_default();
    Some(
        plenty_shell::widget::WidgetView::new("lj_widget")
            .text("lj_widget_child", &child.name)
            .text("lj_widget_fed", &line("feed"))
            .text("lj_widget_sleep", &line("sleep"))
            .text("lj_widget_next", &next)
            .open("lj_widget_child", "")
            .open("lj_widget_feed", "feed")
            .tap("lj_widget_sleep_b", "sleep")
            .tap("lj_widget_nappy", "nappy")
            .tap("lj_widget_pump", "pump"),
    )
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
    widget: widget_hook,
}
