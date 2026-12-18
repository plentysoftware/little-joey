//! More's hubs and pages, the short forms, who looks after a child (log only), the feeding light, babysitter mode,
//! Your data (backup, CSV, Baby Buddy, the nurse or GP PDF), NFC stickers and Make it yours' Colour ideas.

use std::collections::HashMap;

use littlejoey::forms::FieldKind;
use littlejoey::model::{Child, Record};
use littlejoey_logic::phone::jobs;
use littlejoey_logic::{act, data, fill, w};
use plenty_ui::settings::{Page, Row, Section, Value};
use slint::{ComponentHandle, SharedString};

use crate::{
    model, prefix, strings, AppPhone, FormField, JoeyWindow, PageItem, SharePerson, SharePlace, Ui,
};

/// What the extra screens keep while the app is open.
#[derive(Default)]
pub struct More {
    /// The pages opened, newest last, each with its chip.
    pub pages: Vec<(String, usize)>,
    /// The form open, its answers, and whether anything was typed.
    pub form: Option<littlejoey::forms::Form>,
    pub answers: HashMap<String, String>,
    pub edited: bool,
    /// What the question dialog is for.
    pub asking: String,
    /// The share sheet: the child, and each person's level.
    pub sharing: String,
    pub rights: Vec<(String, String, i32)>,
    /// Babysitter mode is on.
    pub babysitter: bool,
    /// Waiting for an NFC sticker to write.
    pub nfc_waiting: bool,
    /// The pages were opened from Settings (a child's page from Settings › Children): closing the last one goes back
    /// there, not to the tabs.
    pub from_settings: bool,
}

fn me(st: &mut Ui, phone: &dyn AppPhone) -> String {
    crate::joined(phone).map(|(id, _)| id).unwrap_or_else(|| {
        if st.k.state.me.is_empty() {
            let _ = act::who(&mut st.k, phone, None, "");
        }
        st.k.state.me.clone()
    })
}

fn people(st: &Ui, phone: &dyn AppPhone) -> Vec<(String, String)> {
    let joined = phone.client().is_some_and(|c| c.is_joined());
    let mut v = phone.client().map(|c| c.people()).unwrap_or_default();
    // on this phone alone, just the one person; joined, only who the server says
    if v.is_empty() && !joined {
        v.push((st.k.state.me.clone(), st.k.state.my_name.clone()));
    }
    v
}

/// The page on top, drawn again.
pub fn show_page(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some((id, chip)) = st.more.pages.last().cloned() else {
        if std::mem::take(&mut st.more.from_settings) {
            win.set_screen(1);
            crate::show_settings(win, st, phone);
            return;
        }
        win.set_screen(0);
        crate::refresh(win, st, phone);
        return;
    };
    // beside More (More's tab, wide): More itself is the list on the left, so back to it closes the page beside
    let beside = win.get_list_wide()
        && !st.more.from_settings
        && st.more.pages.first().is_some_and(|p| p.0 == "more")
        && ((win.get_screen() == 0 && win.get_tab() == 3) || win.get_side_open());
    if beside && id == "more" {
        st.more.pages.clear();
        win.set_side_open(false);
        win.set_screen(0);
        win.set_tab(3);
        crate::refresh(win, st, phone);
        return;
    }
    let Some(child) = st.k.current_child() else {
        return;
    };
    let me = me(st, phone);
    let children = st.k.children();
    let entries = st.k.entries();
    let records = st.k.records();
    let shares = act::shares(&st.k, &me);
    let ppl = people(st, phone);
    let zone = littlejoey_logic::phone::tz(phone);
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
    let p = if id == "more" {
        littlejoey::pages::Page {
            id: "more".into(),
            title: w("lj_tab_more"),
            items: littlejoey::pages::more(&book, &child),
            ..Default::default()
        }
    } else {
        let which = id.strip_prefix("child:").map(|_| "child").unwrap_or(&id);
        let c = id
            .strip_prefix("child:")
            .and_then(|cid| children.iter().find(|c| c.id == cid))
            .cloned()
            .unwrap_or(child);
        littlejoey::pages::page(&book, which, &c, chip)
    };
    win.set_pg_title(p.title.into());
    win.set_pg_subtitle(p.subtitle.into());
    win.set_pg_chips(strings(p.chips));
    win.set_pg_chip(p.chip as i32);
    win.set_pg_items(model(
        p.items
            .into_iter()
            .map(|i| PageItem {
                kind: i.kind.code(),
                id: i.id.into(),
                title: i.title.into(),
                line: i.line.into(),
                value: i.value.into(),
            })
            .collect(),
    ));
    win.set_pg_main(
        p.main
            .as_ref()
            .map(|(_, l)| l.clone())
            .unwrap_or_default()
            .into(),
    );
    st.more.babysitter = id == "babysitter";
    // on a tablet or sideways a page opened from More shows beside it (Plenty Core 0.33.0's two columns)
    if beside {
        win.set_side_open(true);
        win.set_screen(0);
    } else {
        win.set_side_open(false);
        win.set_screen(7);
    }
}

/// Opens a page on top.
pub fn open_page(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    st.more.pages.push((id.to_string(), 0));
    show_page(win, st, phone);
}

/// Back a page (babysitter mode asks first).
pub fn page_back(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if st.more.babysitter {
        ask(
            win,
            st,
            "leave",
            &w("lj_babysitter"),
            &w("lj_sure_leave"),
            &w("lj_leave_babysitter"),
            false,
        );
        return;
    }
    st.more.pages.pop();
    show_page(win, st, phone);
}

/// The pinned main button.
pub fn page_main(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some((id, chip)) = st.more.pages.last().cloned() else {
        return;
    };
    let Some(child) = st.k.current_child() else {
        return;
    };
    let me = me(st, phone);
    let children = st.k.children();
    let entries = st.k.entries();
    let records = st.k.records();
    let shares = act::shares(&st.k, &me);
    let ppl = people(st, phone);
    let zone = littlejoey_logic::phone::tz(phone);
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
    let which = id.strip_prefix("child:").map(|_| "child").unwrap_or(&id);
    if let Some((what, _)) = littlejoey::pages::page(&book, which, &child, chip).main {
        page_tapped(win, st, phone, &what);
    }
}

fn ask(
    win: &JoeyWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    text: &str,
    yes: &str,
    danger: bool,
) {
    st.more.asking = what.to_string();
    win.set_ask_title(title.into());
    win.set_ask_text(text.into());
    win.set_ask_yes(yes.into());
    win.set_ask_no(w("cancel").into());
    win.set_ask_danger(danger);
    win.set_dialog(9);
}

/// The question's answer.
pub fn asked(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone, yes: bool) {
    let what = std::mem::take(&mut st.more.asking);
    if what == "pair" {
        pair_answered(yes);
        return;
    }
    match (what.as_str(), yes) {
        ("leave", true) => {
            st.more.babysitter = false;
            st.more.pages.pop();
            show_page(win, st, phone);
        }
        (d, true) if d == "leave_one" || d == "leave_all" => leave(win, phone, d == "leave_all"),
        ("form", true) => save_form(win, st, phone),
        ("form", false) => {
            st.more.form = None;
            show_page_or_tabs(win, st, phone);
        }
        (d, true) if d.starts_with("delete_child:") => {
            let id = d.trim_start_matches("delete_child:").to_string();
            act::delete(&mut st.k, phone, &id);
            st.more.pages.clear();
            win.set_side_open(false);
            win.set_screen(0);
            crate::refresh(win, st, phone);
        }
        _ => {}
    }
}

fn show_page_or_tabs(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if st.more.pages.is_empty() {
        win.set_screen(0);
        crate::refresh(win, st, phone);
    } else {
        show_page(win, st, phone);
    }
}

/// A tap on a page's item.
pub fn page_tapped(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let top = st
        .more
        .pages
        .last()
        .map(|(p, _)| p.clone())
        .unwrap_or_default();
    if let Some(p) = id.strip_prefix("page:") {
        open_page(win, st, phone, p);
    } else if let Some(f) = id.strip_prefix("form:") {
        let now_minute =
            littlejoey::time::minute_of_day(phone.now(), &littlejoey_logic::phone::tz(phone));
        open_form(win, st, f, top.strip_prefix("child:"), now_minute);
    } else if let Some(t) = id.strip_prefix("tile:") {
        crate::tile_tapped(win, st, phone, t);
    } else if let Some(b) = id.strip_prefix("use:") {
        act::stash_bag(&mut st.k, phone, b, false);
        show_page(win, st, phone);
    } else if let Some(b) = id.strip_prefix("thaw:") {
        act::stash_bag(&mut st.k, phone, b, true);
        show_page(win, st, phone);
    } else if let Some(c) = id.strip_prefix("both:") {
        let who = crate::who(st, phone);
        let _ = act::start_timer(
            &mut st.k,
            phone,
            &prefix(phone),
            c,
            littlejoey::model::TimerType::Breast,
            None,
            &who,
        );
        crate::say(win, &w("lj_saved_undo"), false);
    } else {
        if let Some(k) = id.strip_prefix("noise:") {
            if k == "stop" {
                phone.play_noise(None);
            } else {
                phone.play_noise(Some(k));
                let name = littlejoey::noise::Kind::all()
                    .iter()
                    .find(|(x, _)| *x == k)
                    .map(|(_, wd)| w(wd))
                    .unwrap_or_default();
                crate::say(win, &fill("lj_noise_playing", &[&name]), false);
            }
            return;
        }
        if let Some(c) = id.strip_prefix("check:") {
            act::bedtime(&mut st.k, phone, c.parse().ok());
            show_page(win, st, phone);
            return;
        }
        match id {
            "hand" => crate::need_a_hand(win, st, phone),
            "swap" => {
                act::swap_tonight(&mut st.k, phone);
                show_page(win, st, phone);
            }
            "share" => {
                let child = top
                    .strip_prefix("child:")
                    .map(str::to_string)
                    .or_else(|| st.k.current_child().map(|c| c.id));
                if let Some(c) = child {
                    open_share(win, st, phone, &c);
                }
            }
            "call" => phone.open_link("tel:1800022222"),
            "book" => {
                if let Some(c) = st.k.current_child() {
                    match data::baby_book(&st.k, phone, &c) {
                        Ok(pdf) => {
                            let name = format!(
                                "{}-baby-book.pdf",
                                c.name.to_lowercase().replace(' ', "-")
                            );
                            let _ = phone.share_files(&[(name, "application/pdf".into(), pdf)]);
                        }
                        Err(e) => crate::say(win, &e, false),
                    }
                }
            }
            "card" => {
                let weak = win.as_weak();
                phone.pick_photo(Box::new(move |got| {
                    let _ = slint::invoke_from_event_loop(move || {
                        let (Some(win), Some(bytes)) = (weak.upgrade(), got) else {
                            return;
                        };
                        crate::with_state(|st, phone| {
                            let Some(c) = st.k.current_child() else {
                                return;
                            };
                            let made = data::keep_photo(&st.k, bytes)
                                .and_then(|h| data::monthly_card(&st.k, phone, &c, &h));
                            match made {
                                Ok(pdf) => {
                                    let _ = phone.share_files(&[(
                                        "monthly-card.pdf".into(),
                                        "application/pdf".into(),
                                        pdf,
                                    )]);
                                }
                                Err(e) => crate::say(&win, &e, false),
                            }
                        });
                    });
                }));
            }
            "light" => light(win, st, phone, true),
            "report" => report(win, st, phone),
            "leave" => page_back(win, st, phone),
            "delete_child" => {
                if let Some(c) = top
                    .strip_prefix("child:")
                    .and_then(|cid| st.k.children().into_iter().find(|c| c.id == cid))
                {
                    let text = fill("lj_sure_delete_child", &[&c.name]);
                    ask(
                        win,
                        st,
                        &format!("delete_child:{}", c.id),
                        &w("lj_delete_child"),
                        &text,
                        &w("lj_delete"),
                        true,
                    );
                }
            }
            _ => {
                if let Some(e) = id.strip_prefix("entry:") {
                    if let Some(Record::Entry(x)) = st.k.record(e) {
                        win.set_entry_title(littlejoey::view::entry_title(&x).into());
                        win.set_entry_text(littlejoey::view::entry_detail(&x).into());
                        st.entry = e.to_string();
                        win.set_dialog(7);
                    }
                }
            }
        }
    }
}

/// Opens form `id` (for the child shown, or `child`).
pub fn open_form(win: &JoeyWindow, st: &mut Ui, id: &str, child: Option<&str>, now_minute: i32) {
    let c = child
        .and_then(|cid| st.k.children().into_iter().find(|c| c.id == cid))
        .or_else(|| st.k.current_child());
    let f = littlejoey::forms::form(id, c.as_ref());
    st.more.answers = f
        .fields
        .iter()
        .filter(|x| !x.key.is_empty())
        .map(|x| (x.key.clone(), x.value.clone()))
        .collect();
    for x in f
        .fields
        .iter()
        .filter(|x| x.kind == FieldKind::Time && x.value.is_empty())
    {
        st.more.answers.insert(
            x.key.clone(),
            littlejoey::forms::step_time("", now_minute, 0, 0),
        );
    }
    if let Some(c) = &c {
        st.more.answers.insert("child".into(), c.id.clone());
    }
    st.more.edited = false;
    st.more.form = Some(f);
    win.set_fm_problem(SharedString::new());
    show_form(win, st);
    win.set_screen(8);
}

pub(crate) fn show_form(win: &JoeyWindow, st: &Ui) {
    let Some(f) = &st.more.form else { return };
    win.set_fm_title(f.title.clone().into());
    win.set_fm_fields(model(
        f.fields
            .iter()
            .map(|x| {
                let value = st.more.answers.get(&x.key).cloned().unwrap_or_default();
                let m = littlejoey::forms::minutes(&value).unwrap_or(0);
                let h12 = match m / 60 {
                    0 => 12,
                    h if h > 12 => h - 12,
                    h => h,
                };
                // a day shows as words ("Tue 1 Dec 2026"); the answer stays YYYY-MM-DD
                let value = if x.kind == FieldKind::Date {
                    value
                        .parse::<jiff::civil::Date>()
                        .map(|d| d.strftime("%a %-d %b %Y").to_string())
                        .unwrap_or(value)
                } else {
                    value
                };
                FormField {
                    kind: x.kind.code(),
                    key: x.key.clone().into(),
                    label: x.label.clone().into(),
                    hint: x.hint.clone().into(),
                    options: strings(x.options.iter().map(|(_, l)| l.clone()).collect()),
                    chosen: x
                        .options
                        .iter()
                        .position(|(v, _)| *v == value)
                        .map(|i| i as i32)
                        .unwrap_or(-1),
                    hour: h12.to_string().into(),
                    minute: format!("{:02}", m % 60).into(),
                    pm: m >= 720,
                    words: littlejoey::time::clock_of(m, false).into(),
                    value: value.into(),
                }
            })
            .collect(),
    ));
}

/// A field changed.
pub fn form_set(
    win: &JoeyWindow,
    st: &mut Ui,
    i: usize,
    value: Option<String>,
    chip: Option<usize>,
) {
    let Some(f) = st.more.form.clone() else {
        return;
    };
    let Some(field) = f.fields.get(i) else { return };
    let v = match (field.kind, value, chip) {
        (FieldKind::Choice, _, Some(j)) => field
            .options
            .get(j)
            .map(|(v, _)| v.clone())
            .unwrap_or_default(),
        (_, Some(v), _) => v,
        _ => return,
    };
    st.more.answers.insert(field.key.clone(), v);
    st.more.edited = true;
    if field.kind != FieldKind::Text && field.kind != FieldKind::Number {
        show_form(win, st);
    }
}

/// Save.
pub fn save_form(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(f) = st.more.form.clone() else {
        return;
    };
    let cid = st.more.answers.get("child").cloned().unwrap_or_default();
    let Some(child) =
        st.k.children()
            .into_iter()
            .find(|c| c.id == cid)
            .or_else(|| st.k.current_child())
    else {
        return;
    };
    let mut answers = st.more.answers.clone();
    // something already logged, changed: the same entry with its new day, time, amounts and note
    if f.id == "edit" {
        let id = st.entry.clone();
        let Some(Record::Entry(mut e)) = st.k.record(&id) else {
            st.more.form = None;
            show_page_or_tabs(win, st, phone);
            return;
        };
        let zone = littlejoey_logic::phone::tz(phone);
        match littlejoey::forms::apply_edit(&mut e, &answers, phone.now(), &zone) {
            Ok(()) => {
                if st.k.put(&id, &Record::Entry(e), phone.now()).is_ok() {
                    phone.run_job(jobs::SYNC, true);
                }
                st.more.form = None;
                crate::say(win, &w("lj_changed"), false);
                show_page_or_tabs(win, st, phone);
            }
            Err(problem) => win.set_fm_problem(problem.into()),
        }
        return;
    }
    if f.id == "nightplan" {
        let me = me(st, phone);
        if let Some((other, _)) = people(st, phone).into_iter().find(|(p, _)| *p != me) {
            answers.insert("other".into(), other);
        }
    }
    let who = crate::who(st, phone);
    match act::save_form(
        &mut st.k,
        phone,
        &prefix(phone),
        &f.id,
        &answers,
        &child,
        &who,
    ) {
        Ok(id) => {
            st.more.form = None;
            st.undo = id;
            crate::say(win, &w("lj_saved_undo"), st.undo.is_some());
            show_page_or_tabs(win, st, phone);
        }
        Err(problem) => win.set_fm_problem(problem.into()),
    }
}

/// Back from a form: "Save your changes?" when something was typed.
pub fn form_back(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if st.more.edited {
        ask(
            win,
            st,
            "form",
            &w("lj_save_changes_q"),
            "",
            &w("lj_save"),
            false,
        );
        win.set_ask_no(w("lj_dont_save").into());
    } else {
        st.more.form = None;
        show_page_or_tabs(win, st, phone);
    }
}

/// Who looks after a child: the share sheet, with log only.
pub fn open_share(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone, child: &str) {
    let me = me(st, phone);
    let share = act::shares(&st.k, &me)
        .into_iter()
        .find(|(c, _, _)| c == child);
    let (owner, share) = share
        .map(|(_, o, s)| (o, s))
        .unwrap_or((me.clone(), "private".into()));
    st.more.sharing = child.to_string();
    st.more.rights = people(st, phone)
        .into_iter()
        .filter(|(p, _)| *p != owner && *p != me)
        .map(|(p, n)| {
            let r = match littlejoey::access::level(&owner, &p, Some(&share)) {
                littlejoey::access::Level::Log => 3,
                littlejoey::access::Level::Edit | littlejoey::access::Level::Owner => 2,
                littlejoey::access::Level::View => 1,
                littlejoey::access::Level::None => 0,
            };
            (p, n, r)
        })
        .collect();
    let name =
        st.k.children()
            .into_iter()
            .find(|c| c.id == child)
            .map(|c| c.name)
            .unwrap_or_default();
    win.set_sh_title(fill("lj_share_title", &[&name]).into());
    win.set_sh_places(model(Vec::<SharePlace>::new()));
    win.set_sh_info(w("lj_share_info").into());
    // Nobody else to pick: say how a carer gets here, not a blank sheet.
    let joined = phone.client().is_some_and(|c| c.is_joined());
    win.set_sh_note(if st.more.rights.is_empty() {
        let key = if joined {
            "lj_share_nobody_joined"
        } else {
            "lj_share_nobody"
        };
        fill(key, &[&name]).into()
    } else {
        SharedString::new()
    });
    win.set_sh_off(w("lj_chip_none").into());
    win.set_sh_view(w("lj_chip_view").into());
    win.set_sh_edit(w("lj_chip_edit").into());
    win.set_sh_log(w("lj_chip_log").into());
    show_share(win, st);
    win.set_dialog(10);
}

fn show_share(win: &JoeyWindow, st: &Ui) {
    win.set_sh_people(model(
        st.more
            .rights
            .iter()
            .map(|(_, n, r)| SharePerson {
                name: n.clone().into(),
                sub: SharedString::new(),
                right: *r,
                allow_off: true,
            })
            .collect(),
    ));
}

/// A person's level picked.
pub fn share_right(win: &JoeyWindow, st: &mut Ui, i: usize, r: i32) {
    if let Some(x) = st.more.rights.get_mut(i) {
        x.2 = r.clamp(0, 3);
    }
    show_share(win, st);
}

/// Save who looks after the child.
pub fn share_done(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let rights: Vec<(String, i32)> = st
        .more
        .rights
        .iter()
        .map(|(p, _, r)| (p.clone(), *r))
        .collect();
    let share = littlejoey::forms::child_share(&rights);
    let child = st.more.sharing.clone();
    act::set_child_share(&mut st.k, phone, &child, &share);
    listen_default(st, phone);
    let name =
        st.k.children()
            .into_iter()
            .find(|c| c.id == child)
            .map(|c| c.name)
            .unwrap_or_default();
    crate::say(win, &fill("lj_shared_saved", &[&name]), false);
    if win.get_screen() == 7 {
        show_page(win, st, phone);
    }
}

/// The feeding light, on or off: the screen kept on and dimmed while it's on.
pub fn light(win: &JoeyWindow, _st: &mut Ui, phone: &dyn AppPhone, on: bool) {
    if on {
        win.set_light_line(w("lj_light_off").into());
        win.set_light_label(w("lj_brightness").into());
        phone.keep_on(true);
        phone.brightness(Some(win.get_light_level()));
        win.set_screen(9);
    } else {
        phone.keep_on(false);
        phone.brightness(None);
        win.set_screen(if win.get_side_open() { 0 } else { 7 });
    }
}

/// The report for the nurse or GP (the last 7 days), handed to the share sheet.
pub fn report(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(child) = st.k.current_child() else {
        return;
    };
    match data::report(&st.k, phone, &child, 7) {
        Ok(pdf) => {
            let name = format!(
                "little-joey-report-{}.pdf",
                littlejoey::time::date_of(phone.now(), &littlejoey_logic::phone::tz(phone))
            );
            if let Err(e) = phone.share_files(&[(name, "application/pdf".into(), pdf)]) {
                crate::say(win, &e, false);
            }
        }
        Err(e) => crate::say(win, &e, false),
    }
}

/// Your data's and Backups' actions; true when it was one of them.
pub fn data_action(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) -> bool {
    match id {
        "backup_now" | "choose_export" | "move_share" => {
            match data::backup(&st.k, phone) {
                Ok(zip) => {
                    let _ = phone.share_files(&[(
                        data::backup_name(phone),
                        "application/zip".into(),
                        zip,
                    )]);
                }
                Err(e) => crate::say(win, &e, false),
            }
            true
        }
        // Transfer between devices (Plenty Core 0.32.0's Tapped::Move): everything to a file where the person
        // chooses, once over the Wi-Fi to a device nearby, from another device's code, and What's stored
        "move_save" => {
            match data::backup(&st.k, phone) {
                Ok(zip) => {
                    let name = data::backup_name(phone);
                    let shown = name.clone();
                    phone.save_file(
                        &name,
                        "application/zip",
                        zip,
                        Box::new(move |ok| {
                            if ok {
                                later(move |win, _st, _phone| {
                                    crate::say(win, &fill("plenty_move_saved", &[&shown]), false);
                                });
                            }
                        }),
                    );
                }
                Err(e) => crate::say(win, &e, false),
            }
            true
        }
        "move_nearby" => {
            send_nearby(win, st, phone);
            true
        }
        "move_scan" => {
            phone.scan_code(
                &w("plenty_move_scan"),
                Box::new(|code| {
                    let Some(code) = code else { return };
                    later(move |win, _st, _phone| receive_nearby(win, &code));
                }),
            );
            true
        }
        "whats_stored" => {
            let own = vec![fill(
                "lj_stored_entries",
                &[&st
                    .k
                    .store
                    .list(littlejoey::COLLECTION)
                    .map(|l| l.len())
                    .unwrap_or(0)
                    .to_string()],
            )];
            let (title, body) =
                plenty_ui::transfer::whats_stored(phone.data_dir().as_deref(), &own);
            ask(win, st, "", &title, &body, &w("ok"), false);
            win.set_ask_no(SharedString::new());
            true
        }
        "lj_export_csv" => {
            let csv = data::csv(&st.k, phone).into_bytes();
            let _ = phone.share_files(&[("little-joey.csv".into(), "text/csv".into(), csv)]);
            true
        }
        "lj_export_bb" => {
            let files: Vec<(String, String, Vec<u8>)> = data::baby_buddy(&st.k, phone)
                .into_iter()
                .map(|(n, t)| (n, "text/csv".into(), t.into_bytes()))
                .collect();
            let _ = phone.share_files(&files);
            true
        }
        "lj_report" => {
            report(win, st, phone);
            true
        }
        "choose_import" | "move_from_file" | "lj_import_bb" => {
            let weak = win.as_weak();
            let bb = id == "lj_import_bb";
            phone.pick_file(
                if bb { "text/*" } else { "application/*" },
                Box::new(move |got| {
                    let _ = slint::invoke_from_event_loop(move || {
                        let (Some(win), Some(bytes)) = (weak.upgrade(), got) else {
                            return;
                        };
                        crate::with_state(|st, phone| {
                            let said = if bb {
                                let text = String::from_utf8_lossy(&bytes).to_string();
                                let me = me(st, phone);
                                let n = data::baby_buddy_import(
                                    &mut st.k,
                                    phone,
                                    &prefix(phone),
                                    &text,
                                    &me,
                                );
                                if n == 0 {
                                    w("lj_nothing_added")
                                } else {
                                    fill("lj_added_entries", &[&n.to_string()])
                                }
                            } else {
                                match data::restore(&mut st.k, phone, &bytes) {
                                    Ok(n) => fill("lj_restored", &[&n.to_string()]),
                                    Err(e) => e,
                                }
                            };
                            crate::say(&win, &said, false);
                            crate::refresh(&win, st, phone);
                        });
                    });
                }),
            );
            true
        }
        _ => false,
    }
}

/// Your data's own section (handover §7.7).
pub fn your_data() -> Vec<plenty_ui::settings::Section> {
    use plenty_ui::settings::make::{action, section};
    vec![section(
        Some(&w("lj_other_apps_files")),
        vec![
            action(&w("lj_report"), None, "lj_report", None, false),
            action(&w("lj_export_csv"), None, "lj_export_csv", None, false),
            action(&w("lj_export_bb"), None, "lj_export_bb", None, false),
            action(&w("lj_import_bb"), None, "lj_import_bb", None, false),
        ],
    )]
}

/// Make it yours with Little Joey's Colour ideas first, and its widgets.
pub fn make_it_yours(st: &Ui) -> Page {
    let (bar, accent) = st.k.settings.colours();
    let chosen = st.k.settings.text("colours.idea");
    let ideas = Row::Choice {
        title: w("lj_colour_ideas"),
        info: None,
        key: "colours.idea",
        options: vec![
            (Value::Text("terracotta".into()), w("lj_colour_terracotta")),
            (Value::Text("eucalyptus".into()), w("lj_colour_eucalyptus")),
            (Value::Text("dusk".into()), w("lj_colour_dusk")),
        ],
        chosen: Value::Text(chosen),
    };
    let mut app = littlejoey_logic::pages::app();
    app.widgets = widgets();
    plenty_ui::settings::make_it_yours_with(
        &st.shared.choices,
        &app,
        st.shared.choices.bar.unwrap_or(bar),
        st.shared.choices.accent.unwrap_or(accent),
        vec![ideas],
    )
}

/// Make it yours' widget rows.
pub fn widgets() -> Vec<Row> {
    use plenty_ui::settings::make::{action, note};
    vec![
        action(&w("lj_widget_add"), None, "add_widget", None, false),
        action(
            &w("lj_tiles_add"),
            Some(&w("lj_tiles_line")),
            "add_tile",
            None,
            false,
        ),
        note(&w("lj_widgets_line")),
    ]
}

/// What a sticker can log, one tap each: (its link's words, the word key).
pub const STICKERS: [(&str, &str); 7] = [
    ("nappy-wet", "lj_nfc_wet"),
    ("nappy-dirty", "lj_nfc_dirty"),
    ("bottle", "lj_nfc_bottle"),
    ("feed", "lj_nfc_feed"),
    ("sleep", "lj_nfc_sleep"),
    ("pump", "lj_nfc_pump"),
    ("tummy", "lj_nfc_tummy"),
];

/// NFC stickers: pick what the sticker logs, then hold it to the phone.
pub fn nfc(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let _ = st;
    if !phone.nfc_available() {
        crate::say(win, &w("lj_nfc_none"), false);
        return;
    }
    let buttons = STICKERS
        .iter()
        .map(|(k, word)| (format!("nfc:{k}"), w(word)))
        .collect();
    crate::panel_owned(win, &w("lj_nfc_stickers"), &w("lj_nfc_pick"), buttons, 4);
}

/// Writes a sticker for `what`.
pub fn nfc_write(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str) {
    if let Some(link) = plenty_shell::nfc::link(littlejoey::APP_KEY, &format!("log/{what}")) {
        phone.nfc_write(&link);
        st.more.nfc_waiting = true;
        crate::say(win, &w("lj_nfc_hold"), false);
    }
}

/// Picks the folder backups go to (kept on this phone only).
pub fn pick_backup_folder(win: &JoeyWindow, phone: &dyn AppPhone) {
    let weak = win.as_weak();
    phone.pick_folder(Box::new(move |got| {
        let _ = slint::invoke_from_event_loop(move || {
            let (Some(win), Some(tree)) = (weak.upgrade(), got) else {
                return;
            };
            crate::with_state(|st, phone| {
                st.k.state.backup_tree = tree.clone();
                let _ = st.k.save();
                // a first copy goes there now, not tomorrow
                let said = match phone.backup_to_folder(&st.k, &tree) {
                    Ok(()) => w("lj_backup_folder_set"),
                    Err(e) => e,
                };
                crate::say(&win, &said, false);
                crate::show_settings(&win, st, phone);
            });
        });
    }));
}

/// A time field's picker moved.
pub fn form_time(
    win: &JoeyWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    i: usize,
    which: i32,
    by: i32,
) {
    let now = littlejoey::time::minute_of_day(phone.now(), &littlejoey_logic::phone::tz(phone));
    let Some(key) = st
        .more
        .form
        .as_ref()
        .and_then(|f| f.fields.get(i))
        .map(|x| x.key.clone())
    else {
        return;
    };
    let v = st.more.answers.get(&key).cloned().unwrap_or_default();
    st.more
        .answers
        .insert(key, littlejoey::forms::step_time(&v, now, which, by));
    st.more.edited = true;
    show_form(win, st);
}

/// Morning or afternoon on a time field.
pub fn form_half(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone, i: usize, pm: bool) {
    let now = littlejoey::time::minute_of_day(phone.now(), &littlejoey_logic::phone::tz(phone));
    let Some(key) = st
        .more
        .form
        .as_ref()
        .and_then(|f| f.fields.get(i))
        .map(|x| x.key.clone())
    else {
        return;
    };
    let v = st.more.answers.get(&key).cloned().unwrap_or_default();
    st.more
        .answers
        .insert(key, littlejoey::forms::set_half(&v, now, pm));
    st.more.edited = true;
    show_form(win, st);
}

/// A photo for a moment, from Android's photo picker (no permission, no media listing).
/// The edit form for something already logged (from the timeline's Change).
pub fn open_edit_form(
    win: &JoeyWindow,
    st: &mut Ui,
    f: littlejoey::forms::Form,
    answers: HashMap<String, String>,
) {
    st.more.answers = answers;
    st.more.edited = false;
    st.more.form = Some(f);
    win.set_fm_problem(SharedString::new());
    show_form(win, st);
    win.set_screen(8);
}

/// A day field tapped: Android's date picker, starting at its day (or today).
pub fn form_date(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone, i: usize) {
    let Some(key) = st
        .more
        .form
        .as_ref()
        .and_then(|f| f.fields.get(i))
        .map(|x| x.key.clone())
    else {
        return;
    };
    let now = littlejoey::time::date_of(phone.now(), &littlejoey_logic::phone::tz(phone));
    let at = st
        .more
        .answers
        .get(&key)
        .and_then(|v| v.parse::<jiff::civil::Date>().ok())
        .unwrap_or(now);
    let weak = win.as_weak();
    phone.pick_date(
        (i32::from(at.year()), at.month() as u32, at.day() as u32),
        Box::new(move |got| {
            let Some((y, m, d)) = got else { return };
            let _ = slint::invoke_from_event_loop(move || {
                let Some(win) = weak.upgrade() else { return };
                crate::with_state(|st, _| {
                    st.more.answers.insert(key, format!("{y:04}-{m:02}-{d:02}"));
                    st.more.edited = true;
                    show_form(&win, st);
                });
            });
        }),
    );
}

pub fn form_photo(win: &JoeyWindow, phone: &dyn AppPhone, i: usize) {
    let weak = win.as_weak();
    phone.pick_photo(Box::new(move |got| {
        let _ = slint::invoke_from_event_loop(move || {
            let (Some(win), Some(bytes)) = (weak.upgrade(), got) else {
                return;
            };
            crate::with_state(|st, _| {
                let Some(key) = st
                    .more
                    .form
                    .as_ref()
                    .and_then(|f| f.fields.get(i))
                    .map(|x| x.key.clone())
                else {
                    return;
                };
                match data::keep_photo(&st.k, bytes) {
                    Ok(hash) => {
                        st.more.answers.insert(key, hash);
                        st.more.edited = true;
                        show_form(&win, st);
                    }
                    Err(e) => win.set_fm_problem(e.into()),
                }
            });
        });
    }));
}

/// On the tick: how writing a sticker went.
pub fn nfc_tick(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if !st.more.nfc_waiting {
        return;
    }
    match phone.nfc_result() {
        1 => {
            st.more.nfc_waiting = false;
            crate::say(win, &w("lj_nfc_done"), false);
        }
        2 => {
            st.more.nfc_waiting = false;
            crate::say(win, &w("lj_nfc_failed"), false);
        }
        _ => {}
    }
}

/// A sticker (or a tile, a shortcut, the widget) opened the app at `place`.
pub fn opened(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone, place: &str) {
    let who = crate::who(st, phone);
    match act::sticker(&mut st.k, phone, &prefix(phone), place, &who) {
        act::Sticker::Logged(id, words) => crate::saved(win, st, phone, id, &words),
        act::Sticker::Open(what) => match what.as_str() {
            "feed" | "sleep" => crate::tile_tapped(win, st, phone, &what),
            "night" => st.night_manual = Some((true, phone.now())),
            "family" => open_page(win, st, phone, "family"),
            _ => {}
        },
        act::Sticker::Started(_) | act::Sticker::Ended(_) | act::Sticker::Nothing => {}
    }
    crate::refresh(win, st, phone);
}

/// A child's page from Settings › Children.
pub fn child_page(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone, c: &Child) {
    st.more.pages = vec![(format!("child:{}", c.id), 0)];
    st.more.from_settings = true;
    show_page(win, st, phone);
}

/// "Disconnect this app" and "Disconnect all Plenty apps": asks first.
pub fn leave_ask(win: &JoeyWindow, st: &mut Ui, all: bool) {
    let (title, text) = if all {
        (
            w("plenty_connect_leave_all"),
            w("plenty_connect_leave_all_info"),
        )
    } else {
        (
            w("plenty_connect_leave"),
            w("plenty_connect_leave_one_confirm").replace("%1$s", &w("plenty_connect")),
        )
    };
    ask(
        win,
        st,
        if all { "leave_all" } else { "leave_one" },
        &title,
        &text,
        &title,
        true,
    );
}

/// Leaves the server (away from the screen), then says so. What's on this phone stays.
fn leave(win: &JoeyWindow, phone: &dyn AppPhone, all: bool) {
    let Some(c) = phone.client() else {
        return;
    };
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let r = c.leave(all).map_err(|e| e.message);
        let _ = slint::invoke_from_event_loop(move || {
            let Some(win) = weak.upgrade() else {
                return;
            };
            crate::with_state(|st, phone| {
                if r.is_ok() {
                    phone.every(jobs::SYNC, 0);
                    phone.listen(false);
                }
                let said = r
                    .map(|_| w("plenty_connect_left_keep"))
                    .unwrap_or_else(|e| e);
                crate::say(&win, &said, false);
                crate::show_settings(&win, st, phone);
            });
        });
    });
}

/// Settings › Plenty Connect: Plenty Core's page, filled from the client (there's no QR scanner in Little Joey, so
/// no Scan row).
pub fn connect_page(phone: &dyn AppPhone) -> Page {
    use plenty_ui::settings::{Connect, Encrypted, SyncNow};
    let c = phone.client();
    let joined = c.as_ref().is_some_and(|c| c.is_joined());
    let info = phone
        .data_dir()
        .map(|d| littlejoey_logic::keep::SyncInfo::read(&d))
        .unwrap_or_default();
    let encrypted = match c.as_ref() {
        Some(c) if c.needs_rejoin() => Encrypted::Rejoin,
        Some(c) if c.is_key_checked() => Encrypted::Yes,
        Some(c) if c.is_encrypted() => Encrypted::Unchecked,
        _ => Encrypted::No,
    };
    let mut p = plenty_ui::settings::connect(&Connect {
        description: None,
        note: None,
        joined,
        needs_rejoin: c.as_ref().is_some_and(|c| c.needs_rejoin()),
        server: c.as_ref().and_then(|c| c.server_name()),
        person: c.as_ref().and_then(|c| c.person_name()),
        device: c.as_ref().and_then(|c| c.device_name()),
        home: c.as_ref().and_then(|c| c.home()),
        away: c.as_ref().and_then(|c| c.away()),
        encrypted,
        last_sync: info.last,
        now: phone.now(),
        last_problem: Some(info.problem).filter(|p| !p.is_empty()),
        sync_now: SyncNow::Idle,
        waiting_for: None,
        every: if info.minutes > 0 { info.minutes } else { 15 },
        kinds: Vec::new(),
        stays_here: Vec::new(),
        welcome_back: None,
    });
    p.sections.retain(|s| !s.rows.is_empty());
    p
}

/// A picked folder's name from Android's address for it.
fn folder_name(tree: &str) -> String {
    let id = tree
        .rsplit('/')
        .next()
        .unwrap_or(tree)
        .replace("%3A", ":")
        .replace("%2F", "/")
        .replace("%20", " ");
    let name = id.rsplit(['/', ':']).find(|s| !s.is_empty()).unwrap_or("");
    if name.is_empty() || name == "primary" {
        w("lj_phone_storage")
    } else {
        name.to_string()
    }
}

/// Settings › Backups: Plenty Core's page with only what Little Joey has (a backup a day, the newest 7 kept, a second
/// copy in a folder the person picks, and Back up now).
pub fn backups_page(st: &Ui, phone: &dyn AppPhone) -> Page {
    let last = phone
        .data_dir()
        .and_then(|d| std::fs::read_dir(d.join("backups")).ok())
        .and_then(|d| {
            d.filter_map(|e| e.ok()?.metadata().ok()?.modified().ok())
                .max()
        })
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let tree = &st.k.state.backup_tree;
    let mut p = plenty_ui::settings::backups(&plenty_ui::settings::Backups {
        folder: (!tree.is_empty()).then(|| folder_name(tree)),
        every: "DAILY".into(),
        password: false,
        joined: false,
        to_connect: false,
        last,
        now: phone.now(),
        problem: None,
        keep: 7,
    });
    p.description = w("lj_backups_desc");
    for s in &mut p.sections {
        s.rows.retain(|r| matches!(r, Row::Action { .. }));
    }
    p.sections.push(Section {
        label: None,
        rows: vec![plenty_ui::settings::make::note(&w("lj_backups_note"))],
    });
    p
}

/// Settings › Permissions: notifications are all Little Joey asks for (photos come through Android's picker).
pub fn permissions_page(phone: &dyn AppPhone) -> Page {
    plenty_ui::settings::permissions(
        &[plenty_ui::settings::Need {
            id: "notifications",
            title: w("plenty_perm_notifications"),
            why: w("plenty_perm_notifications_why"),
            allowed: phone.notifications_allowed(),
        }],
        Vec::new(),
    )
}

/// Get Need a hand? straight away is on by default once a child is shared (Declan's answer 4): starts listening.
pub fn listen_default(st: &Ui, phone: &dyn AppPhone) {
    let me = crate::joined(phone)
        .map(|(id, _)| id)
        .unwrap_or_else(|| st.k.state.me.clone());
    let shared = act::shares(&st.k, &me)
        .iter()
        .any(|(_, _, s)| !s.is_empty() && s != "private");
    if shared && st.k.settings.help_straight_away(true) {
        phone.listen(true);
    }
}

// ---------------------------------------------------------------- Sync with another device

/// Pairing: stops the code being shown, and the person's answer to "Check the code".
#[derive(Default)]
pub struct Pairing {
    pub stop: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    pub answer: Option<std::sync::mpsc::Sender<bool>>,
    pub running: bool,
}

thread_local! {
    static PAIRING: std::cell::RefCell<Pairing> = std::cell::RefCell::new(Pairing::default());
}

fn pairing<R>(f: impl FnOnce(&mut Pairing) -> R) -> R {
    PAIRING.with(|p| f(&mut p.borrow_mut()))
}

/// Other ways to sync's pages (Plenty Core's), or None.
pub fn other_sync_page(phone: &dyn AppPhone, id: &str) -> Option<Page> {
    use plenty_ui::settings::{self, ids};
    if ![ids::OTHER_SYNC, settings::PHONE, "pair"].contains(&id) {
        return None;
    }
    let mut o = phone.other_sync_status()?;
    o.running = o.running || pairing(|p| p.running);
    Some(match id {
        ids::OTHER_SYNC => settings::other_sync(&o),
        settings::PHONE => settings::phone_sync(&o),
        _ => settings::pair_page(&w("app_name")),
    })
}

/// Later on the screen's thread, with the window and the state.
fn later(f: impl FnOnce(&JoeyWindow, &mut Ui, &dyn AppPhone) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || {
        let Some(win) = crate::window() else { return };
        crate::with_state(|st, phone| f(&win, st, phone));
    });
}

/// Send to a device nearby: everything offered once over the Wi-Fi, its code shown for the other device to scan
/// (Plenty Core's `lan`). The code closes itself once it's been fetched.
fn send_nearby(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some((host, package)) = phone.nearby() else {
        crate::say(win, &w("plenty_move_no_wifi"), false);
        return;
    };
    let bytes = match data::backup(&st.k, phone) {
        Ok(b) => b,
        Err(e) => {
            crate::say(win, &e, false);
            return;
        }
    };
    let app = w("app_name");
    match plenty_backup::lan::send(&host, &package, &app, bytes) {
        Ok((offer, sender)) => {
            let title = w("plenty_move_nearby");
            win.set_qr_title(title.clone().into());
            if let Some((wd, ht, px)) = plenty_ui::qr::rgba(&offer.link(), 6) {
                let buf =
                    slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, wd, ht);
                win.set_qr_code(slint::Image::from_rgba8(buf));
            }
            win.set_qr_hint(fill("plenty_move_nearby_hint", &[&app]).into());
            win.set_dialog(12);
            std::thread::spawn(move || {
                let sent = sender.join().unwrap_or(false);
                later(move |win, _st, _phone| {
                    if win.get_dialog() == 12 && win.get_qr_title().as_str() == title {
                        win.set_dialog(0);
                    }
                    if sent {
                        crate::say(win, &w("plenty_move_nearby_done"), false);
                    }
                });
            });
        }
        Err(_) => crate::say(win, &w("plenty_move_no_wifi"), false),
    }
}

/// Scan another device's code: what it offers, fetched over the Wi-Fi and brought back as a backup file would be.
fn receive_nearby(win: &JoeyWindow, code: &str) {
    let Some(offer) = plenty_backup::lan::Offer::parse(code.trim()) else {
        crate::say(win, &w("plenty_move_failed"), false);
        return;
    };
    crate::say(win, &w("plenty_move_receiving"), false);
    std::thread::spawn(move || {
        let mut got = Vec::new();
        let ok = plenty_backup::lan::receive(&offer, &mut got).is_ok() && !got.is_empty();
        later(move |win, st, phone| {
            if !ok {
                crate::say(win, &w("plenty_move_failed"), false);
                return;
            }
            let said = match data::restore(&mut st.k, phone, &got) {
                Ok(n) => fill("lj_restored", &[&n.to_string()]),
                Err(e) => e,
            };
            crate::say(win, &said, false);
            crate::refresh(win, st, phone);
        });
    });
}

/// Other ways to sync's actions; true when it was one of them.
pub fn other_sync_action(
    win: &JoeyWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: &str,
    row: usize,
) -> bool {
    match id {
        "phone_sync_now" => sync_now(win, st, phone),
        "pair" => {
            st.nav.open("pair");
            crate::show_settings(win, st, phone);
        }
        "pair_show" => pair(phone, None),
        "pair_scan" => {
            phone.scan_code(
                &w("plenty_sync_scan_prompt"),
                Box::new(move |code| {
                    let Some(code) = code else { return };
                    later(move |win, _st, phone| {
                        crate::say(win, &w("plenty_sync_connecting"), false);
                        pair(phone, Some(code));
                    });
                }),
            );
        }
        "unpair" => {
            phone.unpair(row);
            crate::show_settings(win, st, phone);
        }
        _ => return false,
    }
    true
}

/// Sync now with the paired phones.
pub fn sync_now(win: &JoeyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if pairing(|p| p.running) {
        return;
    }
    pairing(|p| p.running = true);
    crate::say(win, &w("plenty_sync_syncing"), false);
    crate::show_settings(win, st, phone);
    phone.other_sync(
        true,
        Box::new(move |problem| {
            later(move |win, st, phone| {
                pairing(|p| p.running = false);
                crate::say(
                    win,
                    &problem.unwrap_or_else(|| w("plenty_sync_done")),
                    false,
                );
                if win.get_screen() == 1 {
                    crate::show_settings(win, st, phone);
                }
                crate::refresh(win, st, phone);
            });
        }),
    );
}

fn pair(phone: &dyn AppPhone, scanned: Option<String>) {
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    if scanned.is_none() {
        if let Some(old) = pairing(|p| p.stop.replace(stop.clone())) {
            old.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }
    let check: Box<dyn Fn(String, String) -> bool + Send + Sync> = Box::new(|name, code| {
        let (tx, rx) = std::sync::mpsc::channel::<bool>();
        later(move |win, st, _phone| {
            pairing(|p| p.answer = Some(tx));
            win.set_dialog(0);
            let (title, body, yes, no) = plenty_ui::settings::pair_check(&name, &code);
            ask(win, st, "pair", &title, &body, &yes, false);
            win.set_ask_no(no.into());
        });
        rx.recv_timeout(std::time::Duration::from_secs(180))
            .unwrap_or(false)
    });
    phone.pair(
        scanned,
        Box::new(|link| {
            later(move |win, _st, _phone| {
                win.set_qr_title(w("plenty_sync_pair_title").into());
                if let Some((wd, ht, px)) = plenty_ui::qr::rgba(&link, 6) {
                    let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                        &px, wd, ht,
                    );
                    win.set_qr_code(slint::Image::from_rgba8(buf));
                }
                win.set_qr_hint(fill("plenty_sync_qr_hint", &[&w("app_name")]).into());
                win.set_dialog(12);
            });
        }),
        check,
        stop,
        Box::new(|r| {
            later(move |win, st, phone| {
                pairing(|p| {
                    p.stop = None;
                    p.answer = None;
                });
                if win.get_dialog() == 12 {
                    win.set_dialog(0);
                }
                match r {
                    Ok(name) => {
                        if st.nav.stack.last().map(String::as_str) == Some("pair") {
                            st.nav.stack.pop();
                        }
                        crate::say(win, &fill("plenty_sync_paired_with", &[&name]), false);
                        crate::show_settings(win, st, phone);
                        sync_now(win, st, phone);
                    }
                    Err(problem) if problem.is_empty() => {}
                    Err(problem) => crate::say(win, &problem, false),
                }
            });
        }),
    );
}

/// The code was closed: nobody can use it any more.
pub fn code_closed() {
    if let Some(stop) = pairing(|p| p.stop.take()) {
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// The answer to "Check the code".
pub fn pair_answered(yes: bool) {
    if let Some(tx) = pairing(|p| p.answer.take()) {
        let _ = tx.send(yes);
    }
}
