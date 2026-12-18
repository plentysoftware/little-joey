//! Little Joey in Rust (design handover 3.0.0): the screens wired to the app logic (`littlejoey-logic`), the engine
//! (`littlejoey`) and Plenty Core's pieces. The phone is reached only through [`AppPhone`] (the shell on Android).

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use littlejoey::model::{EntryType, Fed, Record, Side, TimerType};
use littlejoey::timer::Action;
use littlejoey_logic::keep::Kept;
use littlejoey_logic::phone::{jobs, tz, Phone};
use littlejoey_logic::{act, fill, pages, sync, w, ACCENT, BAR};
use plenty_ui::settings::{ids, Page, Value};
use plenty_ui::shared::{Ctx, Nav, Shared, Tapped};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

// Slint's generated code isn't held to the app's lints
#[allow(
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    missing_docs
)]
mod ui {
    slint::include_modules!();
}
pub use ui::*;

plenty_ui::slint_glue!(JoeyWindow, app_icon);
plenty_ui::colour_glue!(JoeyWindow, 11);
plenty_ui::lock_glue!(JoeyWindow);
plenty_ui::join_glue!(JoeyWindow);

#[cfg(target_os = "android")]
mod android;
mod more;

/// Little Joey's own icons (`ui/icons`).
fn app_icon(name: &str) -> Option<&'static [u8]> {
    match name {
        "sun" => Some(include_bytes!("../ui/icons/sun.svg")),
        "bars" => Some(include_bytes!("../ui/icons/bars.svg")),
        "dots" => Some(include_bytes!("../ui/icons/dots.svg")),
        "moon" => Some(include_bytes!("../ui/icons/moon.svg")),
        _ => None,
    }
}

/// The app's own icon, for the Settings header card.
const APP_ICON: &[u8] = include_bytes!("../ui/logo.svg");

/// Night look's colours (handover §3): bars `#2A140C` on black, amber text, buttons `#5A2A14` with `#E0A070`.
pub const NIGHT: plenty_ui::theme::Overlay = plenty_ui::theme::Overlay {
    page: 0x000000,
    text: 0xC98A5C,
    bar: 0x2A140C,
    on_bar: 0xC98A5C,
    accent: 0x5A2A14,
    on_accent: 0xE0A070,
};

/// What a date picker hands back: (year, month, day), or nothing.
pub type DateThen = Box<dyn FnOnce(Option<(i32, u32, u32)>) + Send>;

/// What the screens need from the phone besides what the logic needs (the shell on Android).
pub trait AppPhone: Phone {
    /// Opens a link (the privacy policy, Help).
    fn open_link(&self, _url: &str) {}
    /// One of Android's own settings pages (`notifications`, `app`).
    fn open_system(&self, _page: &str) {}
    /// Hide from screenshots.
    fn secure_screen(&self, _on: bool) {}
    /// Asks for a permission (`notifications`).
    fn ask(&self, _permission: &str) {}
    /// Starts the live channel (a change on another phone shows within seconds) now that this phone has joined.
    fn start_live(&self) {}
    /// Writes a backup into the folder the person picked (its address).
    fn backup_to_folder(&self, _k: &Kept, _tree: &str) -> Result<(), String> {
        Ok(())
    }
    /// Notifications are allowed.
    fn notifications_allowed(&self) -> bool {
        true
    }
    /// The phone's own dark mode is on.
    fn phone_dark(&self) -> bool {
        true
    }
    /// The phone's region.
    fn country(&self) -> String {
        "AU".into()
    }
    /// Plenty Connect's client, when the shell has one.
    fn client(&self) -> Option<Arc<plenty_sync::Client>> {
        None
    }
    /// This phone's name (for joining).
    fn device_name(&self) -> String {
        "Phone".into()
    }
    /// Listening for Need a hand? in the background, on or off.
    fn listen(&self, _on: bool) {}
    /// Keeps the screen on (the feeding light).
    fn keep_on(&self, _on: bool) {}
    /// The app window's brightness (None: the phone's own).
    fn brightness(&self, _level: Option<f32>) {}
    /// Android's share sheet with files: (name, type, bytes) each.
    fn share_files(&self, _files: &[(String, String, Vec<u8>)]) -> Result<(), String> {
        Err(w("plenty_move_failed"))
    }
    /// Opens one file the person picks: its bytes.
    /// Android's date picker (Plenty Core's `pickers::date`), starting at (year, month, day); `then` gets the day
    /// picked, or nothing.
    fn pick_date(&self, _at: (i32, u32, u32), then: crate::DateThen) {
        then(None);
    }
    /// A file to make where the person chooses (Transfer between devices' Save to a folder); `then` hears
    /// whether it was written.
    fn save_file(
        &self,
        _name: &str,
        _mime: &str,
        _bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        then(false);
    }
    /// This phone's address on the Wi-Fi and the app's package (Send to a device nearby); None off the Wi-Fi.
    fn nearby(&self) -> Option<(String, String)> {
        None
    }
    fn pick_file(&self, _mime: &str, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        then(None);
    }
    /// Android's fingerprint prompt for App lock.
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(bool) + Send>) {
        then(false);
    }
    /// Asks the home screen to place the widget.
    fn add_widget(&self) -> bool {
        false
    }
    /// NFC is here and on.
    fn nfc_available(&self) -> bool {
        false
    }
    /// Writes a sticker (the next one held to the phone).
    fn nfc_write(&self, _link: &str) {}
    /// How writing went: 0 waiting, 1 done, 2 failed.
    fn nfc_result(&self) -> i32 {
        2
    }
    /// When the phone's dark mode came on while the app was open.
    fn dark_since(&self) -> Option<i64> {
        None
    }
    /// Where the app was opened (a tile, a shortcut, a sticker), once.
    fn opened_at(&self) -> Option<String> {
        None
    }
    /// Sets the icon's shortcuts.
    fn set_shortcuts(&self) {}
    /// Plays white noise (`white`, `pink`, `brown`, `shush`, `heart`), or stops it (None).
    fn play_noise(&self, _kind: Option<&str>) {}
    /// One photo through Android's photo picker (never the file picker): its bytes.
    fn pick_photo(&self, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        then(None);
    }
    /// Other ways to sync's state, for its pages.
    fn other_sync_status(&self) -> Option<plenty_ui::settings::OtherSync> {
        None
    }
    /// Pairs with another phone: shows a code (`scanned` None) or uses a scanned one; `check` asks the person to
    /// check the six digits; `then` hears the other phone's name, or the problem in words ("" when stopped).
    fn pair(
        &self,
        _scanned: Option<String>,
        _show: Box<dyn Fn(String) + Send + Sync>,
        _check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        _stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
        then: Box<dyn FnOnce(Result<String, String>) + Send>,
    ) {
        then(Err(w("plenty_sync_no_wifi")));
    }
    /// A sync with the paired phones now; `then` hears the problem in words, if any.
    fn other_sync(&self, _manual: bool, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// Scans a QR code with the camera: its text.
    fn scan_code(&self, _prompt: &str, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// Unpairs the paired phone at `row`.
    fn unpair(&self, _row: usize) {}
    /// Picks a folder (kept across restarts): its address.
    fn pick_folder(&self, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// The join link the app was opened with (`plentyconnect://join?…`), if any.
    fn join_link_opened(&self) -> Option<String> {
        None
    }
    /// Plenty Core's join flow's phone side (the shell's `ShellJoin`, with Little Joey's own join); None off the
    /// phone.
    fn join_host(&self) -> Option<Rc<dyn plenty_ui::join_start::Host>> {
        None
    }
    /// Send feedback's details: (Android's version, its API level, the phone's maker and model).
    fn about_phone(&self) -> (String, i32, String) {
        ("?".into(), 0, String::new())
    }
    /// The privacy round's settings applied (offline mode, the proxy, What this app sent); a proxy's problem.
    fn privacy_apply(&self, _shared: &Shared) -> Option<String> {
        None
    }
    /// What this app sent's Clear this list.
    fn clear_sent(&self) {}
    /// What Privacy and security and About show of the privacy round.
    fn privacy(&self, _now: i64) -> plenty_ui::privacy::Privacy {
        plenty_ui::privacy::Privacy::default()
    }
    /// What notifications show on a locked phone (`everything`, `words`, `nothing`).
    fn lock_screen(&self, _id: &str) {}
}

thread_local! {
    /// The window, for answers that come back later on the screen's thread.
    static WINDOW: RefCell<Option<slint::Weak<JoeyWindow>>> = const { RefCell::new(None) };
}

/// Notifications were allowed at the last tick.
static NOTIFY_OK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The window, while the app is open.
pub(crate) fn window() -> Option<JoeyWindow> {
    WINDOW.with(|w| w.borrow().as_ref().and_then(|w| w.upgrade()))
}

thread_local! {
    /// The state and the phone, for answers that come back later on the screen's thread (a picked file).
    static STATE: RefCell<Option<(St, Rc<dyn AppPhone>)>> = const { RefCell::new(None) };
}

/// Runs `f` with the state and the phone (on the screen's thread), unless something else has the state.
pub(crate) fn with_state(f: impl FnOnce(&mut Ui, &dyn AppPhone)) {
    let got = STATE.with(|s| s.borrow().as_ref().map(|(st, p)| (st.clone(), p.clone())));
    if let Some((st, phone)) = got {
        if let Ok(mut s) = st.try_borrow_mut() {
            f(&mut s, phone.as_ref());
        }
    }
}

/// The person on this phone as Plenty Connect knows them: (person id, name).
fn joined(phone: &dyn AppPhone) -> Option<(String, String)> {
    let c = phone.client().filter(|c| c.is_joined())?;
    Some((c.person_id()?, c.person_name().unwrap_or_default()))
}

/// The start of every id this phone makes (the server's device prefix once joined).
fn prefix(phone: &dyn AppPhone) -> String {
    phone.client().and_then(|c| c.prefix()).unwrap_or_default()
}

/// Everything the screens keep while the app is open.
pub struct Ui {
    k: Kept,
    nav: Nav,
    shared: Shared,
    /// The last save, for Undo.
    undo: Option<String>,
    /// Already logged: (the new entry's id, the other person's name).
    already: Option<String>,
    /// The breastfeed timer on screen 5.
    ft: String,
    /// The entry tapped on Timeline.
    entry: String,
    /// The child chosen on Today.
    night_manual: Option<(bool, i64)>,
    /// Twins on step 1.
    twins: bool,
    /// More's pages, the forms, the share sheet.
    more: more::More,
    /// The join link last opened with, so it opens Join Plenty Connect once.
    join_link_seen: String,
}

impl Ui {
    fn ctx(&self, phone: &dyn AppPhone) -> Ctx {
        Ctx {
            app: pages::app(),
            bar: BAR,
            accent: ACCENT,
            phone_country: phone.country(),
            phone_first_day: None,
            today: {
                let d = littlejoey::time::date_of(phone.now(), &tz(phone));
                (i32::from(d.year()), d.month() as u32, d.day() as u32)
            },
            licence: "GPL-3.0".into(),
            credits: pages::credits(),
            internet: true,
            your_data: more::your_data(),
            lock: {
                let l = self.lock();
                (l.on, l.after_ms)
            },
            online: vec![plenty_ui::settings::make::note(&w("lj_online_connect"))],
            privacy: phone.privacy(phone.now()),
        }
    }

    fn page(&self, phone: &dyn AppPhone) -> Page {
        let kids: Vec<(String, String)> = self
            .k
            .children()
            .into_iter()
            .map(|c| (c.id, c.name))
            .collect();
        let s = &self.k.settings;
        let mine = more::make_it_yours(self);
        self.nav.page(&self.shared, &self.ctx(phone), &|id| {
            match id {
                ids::MAKE_IT_YOURS => return Some(mine.clone()),
                ids::CONNECT => return Some(more::connect_page(phone)),
                ids::BACKUPS => return Some(more::backups_page(self, phone)),
                ids::PERMISSIONS => return Some(more::permissions_page(phone)),
                _ => {}
            }
            if let Some(p) = more::other_sync_page(phone, id) {
                return Some(p);
            }
            pages::own_page(id, s, &kids)
        })
    }

    /// App lock, kept beside the shared settings.
    fn lock(&self) -> plenty_ui::lock::Lock {
        plenty_ui::lock::Lock::from_prefs(&self.k.state.shared)
    }

    /// Keeps the shared settings and App lock.
    fn keep_prefs(&mut self, lock: Option<&plenty_ui::lock::Lock>) {
        let l = lock.cloned().unwrap_or_else(|| self.lock());
        let mut m = self.shared.to_prefs();
        m.extend(l.to_prefs());
        self.k.state.shared = m;
        let _ = self.k.save();
    }
}

type St = Rc<RefCell<Ui>>;

fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

fn strings(v: Vec<String>) -> ModelRc<SharedString> {
    model(v.into_iter().map(SharedString::from).collect())
}

fn tabs() -> ModelRc<Tab> {
    let icon = |n: &str| {
        app_icon(n)
            .or_else(|| plenty_ui::icons::svg(n))
            .and_then(|b| slint::Image::load_from_svg_data(b).ok())
            .unwrap_or_default()
    };
    model(vec![
        Tab {
            label: w("lj_tab_today").into(),
            icon: icon("sun"),
            action: false,
        },
        Tab {
            label: w("lj_tab_timeline").into(),
            icon: icon("list"),
            action: false,
        },
        Tab {
            label: w("lj_tab_trends").into(),
            icon: icon("bars"),
            action: false,
        },
        Tab {
            label: w("lj_tab_more").into(),
            icon: icon("dots"),
            action: false,
        },
    ])
}

/// The look: the person's theme, with night look over it while it's on (handover §8.4).
fn apply_look(win: &JoeyWindow, st: &Ui, phone: &dyn AppPhone) {
    let (bar, accent) = st.k.settings.colours();
    let night = st.k.settings.night();
    let now = phone.now();
    let minute = littlejoey::time::minute_of_day(now, &tz(phone));
    let manual = st.night_manual.map(|(on, at)| littlejoey::night::Manual {
        on,
        minutes_ago: ((now - at) / 60_000).clamp(0, 100_000) as i32,
    });
    let dark = phone.phone_dark();
    let since = phone
        .dark_since()
        .filter(|t| {
            littlejoey::time::date_of(*t, &tz(phone)) == littlejoey::time::date_of(now, &tz(phone))
        })
        .map(|t| littlejoey::time::minute_of_day(t, &tz(phone)));
    let on = littlejoey::night::is_on(
        &night,
        minute,
        littlejoey::night::Phone {
            dark,
            dark_since: since,
        },
        manual,
    );
    apply_theme_over(
        win,
        &st.shared.choices,
        dark,
        bar,
        accent,
        on.then_some(&NIGHT),
    );
    win.set_night_label(
        w(if on {
            "lj_night_off_now"
        } else {
            "lj_night_on_now"
        })
        .into(),
    );
}

/// The person on this phone (joined: Plenty Connect's id; else this phone's own).
fn me_of(st: &Ui, phone: &dyn AppPhone) -> String {
    joined(phone)
        .map(|(id, _)| id)
        .unwrap_or_else(|| st.k.state.me.clone())
}

fn show_today(win: &JoeyWindow, st: &Ui, phone: &dyn AppPhone) {
    let now = phone.now();
    let zone = tz(phone);
    let children = st.k.children();
    win.set_today_title(w("lj_tab_today").into());
    if children.len() > 1 {
        win.set_child_chips(strings(children.iter().map(|c| c.name.clone()).collect()));
        let i = children
            .iter()
            .position(|c| c.id == st.k.state.child)
            .unwrap_or(0);
        win.set_child_chip(i as i32);
    } else {
        win.set_child_chips(strings(Vec::new()));
    }
    let Some(child) = st.k.current_child() else {
        win.set_child_line(w("lj_no_child_line").into());
        win.set_timers(model(Vec::new()));
        win.set_tiles(model(Vec::new()));
        win.set_totals(SharedString::new());
        return;
    };
    let t = littlejoey::view::today(
        &child,
        &st.k.entries(),
        &st.k.timers(),
        &st.k.settings,
        now,
        &zone,
        &me_of(st, phone),
    );
    win.set_child_line(if children.len() > 1 {
        SharedString::new()
    } else {
        t.child_line.into()
    });
    win.set_timers(model(
        t.timers
            .into_iter()
            .map(|c| TimerCardData {
                id: c.id.into(),
                title: c.title.into(),
                line: c.line.into(),
                face: c.face.into(),
                done_label: c.done_label.into(),
                paused: c.paused,
                sided: c.sided,
                still: c.still.into(),
            })
            .collect(),
    ));
    win.set_tiles(model(
        t.tiles
            .into_iter()
            .map(|x| TileData {
                key: x.key.into(),
                title: x.title.into(),
                line: x.line.into(),
                when: x.when.into(),
            })
            .collect(),
    ));
    win.set_totals(t.totals.into());
    win.set_on_the_way(t.on_the_way);
}

fn show_timeline(win: &JoeyWindow, st: &Ui, phone: &dyn AppPhone) {
    let Some(child) = st.k.current_child() else {
        win.set_rows(model(Vec::new()));
        return;
    };
    let q = win.get_search().to_string();
    let rows = littlejoey::view::timeline(&st.k.entries(), &child.id, phone.now(), &tz(phone), &q);
    let mut last = String::new();
    win.set_rows(model(
        rows.into_iter()
            .map(|r| {
                let first = r.day != last;
                last = r.day.clone();
                EntryRow {
                    id: r.id.into(),
                    title: r.title.into(),
                    detail: r.detail.into(),
                    when: r.when.into(),
                    day: r.day.into(),
                    first_of_day: first,
                }
            })
            .collect(),
    ));
}

fn show_trends(win: &JoeyWindow, st: &Ui, phone: &dyn AppPhone) {
    let days = match win.get_range() {
        1 => 30,
        2 => 365,
        _ => 7,
    };
    let mut cards = Vec::new();
    if let Some(child) = st.k.current_child() {
        let zone = tz(phone);
        let entries = st.k.entries();
        let on = littlejoey::settings::Trackers::from(&st.k.settings);
        let today = littlejoey::time::date_of(phone.now(), &zone);
        // today counts, and only the days since the first thing logged: one feed logged today was "0.0 a day"
        // (Pixel, 18 Dec), the average taken over the week before anything was logged, today left out
        let first = entries
            .iter()
            .filter(|e| e.child_id == child.id)
            .map(|e| e.start)
            .min()
            .map(|t| littlejoey::time::date_of(t, &zone));
        let mut d = today;
        let (mut feeds, mut sleep, mut wet, mut dirty, mut n) = (0i64, 0i64, 0i64, 0i64, 0i64);
        for _ in 0..days {
            if first.is_some_and(|f| d < f) {
                break;
            }
            let t = littlejoey::day::totals(&entries, &child.id, d, &zone, &on);
            feeds += i64::from(t.feeds);
            sleep += littlejoey::day::sleep_split(&entries, &child.id, d, &zone);
            wet += i64::from(t.wet);
            dirty += i64::from(t.dirty);
            n += 1;
            let Ok(prev) = d.yesterday() else { break };
            d = prev;
        }
        let n = n.max(1);
        let longest = entries
            .iter()
            .filter(|e| {
                e.child_id == child.id
                    && e.kind == EntryType::Sleep
                    && e.start >= phone.now() - days * littlejoey::DAY
            })
            .map(littlejoey::model::Entry::length)
            .max()
            .unwrap_or(0);
        cards.push(StatCard {
            title: w("lj_sleep_a_day").into(),
            big: fill("lj_avg", &[&littlejoey::time::span(sleep / n)]).into(),
            line: SharedString::new(),
        });
        cards.push(StatCard {
            title: w("lj_longest_sleep").into(),
            big: littlejoey::time::span(longest).into(),
            line: SharedString::new(),
        });
        cards.push(StatCard {
            title: w("lj_feeds_a_day").into(),
            big: format!("{:.1}", feeds as f64 / n as f64).into(),
            line: SharedString::new(),
        });
        cards.push(StatCard {
            title: w("lj_wet_dirty_day").into(),
            big: format!(
                "{:.1} · {:.1}",
                wet as f64 / n as f64,
                dirty as f64 / n as f64
            )
            .into(),
            line: SharedString::new(),
        });
        if let Some(m) =
            littlejoey::summary::usually_feeds_now(&entries, &child.id, phone.now(), &zone)
        {
            cards.push(StatCard {
                title: w("lj_usually_feeds").into(),
                big: littlejoey::time::clock_of(m, false).into(),
                line: w("lj_own_records").into(),
            });
        }
    }
    win.set_stats(model(cards));
    win.set_trends_note(w("lj_own_numbers").into());
}

fn show_more(win: &JoeyWindow, st: &Ui, phone: &dyn AppPhone) {
    let mut rows = Vec::new();
    if let Some(child) = st.k.current_child() {
        let me = joined(phone)
            .map(|(id, _)| id)
            .unwrap_or_else(|| st.k.state.me.clone());
        let children = st.k.children();
        let entries = st.k.entries();
        let records = st.k.records();
        let shares = act::shares(&st.k, &me);
        let ppl = phone.client().map(|c| c.people()).unwrap_or_default();
        let zone = tz(phone);
        let book = littlejoey::pages::Book {
            children: &children,
            entries: &entries,
            records: &records,
            settings: &st.k.settings,
            shares: &shares,
            people: &ppl,
            me: &me,
            now: phone.now(),
            tz: &zone,
        };
        rows = littlejoey::pages::more(&book, &child)
            .into_iter()
            .map(|i| MoreRow {
                id: i.id.into(),
                title: i.title.into(),
                line: i.line.into(),
            })
            .collect();
    }
    win.set_more_rows(model(rows));
    win.set_hand_label(w("lj_need_hand").into());
}

/// Everything on the tabs, again.
fn refresh(win: &JoeyWindow, st: &Ui, phone: &dyn AppPhone) {
    apply_look(win, st, phone);
    show_today(win, st, phone);
    show_timeline(win, st, phone);
    show_trends(win, st, phone);
    show_more(win, st, phone);
    if win.get_screen() == 5 {
        show_feed_timer(win, st, phone);
    }
}

fn show_feed_timer(win: &JoeyWindow, st: &Ui, phone: &dyn AppPhone) {
    let Some(Record::Timer(t)) = st.k.record(&st.ft) else {
        win.set_screen(0);
        return;
    };
    let now = phone.now();
    let (l, r) = t.side_totals(now);
    let name =
        st.k.children()
            .into_iter()
            .find(|c| c.id == t.child_id)
            .map(|c| c.name)
            .unwrap_or_default();
    win.set_ft_title(w("lj_breastfeed").into());
    win.set_ft_line(
        fill(
            "lj_started_at",
            &[
                &name,
                &littlejoey::time::clock(t.started_at, &tz(phone), false),
            ],
        )
        .into(),
    );
    win.set_ft_face(littlejoey::time::stopwatch(t.elapsed(now)).into());
    win.set_ft_left(w("lj_left").into());
    win.set_ft_right(w("lj_right").into());
    win.set_ft_left_time(littlejoey::time::stopwatch(l).into());
    win.set_ft_right_time(littlejoey::time::stopwatch(r).into());
    win.set_ft_side(if t.side == Some(Side::Right) { 1 } else { 0 });
    win.set_ft_paused(t.is_paused());
    win.set_ft_note(fill("lj_total", &[&littlejoey::time::span(t.elapsed(now))]).into());
    win.set_ft_done_label(w("lj_done").into());
}

pub(crate) fn show_settings(win: &JoeyWindow, st: &Ui, phone: &dyn AppPhone) {
    let p = st.page(phone);
    let main = st.nav.depth() == 0;
    win.set_settings_title(p.title.clone().into());
    win.set_settings_header(if main {
        w("app_home_name").into()
    } else {
        p.title.clone().into()
    });
    win.set_settings_line(p.description.clone().into());
    let kids: Vec<(String, String)> =
        st.k.children()
            .into_iter()
            .map(|c| (c.id, c.name))
            .collect();
    let s = &st.k.settings;
    let icon = st.nav.header_icon(&st.shared, &st.ctx(phone), &|id| {
        pages::own_page(id, s, &kids)
    });
    let (img, has, is_app) = settings_header_icon(&icon, APP_ICON);
    win.set_settings_header_icon(img);
    win.set_settings_has_header_icon(has);
    win.set_settings_header_is_app(is_app);
    win.set_settings_sections(settings_sections(&p));
}

fn say(win: &JoeyWindow, text: &str, undo: bool) {
    win.set_message_undo(undo);
    win.set_message(text.into());
}

/// A new entry was kept: Saved · Undo, or Already logged if another person logged the same a moment ago.
fn saved(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone, id: String, words: &str) {
    let entries = st.k.entries();
    let child = st.k.current_child().map(|c| c.name).unwrap_or_default();
    let found = entries
        .iter()
        .find(|e| e.id == id)
        .and_then(|new| littlejoey::dupes::already_logged(new, &entries).cloned());
    if let Some(other) = found {
        let clock = littlejoey::time::clock(other.start, &tz(phone), false);
        win.set_already_title(w("lj_already_title").into());
        win.set_already_text(
            littlejoey::dupes::question(&other, &child, phone.now(), &clock).into(),
        );
        win.set_already_keep(w("lj_keep_both").into());
        win.set_already_use(fill("lj_use_theirs", &[&other.by_name]).into());
        st.already = Some(id);
        win.set_dialog(6);
    } else {
        st.undo = Some(id);
        say(win, words, true);
    }
}

fn who(st: &mut Ui, phone: &dyn AppPhone) -> littlejoey::act::Who {
    let device = phone
        .client()
        .and_then(|c| c.device_id())
        .unwrap_or_default();
    act::who(&mut st.k, phone, joined(phone), &device)
}

fn start(
    win: &JoeyWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    kind: TimerType,
    side: Option<Side>,
) -> Option<String> {
    let child = st.k.current_child()?.id;
    let who = who(st, phone);
    // the first timer asks for notifications, and says why first (Android's question came with no reason)
    if !phone.notifications_allowed() {
        say(win, &w("lj_why_notifications"), false);
        phone.ask("notifications");
    }
    act::start_timer(&mut st.k, phone, &prefix(phone), &child, kind, side, &who).ok()
}

fn panel(
    win: &JoeyWindow,
    title: &str,
    line: &str,
    buttons: Vec<(&str, String, String, bool)>,
    link: &str,
    dialog: i32,
) {
    win.set_panel_title(title.into());
    win.set_panel_line(line.into());
    win.set_panel_buttons(model(
        buttons
            .into_iter()
            .map(|(k, t, l, main)| TileData {
                key: k.into(),
                title: t.into(),
                line: l.into(),
                when: if main {
                    "main".into()
                } else {
                    SharedString::new()
                },
            })
            .collect(),
    ));
    win.set_panel_link(link.into());
    win.set_dialog(dialog);
}

/// A panel of big buttons from owned keys and words.
fn panel_owned(
    win: &JoeyWindow,
    title: &str,
    line: &str,
    buttons: Vec<(String, String)>,
    dialog: i32,
) {
    win.set_panel_title(title.into());
    win.set_panel_line(line.into());
    win.set_panel_buttons(model(
        buttons
            .into_iter()
            .map(|(k, t)| TileData {
                key: k.into(),
                title: t.into(),
                line: SharedString::new(),
                when: SharedString::new(),
            })
            .collect(),
    ));
    win.set_panel_link(SharedString::new());
    win.set_dialog(dialog);
}

fn tile_tapped(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone, key: &str) {
    let Some(child) = st.k.current_child() else {
        return;
    };
    let on = littlejoey::settings::Trackers::from(&st.k.settings);
    match key {
        "feed" => {
            if let Some(t) =
                st.k.timers()
                    .into_iter()
                    .find(|t| t.child_id == child.id && t.kind == TimerType::Breast)
            {
                st.ft = t.id;
                win.set_screen(5);
                show_feed_timer(win, st, phone);
                return;
            }
            let next = littlejoey::day::next_side(&st.k.entries(), &child.id);
            let mut b = Vec::new();
            if on.breast {
                b.push((
                    "left",
                    w("lj_left"),
                    if next == Side::Left {
                        w("lj_next_side_short")
                    } else {
                        w("lj_last_time")
                    },
                    next == Side::Left,
                ));
                b.push((
                    "right",
                    w("lj_right"),
                    if next == Side::Right {
                        w("lj_next_side_short")
                    } else {
                        w("lj_last_time")
                    },
                    next == Side::Right,
                ));
            }
            if on.bottle {
                b.push((
                    "bottle",
                    w("lj_bottle"),
                    String::new(),
                    !on.breast || child.fed == Fed::Bottle,
                ));
            }
            if on.pump {
                b.push(("pump", w("lj_pump"), String::new(), false));
            }
            if on.solids {
                b.push(("solids", w("lj_solids"), String::new(), false));
            }
            panel(win, &w("lj_feed"), &w("lj_feed_panel_line"), b, "", 2);
        }
        "sleep" => {
            if st
                .k
                .timers()
                .iter()
                .any(|t| t.child_id == child.id && t.kind == TimerType::Sleep)
            {
                return;
            }
            start(win, st, phone, TimerType::Sleep, None);
            refresh(win, st, phone);
        }
        "nappy" => panel(
            win,
            &w("lj_nappy"),
            &w("lj_nappy_panel_line"),
            vec![
                ("wet", w("lj_wet"), w("lj_most_often"), true),
                ("dirty", w("lj_dirty"), String::new(), false),
                ("both", w("lj_both"), String::new(), false),
                ("dry", w("lj_dry"), String::new(), false),
            ],
            &w("lj_nappy_details"),
            3,
        ),
        "bottle" => open_bottle(win, st),
        "pump" => {
            start(win, st, phone, TimerType::Pump, None);
            refresh(win, st, phone);
        }
        "tummy" => {
            start(win, st, phone, TimerType::Tummy, None);
            refresh(win, st, phone);
        }
        _ => {}
    }
}

fn open_bottle(win: &JoeyWindow, st: &Ui) {
    let d = st.k.settings.get("bottle.default");
    let ml = d
        .get("ml")
        .and_then(serde_json::Value::as_i64)
        .filter(|m| (10..=1000).contains(m))
        .unwrap_or(120);
    win.set_bottle_title(w("lj_bottle").into());
    win.set_bottle_ml(ml as i32);
    win.set_bottle_ml_label(w("lj_n_ml").replace("%1$s ", "").into());
    win.set_milks(strings(vec![
        w("lj_milk_formula"),
        w("lj_milk_expressed"),
        w("lj_milk_mixed"),
        w("lj_milk_donor"),
    ]));
    win.set_milk(0);
    win.set_quick_amounts(model(
        st.k.settings
            .quick_amounts()
            .into_iter()
            .map(|a| a as i32)
            .collect(),
    ));
    win.set_dialog(5);
}

fn panel_picked(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone, key: &str) {
    if let Some(what) = key.strip_prefix("nfc:") {
        more::nfc_write(win, st, phone, what);
        return;
    }
    let Some(child) = st.k.current_child() else {
        return;
    };
    match key {
        "left" | "right" => {
            let side = if key == "left" {
                Side::Left
            } else {
                Side::Right
            };
            if let Some(id) = start(win, st, phone, TimerType::Breast, Some(side)) {
                st.ft = id;
                win.set_screen(5);
            }
        }
        "bottle" => open_bottle(win, st),
        "pump" => {
            start(win, st, phone, TimerType::Pump, None);
        }
        "tummy" => {
            start(win, st, phone, TimerType::Tummy, None);
        }
        "bath" => {
            start(win, st, phone, TimerType::Bath, None);
        }
        "solids" | "note" => {
            // a note with nothing in it, or solids with no food named, isn't worth keeping: the form asks
            let now_minute = littlejoey::time::minute_of_day(phone.now(), &tz(phone));
            st.more.pages.clear();
            st.more.from_settings = false;
            more::open_form(win, st, key, Some(&child.id), now_minute);
        }
        "wet" | "dirty" | "both" | "dry" => {
            let who = who(st, phone);
            if let Some(e) = littlejoey::act::nappy(&child.id, key, phone.now(), &who) {
                if let Ok(id) = act::log(&mut st.k, phone, &prefix(phone), e) {
                    let what = w(match key {
                        "wet" => "lj_wet",
                        "dirty" => "lj_dirty",
                        "both" => "lj_both",
                        _ => "lj_dry",
                    });
                    saved(win, st, phone, id, &fill("lj_nappy_saved", &[&what]));
                }
            }
        }
        _ => {}
    }
    refresh(win, st, phone);
}

fn add_tapped(win: &JoeyWindow, st: &Ui) {
    let on = littlejoey::settings::Trackers::from(&st.k.settings);
    let mut b = Vec::new();
    if on.bottle {
        b.push(("bottle", w("lj_bottle"), String::new(), false));
    }
    if on.pump {
        b.push(("pump", w("lj_pump"), String::new(), false));
    }
    if on.solids {
        b.push(("solids", w("lj_solids"), String::new(), false));
    }
    if on.play {
        b.push(("tummy", w("lj_tummy"), String::new(), false));
        b.push(("bath", w("lj_bath"), String::new(), false));
    }
    b.push(("note", w("lj_note"), String::new(), false));
    panel(win, &w("lj_log_else"), &w("lj_only_used"), b, "", 4);
}

fn settings_tapped(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone, s: usize, r: usize) {
    let Some(row) = st
        .page(phone)
        .sections
        .get(s)
        .and_then(|x| x.rows.get(r))
        .cloned()
    else {
        return;
    };
    if let plenty_ui::settings::Row::Action {
        id: "lj_child",
        title,
        ..
    } = row.base()
    {
        if let Some(c) = st.k.children().into_iter().find(|c| c.name == *title) {
            more::child_page(win, st, phone, &c);
        }
        return;
    }
    match st.nav.tap(&row) {
        Tapped::Opened => show_settings(win, st, phone),
        Tapped::Choose {
            title,
            options,
            chosen,
        } => {
            win.set_choice_title(title.into());
            win.set_choice_options(strings(options));
            win.set_choice_index(chosen as i32);
            win.set_dialog(1);
        }
        Tapped::Set(key, v) => set_value(win, st, phone, &key, &v),
        Tapped::Action(id) if more::other_sync_action(win, st, phone, &id, r) => {}
        Tapped::Action(id) => settings_action(win, st, phone, &id),
        // Transfer between devices' buttons and What's stored (Plenty Core 0.32.0)
        Tapped::Move(m) => settings_action(win, st, phone, m.id()),
        Tapped::Colour => {
            if let plenty_ui::settings::Row::Colour {
                title,
                key,
                palette,
                chosen,
                ..
            } = row.base().clone()
            {
                open_colour(win, &title, key, &palette, chosen);
            }
        }
        Tapped::Open(url) => phone.open_link(&url),
        Tapped::Join => open_join(win, phone),
        Tapped::Nothing => {}
    }
}

fn set_value(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone, key: &str, v: &Value) {
    if key == "sync_minutes" {
        if let Value::Int(m) = v {
            if let Some(d) = phone.data_dir() {
                littlejoey_logic::keep::SyncInfo::change(&d, |i| i.minutes = *m);
            }
            phone.every(jobs::SYNC, *m);
        }
        show_settings(win, st, phone);
        return;
    }
    if key == "colours.idea" {
        if let Value::Text(t) = v {
            if let Some((_, bar, accent)) = littlejoey::settings::COLOUR_IDEAS
                .iter()
                .find(|(n, _, _)| n == t)
            {
                st.shared
                    .set("plenty_bar_color", &Value::Int(i64::from(*bar)));
                st.shared
                    .set("plenty_accent_color", &Value::Int(i64::from(*accent)));
                st.keep_prefs(None);
            }
        }
    }
    if st.shared.set(key, v) {
        st.keep_prefs(None);
        if key == "plenty_secure_screen" {
            phone.secure_screen(matches!(v, Value::Bool(true)));
        }
    } else if pages::set(&mut st.k.settings, key, v) {
        if key == "notify.helpStraightAway" {
            phone.listen(matches!(v, Value::Bool(true)));
        }
        if key == littlejoey::settings::LOCK_SCREEN {
            phone.lock_screen(&st.k.settings.lock_screen());
        }
    }
    let _ = st.k.save();
    apply_look(win, st, phone);
    show_settings(win, st, phone);
}

fn settings_action(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    match id {
        // What this app sent's Clear this list (the privacy round)
        x if x == plenty_ui::privacy::CLEAR_SENT => {
            phone.clear_sent();
            show_settings(win, st, phone);
        }
        // Plenty Core 0.33.0's own Help and Send feedback pages (Help opened the GitHub README, Send feedback the mail
        // chooser straight away)
        "help" => open_help(win),
        "help_web" => phone.open_link(&plenty_ui::help::web_page(&pages::app())),
        // Running timers' row: Android's own notification settings, where the timers' channel is turned off or on
        "android_notifications" | "lj_channel_timers" => phone.open_system("notifications"),
        "plenty_bin" | "bin" | "recycle_bin" => show_bin(win, st),
        "lj_add_child" | "lj_add_on_way" => {
            win.set_s1_kind(if id == "lj_add_on_way" { 1 } else { 0 });
            win.set_s1_from_settings(true);
            step1_words(win);
            win.set_screen(3);
        }
        // every way in to joining opens Plenty Core's one flow (Use Plenty Connect, or Scan and Paste)
        "paste" | "scan" | "join" => open_join(win, phone),
        "lj_nfc" => more::nfc(win, st, phone),
        "add_widget" => {
            if !phone.add_widget() {
                say(win, &w("lj_widgets_line"), false);
            }
        }
        "add_tile" => say(win, &w("lj_tiles_line"), false),
        "app_lock" => {
            let lock = st.lock();
            let purpose = if lock.on {
                plenty_ui::lock::Purpose::TurnOff
            } else {
                plenty_ui::lock::Purpose::TurnOn
            };
            open_lock(win, purpose, &lock);
        }
        "sync_now" => {
            say(win, &w("plenty_connect_syncing"), false);
            phone.run_job(jobs::SYNC, true);
        }
        "leave" | "leave_all" => more::leave_ask(win, st, id == "leave_all"),
        "notifications" => {
            if phone.notifications_allowed() {
                phone.open_system("notifications");
            } else {
                phone.ask("notifications");
            }
        }
        "android_permissions" => phone.open_system("app"),
        "feedback" => {
            win.set_fb_details(feedback_details(phone).into());
            win.set_screen(11);
        }
        "privacy_link" => phone.open_link("https://apps.plentysoftware.org/privacy/"),
        // Help's Plenty Software row (Plenty Core before housekeeping-core passes it here)
        "plenty_software" => phone.open_link(plenty_ui::actions::WEBSITE),
        "made_by" | "source" => phone.open_link("https://github.com/plentysoftware/little-joey"),
        "reset_settings" => {
            st.k.settings = littlejoey::settings::Settings::default();
            let _ = st.k.save();
            show_settings(win, st, phone);
        }
        "backup_folder" | "choose_folder" => more::pick_backup_folder(win, phone),
        other if more::data_action(win, st, phone, other) => {}
        _ => phone.log(&format!("settings: {id} not here yet")),
    }
}

fn show_bin(win: &JoeyWindow, st: &Ui) {
    let items: Vec<BinItem> =
        st.k.bin()
            .into_iter()
            .map(|(_, r, _)| BinItem {
                title: match r {
                    Record::Entry(e) => littlejoey::view::entry_title(&e).into(),
                    Record::Child(c) => c.name.into(),
                    _ => SharedString::new(),
                },
                line: SharedString::new(),
            })
            .collect();
    win.set_bin_title(w("plenty_bin").into());
    win.set_bin_items(model(items));
    win.set_screen(6);
}

/// Join Plenty Connect: Plenty Core's one flow over everything (Plenty Core 0.33.0).
pub(crate) fn open_join(win: &JoeyWindow, phone: &dyn AppPhone) {
    if let Some(host) = phone.join_host() {
        join_open(win, host);
    }
}

/// Opened with a join link (`plentyconnect://join?…`): Join Plenty Connect opens with the link in its box. Each link
/// once.
fn join_link_opened(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(link) = phone.join_link_opened() else {
        return;
    };
    if st.join_link_seen == link || plenty_sync::link::JoinLink::read(&link).is_none() {
        return;
    }
    st.join_link_seen = link.clone();
    open_join(win, phone);
    plenty_join_with(|f| f.typed(&link));
    plenty_join_show(win);
}

/// Help: Little Joey's own questions, then the family's.
fn open_help(win: &JoeyWindow) {
    let own: Vec<(String, String)> = (1..=5)
        .map(|i| (w(&format!("lj_help_q{i}")), w(&format!("lj_help_a{i}"))))
        .collect();
    let items: Vec<HelpItem> = plenty_ui::help::items(&own)
        .into_iter()
        .map(|(q, a)| HelpItem {
            question: q.into(),
            answer: a.into(),
        })
        .collect();
    win.set_help_items(model(items));
    win.set_screen(10);
}

/// Android's version from its API level ("16" for 36), for Send feedback's details.
pub(crate) fn android_version(sdk: i32) -> String {
    match sdk {
        36 => "16",
        35 => "15",
        34 => "14",
        33 => "13",
        31 | 32 => "12",
        30 => "11",
        29 => "10",
        28 => "9",
        26 | 27 => "8",
        _ => "?",
    }
    .into()
}

/// What Send feedback's tick box adds.
fn feedback_details(phone: &dyn AppPhone) -> String {
    let (android, sdk, phone_name) = phone.about_phone();
    plenty_ui::feedback::details(
        &w("app_name"),
        Some(littlejoey_logic::VERSION),
        None,
        &android,
        sdk,
        "",
        &phone_name,
    )
}

fn step1_words(win: &JoeyWindow) {
    win.set_s1_step(fill("lj_step_of", &["1"]).into());
    win.set_s1_title(w("lj_step1_title").into());
    win.set_s1_kinds(strings(vec![w("lj_bubs_here"), w("lj_on_the_way")]));
    win.set_s1_name_label(w("lj_name").into());
    win.set_s1_born_label(w("lj_born").into());
    win.set_s1_born_hint(w("lj_pick_day").into());
    win.set_s1_due_label(w("lj_due_date").into());
    win.set_s1_fed_label(w("lj_how_fed").into());
    win.set_s1_feds(strings(vec![
        w("lj_fed_breast"),
        w("lj_fed_bottle"),
        w("lj_fed_both"),
    ]));
    win.set_s1_fed_note(w("lj_fed_note").into());
    win.set_s1_twin(w("lj_add_twin").into());
    win.set_s1_next(w("lj_next").into());
}

fn step2_words(win: &JoeyWindow) {
    win.set_s2_step(fill("lj_step_of", &["2"]).into());
    win.set_s2_title(w("lj_step2_title").into());
    win.set_s2_line(w("lj_step2_line").into());
    win.set_s2_choices(model(vec![
        StatCard {
            title: w("lj_share_none").into(),
            big: SharedString::new(),
            line: w("lj_share_none_line").into(),
        },
        StatCard {
            title: w("lj_share_device").into(),
            big: SharedString::new(),
            line: w("lj_share_device_line").into(),
        },
        StatCard {
            title: w("lj_share_connect").into(),
            big: SharedString::new(),
            line: w("lj_share_connect_line").into(),
        },
    ]));
    win.set_s2_note(w("lj_step2_note").into());
    win.set_s2_start(w("lj_start_using").into());
}

/// A date typed on step 1 ("2027-03-01"), as the start of that day here, or now for "today" left empty.
fn typed_date(text: &str, phone: &dyn AppPhone) -> Option<i64> {
    let t = text.trim();
    if t.is_empty() {
        return Some(phone.now());
    }
    let d: jiff::civil::Date = t.parse().ok()?;
    Some(littlejoey::time::at_minute(d, 12 * 60, &tz(phone)))
}

fn s1_done(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let on_the_way = win.get_s1_kind() == 1;
    let fed = match win.get_s1_fed() {
        0 => Fed::Breast,
        1 => Fed::Bottle,
        _ => Fed::Both,
    };
    let (born, due) = if on_the_way {
        let due = win.get_s1_due().trim().to_string();
        if due.parse::<jiff::civil::Date>().is_err() {
            win.set_s1_problem(w("lj_due_date").into());
            return;
        }
        (None, Some(due))
    } else {
        match typed_date(&win.get_s1_born(), phone) {
            Some(b) => (Some(b), None),
            None => {
                win.set_s1_problem(w("lj_born").into());
                return;
            }
        }
    };
    win.set_s1_problem(SharedString::new());
    let pre = prefix(phone);
    let name = win.get_s1_name().to_string();
    let _ = act::add_child(
        &mut st.k,
        phone,
        &pre,
        &name,
        on_the_way,
        born,
        due.clone(),
        fed,
    );
    if st.twins {
        let name2 = win.get_s1_name2().to_string();
        let _ = act::add_child(&mut st.k, phone, &pre, &name2, on_the_way, born, due, fed);
    }
    if st.k.state.welcomed {
        win.set_screen(1);
        show_settings(win, st, phone);
    } else {
        step2_words(win);
        win.set_screen(4);
    }
}

fn s2_done(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    act::welcomed(&mut st.k);
    win.set_screen(0);
    win.set_tab(0);
    refresh(win, st, phone);
    match win.get_s2_chosen() {
        1 => {
            st.nav = Nav::default();
            st.nav.open(plenty_ui::settings::PHONE);
            win.set_screen(1);
            show_settings(win, st, phone);
        }
        // Plenty Connect: its page, with Join Plenty Connect (Plenty Core's one flow) on top (the choice alone
        // joined nothing)
        2 => {
            st.nav = Nav::default();
            st.nav.open(plenty_ui::settings::ids::CONNECT);
            win.set_screen(1);
            show_settings(win, st, phone);
            open_join(win, phone);
        }
        _ => {}
    }
}

/// Joined through Plenty Core's flow: who's on the server, the live channel and a first sync, then on to where the
/// person was.
pub(crate) fn joined_now(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if let Some(client) = phone.client() {
        // who's on the server, so a child can be shared with them
        let _ = client.hello();
    }
    phone.start_live();
    phone.every(jobs::SYNC, 15);
    phone.run_job(jobs::SYNC, true);
    if !st.k.state.welcomed {
        act::welcomed(&mut st.k);
        win.set_screen(0);
    }
    if win.get_screen() == 1 {
        show_settings(win, st, phone);
    } else {
        refresh(win, st, phone);
    }
}

/// Starts the app on `win`.
pub fn run(win: &JoeyWindow, phone: Rc<dyn AppPhone>) {
    let dir = phone
        .data_dir()
        .unwrap_or_else(|| std::env::temp_dir().join("littlejoey"));
    let Ok(k) = Kept::open(&dir) else {
        phone.log("start: the store couldn't open");
        return;
    };
    let shared = Shared::from_prefs(&k.state.shared);
    // the privacy round and the lock screen's words at the start (Plenty Core 0.33.0)
    let _ = phone.privacy_apply(&shared);
    phone.lock_screen(&k.settings.lock_screen());
    let st: St = Rc::new(RefCell::new(Ui {
        k,
        nav: Nav::default(),
        shared,
        undo: None,
        already: None,
        ft: String::new(),
        entry: String::new(),
        night_manual: None,
        twins: false,
        more: more::More::default(),
        join_link_seen: String::new(),
    }));
    words(win);
    win.set_tabs(tabs());
    {
        let mut s = st.borrow_mut();
        littlejoey_logic::notes::refresh(&mut s.k, phone.as_ref());
        phone.secure_screen(s.shared.hide_screens);
        if s.k.state.welcomed {
            win.set_screen(0);
        } else {
            win.set_screen(2);
        }
        refresh(win, &s, phone.as_ref());
    }
    if joined(phone.as_ref()).is_some() {
        phone.every(jobs::SYNC, 15);
        phone.run_job(jobs::SYNC, true);
    }
    wire(win, &st, &phone);
    STATE.with(|s| *s.borrow_mut() = Some((st.clone(), phone.clone())));
    WINDOW.with(|w| *w.borrow_mut() = Some(win.as_weak()));
    {
        let weak = win.as_weak();
        wire_colour(win, move |key, colour| {
            let Some(win) = weak.upgrade() else { return };
            with_state(|s, phone| {
                s.shared.set(key, &Value::Int(i64::from(colour)));
                s.keep_prefs(None);
                apply_look(&win, s, phone);
                show_settings(&win, s, phone);
            });
        });
    }
    {
        let (st_get, st_put, w2, p2) = (st.clone(), st.clone(), win.as_weak(), phone.clone());
        wire_lock(
            win,
            move || st_get.try_borrow().map(|s| s.lock()).unwrap_or_default(),
            move |lock, outcome| {
                let Ok(mut s) = st_put.try_borrow_mut() else {
                    return;
                };
                s.keep_prefs(Some(&lock));
                if let Some(win) = w2.upgrade() {
                    if let Some(plenty_ui::lock::Outcome::On(said)) = outcome {
                        win.set_message(said.as_str().into());
                    }
                    if win.get_screen() == 1 {
                        show_settings(&win, &s, p2.as_ref());
                    }
                }
            },
            {
                let p3 = phone.clone();
                move |then| p3.ask_fingerprint(then)
            },
        );
    }
    phone.set_shortcuts();
    {
        let mut s = st.borrow_mut();
        let lock = s.lock();
        if lock.locks(phone.now()) {
            open_lock(win, plenty_ui::lock::Purpose::Open, &lock);
        }
        if let Some(place) = phone.opened_at() {
            more::opened(win, &mut s, phone.as_ref(), &place);
        }
        more::listen_default(&s, phone.as_ref());
        join_link_opened(win, &mut s, phone.as_ref());
    }
    // the faces tick each second while the app is open
    let timer = slint::Timer::default();
    {
        let (weak, st, phone) = (win.as_weak(), st.clone(), phone.clone());
        timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_secs(1),
            move || {
                let (Some(win), Ok(mut s)) = (weak.upgrade(), st.try_borrow_mut()) else {
                    return;
                };
                more::nfc_tick(&win, &mut s, phone.as_ref());
                // the first timer's notification, once notifications are allowed (asked as it started)
                let ok = phone.notifications_allowed();
                if ok && !NOTIFY_OK.swap(true, std::sync::atomic::Ordering::Relaxed) {
                    littlejoey_logic::notes::refresh(&mut s.k, phone.as_ref());
                } else if !ok {
                    NOTIFY_OK.store(false, std::sync::atomic::Ordering::Relaxed);
                }
                if let Some(place) = phone.opened_at() {
                    more::opened(&win, &mut s, phone.as_ref(), &place);
                }
                join_link_opened(&win, &mut s, phone.as_ref());
                if win.get_screen() == 0 && win.get_tab() == 0 {
                    if phone.now() / 1000 % 30 == 0 {
                        apply_look(&win, &s, phone.as_ref());
                    }
                    show_today(&win, &s, phone.as_ref());
                } else if win.get_screen() == 5 {
                    show_feed_timer(&win, &s, phone.as_ref());
                }
            },
        );
    }
    std::mem::forget(timer);
}

fn words(win: &JoeyWindow) {
    let fo = plenty_ui::first_open::one_screen_join(&w("app_name"), &w("lj_promise"));
    win.set_fo_title(fo.title.into());
    win.set_fo_body(fo.body.into());
    win.set_fo_main(w("lj_start_fresh").into());
    win.set_fo_second(w("lj_bring_in_backup").into());
    win.set_fo_third(w("lj_join_connect").into());
    win.set_fo_link(w("lj_privacy_link").into());
    win.set_side_empty(w("lj_side_empty").into());
    win.set_timeline_title(w("lj_tab_timeline").into());
    win.set_search_hint(w("lj_timeline_search").into());
    win.set_nothing_yet(w("lj_nothing_yet").into());
    win.set_trends_title(w("lj_tab_trends").into());
    win.set_ranges(strings(vec![
        w("lj_days_7"),
        w("lj_days_30"),
        w("lj_since_birth"),
    ]));
    win.set_more_title(w("lj_tab_more").into());
    win.set_bubs_here(w("lj_bubs_here_button").into());
    win.set_bubs_here_line(w("lj_tap_when_born").into());
    win.set_w_pause(w("lj_pause").into());
    win.set_w_carry_on(w("lj_carry_on").into());
    win.set_w_switch(w("lj_switch").into());
    win.set_w_save(w("lj_save").into());
    win.set_w_delete(w("lj_delete").into());
    win.set_w_change(w("lj_change").into());
    win.set_w_pick_day(w("lj_pick_day").into());
    win.set_w_add(w("lj_log_else").into());
    win.set_w_add_photo(w("lj_pick_photo").into());
    win.set_w_photo_added(w("lj_photo_added").into());
    win.set_w_earlier(w("lj_time_earlier").into());
    win.set_w_later(w("lj_time_later").into());
    // Plenty Core's own words for the bin, with its days filled in
    let bin = plenty_ui::bin::words();
    win.set_bin_explain(bin.explain.into());
    win.set_bin_nothing(bin.nothing.into());
    win.set_bin_empty_label(bin.empty.into());
    win.set_bin_restore(bin.restore.into());
    step1_words(win);
}

/// Need a hand?: to the other parents (or whoever is on).
fn need_a_hand(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some((me, name)) = joined(phone) else {
        say(win, &fill("lj_hand_sent_later", &[&w("lj_someone")]), false);
        return;
    };
    let others: Vec<String> = phone
        .client()
        .map(|c| {
            c.people()
                .into_iter()
                .map(|(id, _)| id)
                .filter(|id| *id != me)
                .collect()
        })
        .unwrap_or_default();
    let to = littlejoey::nudge::note_goes_to(&others, &me, None, false);
    let _ = sync::need_a_hand(&mut st.k, phone, &prefix(phone), &me, &name, to);
    say(win, &fill("lj_hand_sent", &[&w("lj_family")]), false);
}

fn wire(win: &JoeyWindow, st: &St, phone: &Rc<dyn AppPhone>) {
    macro_rules! on {
        ($name:ident, |$w:ident, $s:ident, $p:ident $(, $a:ident : $t:ty)*| $body:block) => {{
            let (weak, st, phone) = (win.as_weak(), st.clone(), phone.clone());
            win.$name(move |$($a: $t),*| {
                let Some($w) = weak.upgrade() else { return Default::default() };
                let Ok(mut guard) = st.try_borrow_mut() else { return Default::default() };
                let $s: &mut Ui = &mut guard;
                let $p: &dyn AppPhone = phone.as_ref();
                $body
            });
        }};
    }
    on!(on_refresh, |win, st, phone| {
        refresh(&win, st, phone);
    });
    on!(on_tab_chosen, |win, st, phone, i: i32| {
        // a page open beside More closes with its tab
        if win.get_side_open() {
            win.set_side_open(false);
            st.more.pages.clear();
        }
        win.set_tab(i);
        refresh(&win, st, phone);
    });
    on!(on_settings_opened, |win, st, phone| {
        st.nav = Nav::default();
        win.set_screen(1);
        show_settings(&win, st, phone);
    });
    on!(on_child_chosen, |win, st, phone, i: i32| {
        if let Some(c) = st.k.children().get(i.max(0) as usize) {
            st.k.state.child = c.id.clone();
            let _ = st.k.save();
        }
        refresh(&win, st, phone);
    });
    on!(on_tile_tapped, |win, st, phone, key: SharedString| {
        tile_tapped(&win, st, phone, &key);
    });
    on!(on_timer_done, |win, st, phone, id: SharedString| {
        let who = who(st, phone);
        if let Some(eid) = act::timer_done(&mut st.k, phone, &prefix(phone), &id, &who) {
            st.undo = Some(eid);
            say(&win, &w("lj_saved_undo"), true);
        }
        refresh(&win, st, phone);
    });
    on!(on_timer_pause, |win, st, phone, id: SharedString| {
        let device = phone
            .client()
            .and_then(|c| c.device_id())
            .unwrap_or_default();
        act::timer_action(&mut st.k, phone, &id, Action::Toggle, &device);
        refresh(&win, st, phone);
    });
    on!(on_timer_switch, |win, st, phone, id: SharedString| {
        let device = phone
            .client()
            .and_then(|c| c.device_id())
            .unwrap_or_default();
        act::timer_action(&mut st.k, phone, &id, Action::Switch, &device);
        refresh(&win, st, phone);
    });
    on!(on_add_tapped, |win, st, phone| {
        let _ = phone;
        add_tapped(&win, st);
    });
    on!(on_panel_picked, |win, st, phone, key: SharedString| {
        panel_picked(&win, st, phone, &key);
    });
    on!(on_panel_link_tapped, |win, st, phone| {
        let Some(child) = st.k.current_child() else {
            return;
        };
        let now_minute = littlejoey::time::minute_of_day(phone.now(), &tz(phone));
        st.more.pages.clear();
        st.more.from_settings = false;
        more::open_form(&win, st, "nappy", Some(&child.id), now_minute);
    });
    on!(on_bottle_save, |win, st, phone| {
        let Some(child) = st.k.current_child() else {
            return;
        };
        let milk = ["formula", "expressed", "mixed", "donor"]
            .get(win.get_milk().max(0) as usize)
            .copied()
            .unwrap_or("formula");
        let who = who(st, phone);
        if let Some(e) = littlejoey::act::bottle(
            &child.id,
            i64::from(win.get_bottle_ml()),
            milk,
            phone.now(),
            &who,
        ) {
            if let Ok(id) = act::log(&mut st.k, phone, &prefix(phone), e) {
                saved(&win, st, phone, id, &w("lj_saved_undo"));
            }
        }
        refresh(&win, st, phone);
    });
    on!(on_already_answered, |win, st, phone, use_theirs: bool| {
        if let Some(id) = st.already.take() {
            if use_theirs {
                act::undo(&mut st.k, phone, &id);
            }
        }
        refresh(&win, st, phone);
    });
    on!(on_undo, |win, st, phone| {
        if let Some(id) = st.undo.take() {
            act::undo(&mut st.k, phone, &id);
        }
        win.set_message(SharedString::new());
        refresh(&win, st, phone);
    });
    on!(on_searched, |win, st, phone, _t: SharedString| {
        show_timeline(&win, st, phone);
    });
    on!(on_row_tapped, |win, st, phone, id: SharedString| {
        let _ = phone;
        if let Some(Record::Entry(e)) = st.k.record(&id) {
            win.set_entry_title(littlejoey::view::entry_title(&e).into());
            win.set_entry_text(littlejoey::view::entry_detail(&e).into());
            st.entry = id.to_string();
            win.set_dialog(7);
        }
    });
    on!(on_entry_change, |win, st, phone| {
        if let Some(Record::Entry(e)) = st.k.record(&st.entry) {
            let (f, a) = littlejoey::forms::edit_form(&e, &tz(phone));
            more::open_edit_form(&win, st, f, a);
        }
    });
    on!(on_fm_date, |win, st, phone, i: i32| {
        more::form_date(&win, st, phone, i.max(0) as usize);
    });
    on!(on_s1_date, |win, st, phone, which: i32| {
        let _ = st;
        let now = littlejoey::time::date_of(phone.now(), &tz(phone));
        let weak = win.as_weak();
        phone.pick_date(
            (i32::from(now.year()), now.month() as u32, now.day() as u32),
            Box::new(move |got| {
                let Some((y, m, d)) = got else { return };
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = weak.upgrade() {
                        let day = format!("{y:04}-{m:02}-{d:02}");
                        if which == 1 {
                            win.set_s1_due(day.into());
                        } else {
                            win.set_s1_born(day.into());
                        }
                    }
                });
            }),
        );
    });
    on!(on_entry_delete, |win, st, phone| {
        let id = st.entry.clone();
        act::delete(&mut st.k, phone, &id);
        say(&win, &w("lj_moved_to_bin"), false);
        refresh(&win, st, phone);
    });
    on!(on_range_chosen, |win, st, phone, i: i32| {
        win.set_range(i);
        show_trends(&win, st, phone);
    });
    on!(on_more_tapped, |win, st, phone, id: SharedString| {
        st.more.pages = vec![("more".into(), 0)];
        st.more.from_settings = false;
        more::page_tapped(&win, st, phone, &id);
    });
    on!(on_pg_tapped, |win, st, phone, id: SharedString| {
        more::page_tapped(&win, st, phone, &id);
    });
    on!(on_pg_main_tapped, |win, st, phone| {
        more::page_main(&win, st, phone);
    });
    on!(on_pg_chip_chosen, |win, st, phone, i: i32| {
        if let Some(top) = st.more.pages.last_mut() {
            top.1 = i.max(0) as usize;
        }
        more::show_page(&win, st, phone);
    });
    on!(on_page_back, |win, st, phone| {
        more::page_back(&win, st, phone);
        if st.more.pages.len() == 1 && st.more.pages.first().is_some_and(|p| p.0 == "more") {
            st.more.pages.clear();
            st.more.from_settings = false;
            win.set_side_open(false);
            win.set_screen(0);
            win.set_tab(3);
            refresh(&win, st, phone);
        }
    });
    on!(on_fm_text, |win, st, phone, i: i32, t: SharedString| {
        let _ = phone;
        more::form_set(&win, st, i.max(0) as usize, Some(t.to_string()), None);
    });
    on!(on_fm_chip, |win, st, phone, i: i32, j: i32| {
        let _ = phone;
        more::form_set(&win, st, i.max(0) as usize, None, Some(j.max(0) as usize));
    });
    on!(on_fm_switch, |win, st, phone, i: i32, on: bool| {
        let _ = phone;
        let v = if on { "on".to_string() } else { String::new() };
        more::form_set(&win, st, i.max(0) as usize, Some(v), None);
    });
    on!(on_fm_time, |win, st, phone, i: i32, which: i32, by: i32| {
        more::form_time(&win, st, phone, i.max(0) as usize, which, by);
    });
    on!(on_fm_half, |win, st, phone, i: i32, pm: bool| {
        more::form_half(&win, st, phone, i.max(0) as usize, pm);
    });
    on!(on_fm_photo, |win, st, phone, i: i32| {
        let _ = st;
        more::form_photo(&win, phone, i.max(0) as usize);
    });
    on!(on_fm_save, |win, st, phone| {
        more::save_form(&win, st, phone);
    });
    on!(on_form_back, |win, st, phone| {
        more::form_back(&win, st, phone);
    });
    on!(on_qr_closed, |win, st, phone| {
        let _ = (win, st, phone);
        more::code_closed();
    });
    on!(on_asked, |win, st, phone, yes: bool| {
        more::asked(&win, st, phone, yes);
    });
    on!(on_sh_right, |win, st, phone, i: i32, r: i32| {
        let _ = phone;
        more::share_right(&win, st, i.max(0) as usize, r);
    });
    on!(on_sh_done, |win, st, phone| {
        more::share_done(&win, st, phone);
    });
    on!(on_light_moved, |win, st, phone, v: f32| {
        let _ = (win, st);
        phone.brightness(Some(v));
    });
    on!(on_light_off, |win, st, phone| {
        more::light(&win, st, phone, false);
    });
    on!(on_hand_tapped, |win, st, phone| {
        need_a_hand(&win, st, phone);
    });
    on!(on_night_tapped, |win, st, phone| {
        let on_now = win.get_night_label().as_str() == w("lj_night_off_now");
        st.night_manual = Some((!on_now, phone.now()));
        apply_look(&win, st, phone);
    });
    on!(on_ft_side_tapped, |win, st, phone, side: i32| {
        let Some(Record::Timer(t)) = st.k.record(&st.ft) else {
            return;
        };
        let want = if side == 1 { Side::Right } else { Side::Left };
        let device = phone
            .client()
            .and_then(|c| c.device_id())
            .unwrap_or_default();
        let id = st.ft.clone();
        if t.side != Some(want) {
            act::timer_action(&mut st.k, phone, &id, Action::Switch, &device);
        } else {
            act::timer_action(&mut st.k, phone, &id, Action::Toggle, &device);
        }
        show_feed_timer(&win, st, phone);
    });
    on!(on_ft_pause, |win, st, phone| {
        let device = phone
            .client()
            .and_then(|c| c.device_id())
            .unwrap_or_default();
        let id = st.ft.clone();
        act::timer_action(&mut st.k, phone, &id, Action::Toggle, &device);
        show_feed_timer(&win, st, phone);
    });
    on!(on_ft_done, |win, st, phone| {
        let who = who(st, phone);
        let id = st.ft.clone();
        if let Some(eid) = act::timer_done(&mut st.k, phone, &prefix(phone), &id, &who) {
            st.undo = Some(eid);
            say(&win, &w("lj_saved_undo"), true);
        }
        win.set_screen(0);
        refresh(&win, st, phone);
    });
    on!(on_fo_start, |win, st, phone| {
        let _ = (st, phone);
        win.set_s1_from_settings(false);
        step1_words(&win);
        win.set_screen(3);
    });
    on!(on_fo_backup, |win, st, phone| {
        let _ = phone;
        st.nav = Nav::default();
        st.nav.open(ids::YOUR_DATA);
        win.set_screen(1);
        show_settings(&win, st, phone);
    });
    on!(on_fo_join, |win, st, phone| {
        let _ = st;
        open_join(&win, phone);
    });
    on!(on_fo_privacy, |win, st, phone| {
        let _ = st;
        let _ = win;
        phone.open_link("https://apps.plentysoftware.org/privacy/");
    });
    on!(on_s1_twin_tapped, |win, st, phone| {
        let _ = phone;
        st.twins = true;
        win.set_s1_twins(true);
    });
    on!(on_s1_done, |win, st, phone| {
        s1_done(&win, st, phone);
    });
    on!(on_s2_done, |win, st, phone| {
        s2_done(&win, st, phone);
    });
    on!(on_help_web, |win, st, phone| {
        settings_action(&win, st, phone, "help_web");
    });
    on!(on_fb_sent, |win,
                     st,
                     phone,
                     email: bool,
                     message: SharedString,
                     add: bool| {
        let _ = st;
        let form = plenty_ui::feedback::Form::new(&pages::app(), &feedback_details(phone));
        let link = if email {
            form.email(&message, add)
        } else {
            form.github(&message, add)
        };
        match link {
            Some(l) => phone.open_link(&l),
            None => say(&win, &w("plenty_core_feedback_empty"), false),
        }
    });
    on!(on_settings_back, |win, st, phone| {
        if st.nav.back() {
            show_settings(&win, st, phone);
        } else {
            win.set_screen(if st.k.state.welcomed { 0 } else { 2 });
            refresh(&win, st, phone);
        }
    });
    on!(
        on_settings_searched,
        |win, st, phone, text: SharedString| {
            st.nav.query = text.to_string();
            show_settings(&win, st, phone);
        }
    );
    on!(on_settings_tapped, |win, st, phone, s: i32, r: i32| {
        settings_tapped(&win, st, phone, s.max(0) as usize, r.max(0) as usize);
    });
    on!(
        on_settings_toggled,
        |win, st, phone, s: i32, r: i32, _on: bool| {
            settings_tapped(&win, st, phone, s.max(0) as usize, r.max(0) as usize);
        }
    );
    on!(on_chose, |win, st, phone, i: i32| {
        let pick = (i >= 0).then_some(i as usize);
        if let Some((key, v)) = st.nav.chose(pick) {
            set_value(&win, st, phone, &key, &v);
        }
    });
    on!(on_bin_restored, |win, st, phone, i: i32| {
        if let Some((id, _, _)) = st.k.bin().get(i.max(0) as usize).cloned() {
            act::put_back(&mut st.k, phone, &id);
        }
        show_bin(&win, st);
    });
    on!(on_bin_empty, |win, st, phone| {
        let _ = st.k.store.empty_bin(phone.now(), true);
        show_bin(&win, st);
    });
    on!(on_bubs_here_tapped, |win, st, phone| {
        if let Some(c) = st.k.current_child() {
            let _ = act::bub_here(&mut st.k, phone, &c.id, "", phone.now());
        }
        refresh(&win, st, phone);
    });
}

/// Now, in ms since 1970.
pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}
