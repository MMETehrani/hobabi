//! The pill's main panel: music, timer, tabs (Calendar, To do, Notifications, Stash).
use super::bar::{greeting, music_color};
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_compose::Align;
use smooth_core::color::{rgb, Color};
use smooth_core::config::Island;
use smooth_core::date::{clock, countdown, minutes, persian_digits, span, Date, JalaliDate};
use smooth_core::i18n::{capital, jalali_long_date, jalali_month, jalali_month_title, jalali_weekday_short, long_date, month, tr, weekday_short};
use smooth_core::stash::StashKind;
use smooth_core::{rect, Rect};
use std::rc::Rc;

const W: f32 = 472.0;
const PAD: f32 = 18.0;
const LIST_CLASSIC: f32 = 196.0;
const TAB_BODY_H: f32 = 384.0;
const TIMELINE_H: f32 = 224.0;

fn tabs(st: &State) -> Vec<Tab> {
    let h = &st.cfg.home;
    // When Notifications has its own dedicated island on the bar, keep Home clean without a redundant Notifications tab.
    let show_notes = h.notifications && !st.cfg.bar.order.contains(&Island::Notifications);
    if h.calendar && h.calendar_tab {
        [(true, Tab::Calendar), (h.todo, Tab::Todo), (show_notes, Tab::Notes), (h.stash, Tab::Stash)].into_iter().filter(|t| t.0).map(|t| t.1).collect()
    } else {
        [(h.stash, Tab::Stash), (h.todo, Tab::Todo), (show_notes, Tab::Notes)].into_iter().filter(|t| t.0).map(|t| t.1).collect()
    }
}
/// The tab on show; the chosen one may have been switched off.
fn tab(st: &State) -> Option<Tab> {
    let t = tabs(st);
    t.iter().copied().find(|x| *x == st.tab).or(t.first().copied())
}
fn weeks(st: &State) -> usize {
    if !st.month {
        return 1;
    }
    if st.cfg.general.calendar.is_jalali() {
        let j = st.day.to_jalali();
        let first = JalaliDate::new(j.y, j.m, 1).to_gregorian();
        let start = first.week_start_day(5);
        return ((first.days() - start.days()) as usize + j.month_len() as usize).div_ceil(7);
    }
    let first = Date::new(st.day.y, st.day.m, 1);
    let start = first.week_start(st.cfg.general.week_starts_monday);
    ((first.days() - start.days()) as usize + first.month_len() as usize).div_ceil(7)
}
fn short_greg_month(m: u8) -> String {
    month(m).chars().take(3).collect()
}

fn is_selected_event(st: &State, item: &AgendaItem) -> bool {
    st.selected_event.as_ref().is_some_and(|(s, t)| *s == item.start && t == &item.title)
}

fn measure_event_detail(sh: &Shared, item: &AgendaItem, card_w: f32) -> f32 {
    let inner_w = (card_w - 28.0).max(120.0);
    let title_w = (inner_w - 42.0).max(80.0);
    let title_h = sh.measure(&item.title, 14.5, 600, Some(title_w)).1.clamp(20.0, 62.0);
    // Top padding (12) + title + gap (8) + chips row (24) + bottom padding (12) + actions row (30 + 10 gap).
    let mut h = 12.0 + title_h + 8.0 + 24.0 + 10.0 + 30.0 + 12.0;
    if !item.place.is_empty() {
        let pw = (inner_w - 22.0).max(80.0);
        let ph = sh.measure(&item.place, 12.5, 400, Some(pw)).1.clamp(18.0, 38.0);
        h += 8.0 + ph;
    }
    if !item.description.is_empty() {
        let desc = item.description.replace('\n', " ");
        let dw = (inner_w - 20.0).max(80.0);
        let dh = sh.measure(&desc, 12.0, 400, Some(dw)).1.clamp(18.0, 96.0);
        h += 8.0 + dh + 16.0;
    }
    h.ceil()
}

fn calendar_body_height(st: &State, sh: &Shared, w: f32) -> f32 {
    let list = st.agenda(st.day);
    if st.cfg.home.timeline {
        let mut h = 0.0;
        if let Some(sel) = list.iter().find(|e| is_selected_event(st, e)) {
            h += measure_event_detail(sh, sel, w) + 10.0;
        }
        let all_day = list.iter().filter(|e| e.all_day).count();
        if all_day > 0 {
            h += all_day as f32 * 36.0 + 6.0;
        }
        h + TIMELINE_H + 4.0
    } else if list.is_empty() {
        110.0
    } else {
        let mut h = 0.0;
        for item in &list {
            let row_h = if !item.place.is_empty() { 50.0 } else { 44.0 };
            h += row_h;
            if is_selected_event(st, item) {
                h += 4.0 + measure_event_detail(sh, item, w) + 6.0;
            }
        }
        h + 4.0
    }
}

struct TodoRow<'a> {
    key: String,
    title: &'a str,
    notes: &'a str,
    due: Option<Date>,
    done: bool,
    toggle_act: Act,
    delete_act: Act,
    is_google: bool,
}

fn collect_todos(st: &State) -> (Vec<TodoRow<'_>>, Vec<TodoRow<'_>>) {
    let (mut active, mut completed) = (vec![], vec![]);
    for (i, t) in st.google_tasks.iter().enumerate() {
        if let Some(lid) = &st.google_list {
            if &t.list_id != lid {
                continue;
            }
        }
        let row = TodoRow {
            key: format!("g:{}", t.id),
            title: &t.title,
            notes: &t.notes,
            due: t.due,
            done: t.done,
            toggle_act: Act::GoogleTaskDone(i),
            delete_act: Act::GoogleTaskDelete(i),
            is_google: true,
        };
        if t.done {
            completed.push(row);
        } else {
            active.push(row);
        }
    }
    for (i, t) in st.todos.iter().enumerate() {
        let row = TodoRow { key: format!("l:{i}"), title: &t.text, notes: "", due: None, done: t.done, toggle_act: Act::TodoDone(i), delete_act: Act::TodoDelete(i), is_google: false };
        if t.done {
            completed.push(row);
        } else {
            active.push(row);
        }
    }
    (active, completed)
}

fn todo_has_bar(st: &State) -> bool {
    st.google_connected || !st.google_lists.is_empty()
}
fn todo_card_height(sh: &Shared, item: &TodoRow<'_>, expanded: bool, w: f32) -> f32 {
    if !expanded {
        return if item.notes.is_empty() { 46.0 } else { 60.0 };
    }
    let inner_w = (w - 58.0).max(120.0);
    let title_h = sh.measure(item.title, 13.5, 600, Some(inner_w)).1.clamp(20.0, 62.0);
    let mut h = 14.0 + title_h + 10.0 + 30.0 + 12.0;
    if !item.notes.is_empty() {
        let note = item.notes.replace('\n', " ");
        let nh = sh.measure(&note, 12.0, 400, Some((inner_w - 16.0).max(80.0))).1.clamp(18.0, 84.0);
        h += 6.0 + nh + 14.0;
    }
    h.ceil() + 6.0
}
fn body_height(st: &State, sh: &Shared, on: Tab, w: f32) -> f32 {
    match on {
        Tab::Calendar => calendar_body_height(st, sh, w),
        Tab::Stash => st.stash.items.len() as f32 * 46.0 + 34.0,
        Tab::Todo => {
            let (active, completed) = collect_todos(st);
            let mut h: f32 = active.iter().map(|t| todo_card_height(sh, t, st.selected_todo.as_deref() == Some(t.key.as_str()), w)).sum();
            if !completed.is_empty() {
                h += 38.0;
                if st.todo_show_done {
                    h += completed.iter().map(|t| todo_card_height(sh, t, st.selected_todo.as_deref() == Some(t.key.as_str()), w)).sum::<f32>();
                }
            }
            h + 6.0
        }
        Tab::Notes => st.notes.len() as f32 * 62.0 + 34.0,
    }
}

fn classic_calendar_height(st: &State, sh: &Shared, w: f32) -> f32 {
    let grid = 34.0 + 22.0 + weeks(st) as f32 * 38.0 + 8.0;
    let agenda = calendar_body_height(st, sh, w).clamp(60.0, 260.0);
    grid + agenda + 8.0 + 40.0
}

const W_HUB: f32 = 486.0;

fn dashboard_caps(ctx: Ctx, has_media: bool) -> (usize, usize) {
    if ctx.h < 720.0 && has_media {
        (2, 2)
    } else if ctx.h < 760.0 && has_media {
        (2, 3)
    } else {
        (3, 3)
    }
}

pub fn size(st: &State, sh: &Shared, ctx: Ctx) -> (f32, f32) {
    match st.home_mode {
        HomeMode::Dashboard => {
            let has_media = st.cfg.home.media && st.track.is_some();
            let (max_ev, max_todo) = dashboard_caps(ctx, has_media);
            let mut y = 14.0 + 34.0 + 12.0 + 44.0 + 10.0; // top pad + nav + hero
            if st.cfg.home.calendar {
                let n_ev = st.agenda(st.day).len().min(max_ev);
                let ev_h = if n_ev == 0 { 36.0 } else { n_ev as f32 * 38.0 + (n_ev - 1) as f32 * 4.0 };
                y += 20.0 + 61.0 + 26.0 + ev_h + 6.0 + 32.0 + 10.0;
            }
            if has_media {
                y += 68.0 + 10.0;
            }
            if st.cfg.home.todo {
                let (active, _) = collect_todos(st);
                let n_t = active.len().min(max_todo);
                let list_h = if n_t == 0 { 26.0 } else { n_t as f32 * 28.0 };
                y += 20.0 + 24.0 + list_h + 6.0 + 32.0 + 10.0;
            }
            y += 34.0 + 14.0; // slim system & devices strip + bottom pad
            return (W_HUB.min(ctx.w - 24.0), y.min(ctx.h - 24.0));
        }
        HomeMode::Music => {
            use smooth_core::config::PanelStyle as S;
            return match st.cfg.look.style_for(smooth_core::config::LookPanel::Music) {
                S::Poster => (356.0, 486.0f32.min(ctx.h - 24.0)),
                S::Ink => (360.0, 384.0f32.min(ctx.h - 24.0)),
                S::Pebbles => (360.0, 392.0f32.min(ctx.h - 24.0)),
                S::Graphite | S::Bento | S::Deck => (532.0f32.min(ctx.w - 24.0), 268.0),
                S::Onde | S::Glow => (368.0, 512.0f32.min(ctx.h - 24.0)),
            };
        }
        HomeMode::Tools => return (456.0f32.min(ctx.w - 24.0), 544.0f32.min(ctx.h - 24.0)),
        HomeMode::Calendar => {
            let week_grid = matches!(
                st.cfg.look.style_for(smooth_core::config::LookPanel::Calendar),
                smooth_core::config::PanelStyle::Graphite | smooth_core::config::PanelStyle::Deck | smooth_core::config::PanelStyle::Glow
            );
            return if week_grid { (744.0f32.min(ctx.w - 24.0), 524.0f32.min(ctx.h - 24.0)) } else { (664.0f32.min(ctx.w - 24.0), 504.0f32.min(ctx.h - 24.0)) };
        }
        HomeMode::Reminders => return (456.0f32.min(ctx.w - 24.0), 488.0f32.min(ctx.h - 24.0)),
        HomeMode::Classic => {}
    }
    let h = &st.cfg.home;
    let inner_w = W - 2.0 * PAD;
    let mut y = PAD + 50.0 + 12.0;
    if h.media && st.track.is_some() {
        y += 116.0 + 10.0;
    }
    if h.timer {
        y += 52.0 + 10.0;
    }
    if let Some(on) = tab(st) {
        y += 36.0 + 10.0;
        if h.calendar && h.calendar_tab {
            match on {
                Tab::Calendar => {
                    let grid = 34.0 + 22.0 + weeks(st) as f32 * 38.0 + 8.0;
                    let content = calendar_body_height(st, sh, inner_w);
                    let max_body = (ctx.h - 24.0 - y - grid - 48.0 - PAD).max(170.0);
                    let body_h = content.clamp(180.0, max_body.min(390.0));
                    y += grid + body_h + 8.0 + 40.0 + PAD;
                }
                _ => {
                    let max_h = (ctx.h - 24.0 - y - PAD).max(240.0);
                    y += TAB_BODY_H.min(max_h) + PAD;
                }
            }
        } else {
            y += LIST_CLASSIC + 10.0;
            if h.calendar {
                y += classic_calendar_height(st, sh, inner_w) + PAD - 4.0;
            } else {
                y += PAD;
            }
        }
    } else if h.calendar {
        y += classic_calendar_height(st, sh, inner_w) + PAD - 4.0;
    } else {
        y += PAD;
    }
    (W, y.min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui) {
    match ui.st.home_mode {
        HomeMode::Dashboard => return draw_dashboard(ui),
        HomeMode::Music => {
            use smooth_core::config::PanelStyle as S;
            return match ui.st.cfg.look.style_for(smooth_core::config::LookPanel::Music) {
                S::Poster => draw_poster_music(ui),
                S::Ink => draw_ink_music(ui),
                S::Pebbles => draw_pebbles_music(ui),
                S::Graphite | S::Bento | S::Deck => draw_vinyl_music(ui),
                S::Onde | S::Glow => draw_full_music(ui),
            };
        }
        HomeMode::Tools => return draw_tools(ui),
        HomeMode::Calendar => {
            let week_grid = matches!(
                ui.st.cfg.look.style_for(smooth_core::config::LookPanel::Calendar),
                smooth_core::config::PanelStyle::Graphite | smooth_core::config::PanelStyle::Deck | smooth_core::config::PanelStyle::Glow
            );
            return if week_grid { draw_calendar_week_grid(ui) } else { draw_calendar_2col(ui) };
        }
        HomeMode::Reminders => return draw_reminders(ui),
        HomeMode::Classic => {}
    }
    let (st, c) = (ui.st, ui.c);
    let h = &st.cfg.home;
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut head = a.cut_top(50.0);
    a.cut_top(12.0);
    ui.icon_button(head.cut_left(34.0).center(32.0, 32.0), g::BACK, tr("Back"), Act::HomeMode(HomeMode::Dashboard));
    head.cut_left(6.0);
    let set = head.cut_right(36.0);
    ui.icon_button(set.center(34.0, 34.0), g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::General)));
    if let Some(r) = st.update.newer() {
        let b = head.cut_right(36.0).center(30.0, 30.0);
        ui.p.fill(b, 15.0, c.accent.alpha(0.18));
        ui.p.icon(g::DOWNLOAD, b, 14.0, c.accent);
        ui.spot(b, &tr("Update to {}").replace("{}", &r.version.to_string()), 15.0, Act::Open(What::Update));
        head.cut_right(8.0);
    }
    let time = st.clock(minutes(st.now));
    let w = ui.p.measure(&time, 30.0, 600) + 6.0;
    ui.right(&time, head.cut_right(w), 30.0, 600, c.text);
    head.cut_right(10.0);
    ui.text(&greeting(st), rect(head.x, head.y + 2.0, head.w, 26.0), 19.0, 600, c.text);
    let cal = st.cfg.general.calendar;
    let today_str = if cal.is_dual() {
        let t = st.today();
        format!("{}  ·  {} {}", jalali_long_date(t), short_greg_month(t.m), t.d)
    } else if cal.is_jalali() {
        jalali_long_date(st.today())
    } else {
        capital(&long_date(st.today()))
    };
    ui.text(&today_str, rect(head.x, head.y + 28.0, head.w, 18.0), 12.5, 400, c.dim);

    if h.media && st.track.is_some() {
        media(ui, a.cut_top(116.0));
        a.cut_top(10.0);
    }
    if h.timer {
        timer(ui, a.cut_top(52.0));
        a.cut_top(10.0);
    }

    let cal_in_tab = h.calendar && h.calendar_tab;
    if let Some(on) = tab(st) {
        let today_events = st.agenda(st.today()).len();
        let items: Vec<_> = tabs(st)
            .into_iter()
            .map(|t| {
                let (name, n) = match t {
                    Tab::Calendar => (tr("Calendar"), today_events),
                    Tab::Stash => (tr("Stash"), 0),
                    Tab::Todo => (tr("To do"), st.todos.iter().filter(|t| !t.done).count() + st.google_tasks.iter().filter(|t| !t.done).count()),
                    Tab::Notes => (tr("Notifications"), st.unread()),
                };
                (if n > 0 { format!("{name}  {n}") } else { name.to_string() }, t == on, Act::Tab(t))
            })
            .collect();
        ui.segments(a.cut_top(36.0), &items);
        a.cut_top(10.0);

        if cal_in_tab {
            match on {
                Tab::Calendar => {
                    draw_calendar_chrome(ui, &mut a);
                    let add_r = a.cut_bottom(40.0);
                    a.cut_bottom(8.0);
                    let total = calendar_body_height(st, ui.p.shared(), a.w);
                    ui.out.body = Some((a, total));
                    let hint = if st.day == st.today() { tr("Add to today: lunch 13:00") } else { tr("Add to this day: lunch 13:00") };
                    ui.field(add_r, Field::Agenda, hint, Some(g::ADD), 13.0);
                }
                _ => draw_tab_list(ui, on, a),
            }
            return;
        }

        let list = a.cut_top(LIST_CLASSIC);
        a.cut_top(10.0);
        draw_tab_list(ui, on, list);
    }
    if h.calendar {
        draw_calendar_chrome(ui, &mut a);
        let add_r = a.cut_bottom(40.0);
        a.cut_bottom(8.0);
        let list = st.agenda(st.day);
        if st.cfg.home.timeline {
            draw_timeline_body(ui, &mut a, &list, true);
        } else {
            draw_agenda_list_body(ui, &mut a, &list, true);
        }
        let hint = if st.day == st.today() { tr("Add to today: lunch 13:00") } else { tr("Add to this day: lunch 13:00") };
        ui.field(add_r, Field::Agenda, hint, Some(g::ADD), 13.0);
    }
}

fn draw_tab_list(ui: &mut Ui, on: Tab, mut list: Rect) {
    let st = ui.st;
    if on == Tab::Todo {
        if todo_has_bar(st) {
            todo_bar(ui, list.cut_top(26.0));
            list.cut_top(6.0);
        }
        ui.field(list.cut_bottom(36.0), Field::Todo, tr("Add a to-do"), Some(g::ADD), 13.0);
        list.cut_bottom(6.0);
    }
    let rows = rows(st, on);
    if rows == 0 {
        match on {
            Tab::Calendar => {}
            Tab::Stash => ui.empty(list, g::STASH, tr("Nothing here yet"), tr("What you copy waits here for you")),
            Tab::Todo => ui.empty(list, g::TODO, tr("All done"), tr("Write down what you must not forget")),
            Tab::Notes if st.notes_denied => {
                ui.empty(rect(list.x, list.y, list.w, list.h - 40.0), g::BELL, tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"));
                let b = rect(list.cx() - 80.0, list.bottom() - 44.0, 160.0, 32.0);
                ui.button(b, None, tr("Open settings"), Kind::Normal, Act::Url("ms-settings:privacy-notifications".into()));
            }
            Tab::Notes => ui.empty(list, g::BELL, tr("No notifications"), tr("Enjoy the quiet")),
        }
    } else {
        ui.out.body = Some((list, body_height(st, ui.p.shared(), on, list.w)));
    }
}

fn todo_bar(ui: &mut Ui, mut r: Rect) {
    let (st, c) = (ui.st, ui.c);
    if st.google_connected {
        let b = r.cut_right(26.0).center(24.0, 24.0);
        ui.icon_button(b, g::RESTART, tr("Sync now"), Act::GoogleSync).tip = Some(tr("Sync now").into());
        r.cut_right(4.0);
    }
    let done_count = st.google_tasks.iter().filter(|t| t.done && st.google_list.as_ref().is_none_or(|id| &t.list_id == id)).count() + st.todos.iter().filter(|t| t.done).count();
    let done_lbl = if done_count > 0 { format!("{} {done_count}", tr("Done")) } else { tr("Done").to_string() };
    let dw = (ui.p.measure(&done_lbl, 11.5, 600) + 18.0).clamp(52.0, 96.0);
    let dr = r.cut_right(dw).inset(0.0, 1.0);
    ui.p.fill(dr, 9.0, if st.todo_show_done { c.accent.alpha(0.22) } else { c.track });
    ui.center(&done_lbl, dr, 11.5, 600, if st.todo_show_done { c.accent } else { c.dim });
    ui.spot(dr, &done_lbl, 9.0, Act::TodoToggleDoneFilter).role = Role::Toggle(st.todo_show_done);
    r.cut_right(6.0);

    let mut chips: Vec<(String, Option<String>)> = vec![];
    if st.google_lists.len() > 1 {
        chips.push((tr("All").into(), None));
    }
    for l in &st.google_lists {
        chips.push((l.title.clone(), Some(l.id.clone())));
    }
    if chips.is_empty() && st.google_connected {
        chips.push(("Google Tasks".into(), None));
    }
    for (label, id) in chips {
        let on = st.google_list == id || (st.google_lists.len() <= 1 && st.google_list.is_none());
        let w = (ui.p.measure(&label, 11.5, 600) + 18.0).clamp(40.0, 120.0);
        if r.w < w {
            break;
        }
        let chip = r.cut_left(w).inset(0.0, 1.0);
        ui.p.fill(chip, 9.0, if on { c.accent } else { c.card });
        ui.center(&label, chip, 11.5, 600, if on { c.on_accent } else { c.dim });
        ui.spot(chip, &label, 9.0, Act::GoogleList(id)).role = Role::Radio(on);
        r.cut_left(5.0);
    }
}

fn player_target(st: &State, source: &str) -> Option<Act> {
    if source.is_empty() {
        return None;
    }
    let windows = st.wins.iter().filter_map(|w| Some((st.owner.get(&w.hwnd)?.as_str(), w.aumid.as_str(), w.exe.as_str())));
    if let Some(id) = smooth_core::tasks::media_owner(source, windows) {
        return Some(Act::App(id.to_owned()));
    }
    let apps: Vec<(&str, &str)> = st.apps.iter().map(|a| (a.id.as_str(), a.target.as_str())).collect();
    let idx = smooth_core::tasks::match_app(source, source, &apps)?;
    Some(Act::Launch(st.apps[idx].id.clone()))
}

fn media(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let Some(t) = &st.track else { return };
    let tint = music_color(st);
    let open = player_target(st, &t.app);
    ui.p.fill_gradient(r, 18.0, &[(0.0, tint.alpha(0.26)), (1.0, tint.alpha(0.07))], true);
    let mut a = r.inset(12.0, 12.0);
    let cover = a.cut_left(92.0);
    match &st.cover {
        Some(k) => ui.p.image(&k.1, cover, 13.0, 1.0),
        None => {
            ui.p.fill(cover, 13.0, c.track);
            ui.picture(&IconRef::App(t.app.clone()), cover.center(44.0, 44.0));
        }
    }
    if let Some(act) = &open {
        let s = ui.spot(cover, tr("Open"), 13.0, act.clone());
        s.detail = t.title.clone();
    }
    a.cut_left(14.0);
    let mut top = a.cut_top(40.0);
    if t.sources > 1 {
        let b = top.cut_right(30.0);
        ui.icon_button(rect(b.x, b.y, 28.0, 28.0), g::CAST, tr("Another player"), Act::Media(smooth_platform::media::Cmd::Other));
    }
    let artist = if t.artist.is_empty() { tr("Unknown artist") } else { &t.artist };
    ui.text(&t.title, rect(top.x, top.y, top.w, 21.0), 14.5, 600, c.text);
    ui.text(artist, rect(top.x, top.y + 20.0, top.w, 18.0), 12.5, 400, c.dim);
    if let Some(act) = open {
        let tw = ui.p.measure(&t.title, 14.5, 600).max(ui.p.measure(artist, 12.5, 400));
        let hit = rect(top.x - 4.0, top.y, (tw + 8.0).min(top.w + 4.0), top.h);
        let s = ui.spot(hit, tr("Open"), 8.0, act);
        s.detail = t.title.clone();
    }
    let mut keys = a.cut_bottom(32.0);
    let now = t.now();
    if t.duration > 0.0 {
        let line = rect(a.x, a.y + 3.0, a.w, 14.0);
        let bar = rect(line.x, line.cy() - 2.0, line.w, 4.0);
        let v = (now / t.duration) as f32;
        ui.p.fill(bar, 2.0, c.track);
        ui.p.fill(rect(bar.x, bar.y, (bar.w * v).max(4.0), 4.0), 2.0, tint);
        if t.can_seek {
            ui.p.circle(bar.x + bar.w * v, bar.cy(), 5.0, tint.mix(c.text, 0.3));
            let s = ui.spot(line, tr("Position"), 0.0, Act::Slide(Slide::Seek));
            s.role = Role::Slider;
            s.glow = None;
            s.value = v;
        }
        let w = 56.0;
        ui.text(&countdown(now as i64), keys.cut_left(w), 11.5, 400, c.dim);
        ui.right(&countdown(t.duration as i64), keys.cut_right(w), 11.5, 400, c.dim);
    }
    use smooth_platform::media::Cmd;
    transport_keys(ui, keys, t.playing, t.can_prev.then_some(Cmd::Prev), Some(Cmd::Toggle), t.can_next.then_some(Cmd::Next));
}

pub(super) fn transport_keys(
    ui: &mut Ui,
    keys: Rect,
    playing: bool,
    prev: Option<smooth_platform::media::Cmd>,
    toggle: Option<smooth_platform::media::Cmd>,
    next: Option<smooth_platform::media::Cmd>,
) {
    let c = ui.c;
    let m = keys.center(128.0, 32.0);
    let [p, k, n] = [0.0, 48.0, 96.0].map(|x| rect(m.x + x, m.y, 32.0, 32.0));
    if let Some(cmd) = prev {
        ui.icon_button(p, g::PREV, tr("Previous"), Act::Media(cmd));
    }
    if let Some(cmd) = toggle {
        ui.p.circle(k.cx(), k.cy(), 16.0, c.text);
        let ink = if c.dark { smooth_core::color::rgb(0x111114) } else { smooth_core::color::Color::WHITE };
        ui.p.icon(if playing { g::PAUSE } else { g::PLAY }, k, 14.0, ink);
        ui.spot(k, if playing { tr("Pause") } else { tr("Play") }, 16.0, Act::Media(cmd));
    }
    if let Some(cmd) = next {
        ui.icon_button(n, g::NEXT, tr("Next"), Act::Media(cmd));
    }
}

fn timer(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.card(r);
    let mut a = r.inset(10.0, 9.0);
    if let Some(t) = &st.timer {
        let left = t.left().as_secs_f32();
        let ring = a.cut_left(34.0);
        ui.p.ring(ring.cx(), ring.cy(), 13.0, 3.2, left / t.total.max(1) as f32, c.accent, c.track);
        a.cut_left(10.0);
        ui.text(&countdown(left.ceil() as i64), a.cut_left(86.0), 20.0, 600, c.text);
        ui.icon_button(a.cut_right(34.0), g::CLOSE, tr("End"), Act::TimerStop);
        a.cut_right(4.0);
        let (gl, l) = if t.paused.is_some() { (g::PLAY, tr("Resume")) } else { (g::PAUSE, tr("Pause")) };
        ui.icon_button(a.cut_right(34.0), gl, l, Act::TimerPause);
        ui.text(if t.focus { tr("Focus: alerts are quiet") } else { tr("Timer") }, a, 12.5, 400, c.dim);
        return;
    }
    let focus = a.cut_right(118.0);
    let m = st.cfg.home.focus_minutes;
    ui.button(focus, Some(g::FOCUS), &format!("{} {m}", tr("Focus")), Kind::Primary, Act::Focus);
    a.cut_right(8.0);
    for n in [15, 5] {
        ui.button(a.cut_right(if n > 9 { 62.0 } else { 55.0 }), None, &format!("{n} {}", tr("min")), Kind::Normal, Act::Timer(n * 60)).label = format!("{} {n} {}", tr("Timer"), tr("min"));
        a.cut_right(6.0);
    }
    ui.spot(a, tr("Set a timer"), 10.0, Act::Field(Field::Timer)).role = Role::Field;
    ui.p.icon(g::TIMER, a.cut_left(20.0), 15.0, c.dim);
    a.cut_left(6.0);
    ui.edit(a, Field::Timer, tr("Timer: 1h 30…"), 13.0);
}

fn rows(st: &State, t: Tab) -> usize {
    match t {
        Tab::Calendar => st.agenda(st.day).len(),
        Tab::Stash => st.stash.items.len(),
        Tab::Todo => {
            let (active, completed) = collect_todos(st);
            active.len() + completed.len()
        }
        Tab::Notes => st.notes.len(),
    }
}
pub fn ago(st: &State, utc: i64) -> String {
    let s = (super::bar::utc(st) - utc).max(0);
    match s {
        0..=59 => tr("now").into(),
        60..=3599 => format!("{} {}", s / 60, tr("min")),
        3600..=86399 => format!("{} {}", s / 3600, tr("h")),
        _ => smooth_core::i18n::plural((s / 86400) as u64, "day", "days"),
    }
}

fn due_label(st: &State, d: Date) -> String {
    let today = st.today();
    let cal = st.cfg.general.calendar;
    if d == today {
        tr("Today").into()
    } else if d == today.add(1) {
        tr("Tomorrow").into()
    } else if cal.is_dual() {
        let j = d.to_jalali();
        format!("\u{200F}{} {} · {} {}", persian_digits(&j.d.to_string()), jalali_month(j.m), short_greg_month(d.m), d.d)
    } else if cal.is_jalali() {
        let j = d.to_jalali();
        format!("\u{200F}{} {}", persian_digits(&j.d.to_string()), jalali_month(j.m))
    } else {
        format!("{} {}", short_greg_month(d.m), d.d)
    }
}

/// Friendly task card: clicking ONLY the circular checkbox toggles done; clicking the card body expands notes & actions.
fn draw_todo_card(ui: &mut Ui, a: &mut Rect, item: &TodoRow<'_>) {
    let (st, c) = (ui.st, ui.c);
    let today = st.today();
    let expanded = st.selected_todo.as_deref() == Some(item.key.as_str());
    let h = todo_card_height(ui.p.shared(), item, expanded, a.w);
    let outer = a.cut_top(h);
    let card = outer.inset(0.0, 3.0);
    let bg = if expanded {
        c.raised
    } else if item.done {
        c.well
    } else {
        c.card
    };
    ui.p.fill(card, 12.0, bg);

    // Separate click zones: left 38px is ONLY the checkbox; the rest of the card expands/collapses details.
    let mut r = card;
    let check_zone = r.cut_left(38.0);
    let cb_hit = rect(check_zone.x + 2.0, check_zone.y + 4.0, check_zone.w - 4.0, (check_zone.h - 8.0).min(36.0));
    let cb = cb_hit.center(20.0, 20.0);
    if item.done {
        ui.p.fill(cb, 10.0, c.accent);
        ui.p.icon(g::CHECK, cb, 11.5, c.on_accent);
    } else {
        ui.p.stroke(cb, 10.0, 1.8, if item.is_google { c.accent } else { c.dim });
    }
    let cs = ui.spot(cb_hit, if item.done { tr("Restore") } else { tr("Mark done") }, 10.0, item.toggle_act.clone());
    cs.role = Role::Toggle(item.done);
    cs.tip = Some(if item.done { tr("Restore") } else { tr("Mark done") }.into());

    if !expanded {
        let mut body = r.inset(0.0, 2.0);
        let del_r = body.cut_right(30.0).center(24.0, 24.0);
        let mut due_w = 0.0;
        let due_badge = item.due.map(|due| {
            let lbl = due_label(st, due);
            let w = (ui.p.measure(&lbl, 11.0, 600) + 14.0).clamp(44.0, 96.0);
            due_w = w + 6.0;
            (due, lbl, w)
        });
        let hit_body = rect(body.x, card.y, body.w, card.h);
        ui.spot(hit_body, item.title, 12.0, Act::TodoSelect(Some(item.key.clone())));
        ui.icon_button(del_r, g::CLOSE, tr("Delete"), item.delete_act.clone()).tip = Some(tr("Delete").into());
        if let Some((due, lbl, w)) = due_badge {
            let badge = body.cut_right(w).center(w, 20.0);
            let (bg, fg) = if !item.done && due < today {
                (c.bad.alpha(0.18), c.bad)
            } else if !item.done && due == today {
                (c.accent.alpha(0.18), c.accent)
            } else {
                (c.track, c.dim)
            };
            ui.p.fill(badge, 7.0, bg);
            ui.center(&lbl, badge, 11.0, 600, fg);
            body.cut_right(6.0);
        }
        let col = if item.done { c.dim } else { c.text };
        if item.notes.is_empty() {
            ui.text(item.title, body, 13.0, if item.done { 400 } else { 500 }, col);
        } else {
            ui.text(item.title, rect(body.x, body.y + 6.0, body.w, 19.0), 13.0, if item.done { 400 } else { 500 }, col);
            let note = item.notes.replace('\n', " ");
            ui.text(&note, rect(body.x, body.y + 27.0, body.w, 16.0), 11.5, 400, c.faint);
        }
        return;
    }

    // Expanded view: full wrapped title, full notes card, due badge, and explicit Done/Restore + Delete actions.
    let mut inner = rect(r.x, card.y + 8.0, (r.w - 12.0).max(80.0), card.h - 16.0);
    let title_h = ui.p.shared().measure(item.title, 13.5, 600, Some(inner.w)).1.clamp(20.0, 62.0);
    let title_r = inner.cut_top(title_h);
    ui.spot(title_r, item.title, 8.0, Act::TodoSelect(None));
    ui.p.text(item.title, title_r, smooth_compose::TextStyle { size: 13.5, weight: 600, align: Align::Left, color: if item.done { c.dim } else { c.text }, wrap: true });

    if !item.notes.is_empty() {
        inner.cut_top(6.0);
        let note = item.notes.replace('\n', " ");
        let nh = ui.p.shared().measure(&note, 12.0, 400, Some((inner.w - 16.0).max(80.0))).1.clamp(18.0, 84.0);
        let nbox = inner.cut_top(nh + 14.0);
        ui.p.fill(nbox, 9.0, if c.dark { Color::BLACK.alpha(0.22) } else { c.track });
        ui.p.text(&note, nbox.inset(8.0, 7.0), smooth_compose::TextStyle { size: 12.0, weight: 400, align: Align::Left, color: c.dim, wrap: true });
    }

    inner.cut_top(10.0);
    let mut acts = inner.cut_top(28.0);
    let toggle_lbl = if item.done { tr("Restore") } else { tr("Mark done") };
    let tw = (ui.p.measure(toggle_lbl, 13.0, 600) + 46.0).clamp(108.0, 160.0);
    ui.button(acts.cut_left(tw), Some(if item.done { g::RESTART } else { g::CHECK }), toggle_lbl, if item.done { Kind::Normal } else { Kind::Primary }, item.toggle_act.clone());
    acts.cut_left(8.0);
    if let Some(due) = item.due {
        let lbl = due_label(st, due);
        let dw = (ui.p.measure(&lbl, 11.0, 600) + 16.0).clamp(48.0, 100.0);
        let badge = acts.cut_left(dw).center(dw, 22.0);
        let (bg, fg) = if !item.done && due < today {
            (c.bad.alpha(0.18), c.bad)
        } else if !item.done && due == today {
            (c.accent.alpha(0.18), c.accent)
        } else {
            (c.track, c.dim)
        };
        ui.p.fill(badge, 8.0, bg);
        ui.center(&lbl, badge, 11.0, 600, fg);
    }
    ui.icon_button(acts.cut_right(28.0).center(26.0, 26.0), g::DELETE, tr("Delete"), item.delete_act.clone()).tip = Some(tr("Delete").into());
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let Some(t) = tab(st) else { return };
    let mut a = ui.p.area();
    match t {
        Tab::Calendar => {
            let list = st.agenda(st.day);
            if st.cfg.home.timeline {
                draw_timeline_body(ui, &mut a, &list, false);
            } else {
                draw_agenda_list_body(ui, &mut a, &list, false);
            }
        }
        Tab::Stash => {
            let h = 46.0;
            for i in &st.stash.items {
                let mut r = a.cut_top(h);
                let hit = rect(r.x, r.y + 1.0, r.w, h - 2.0);
                let title = super::clips::title(i);
                let sub = if matches!(i.kind, StashKind::Code { .. }) { super::clips::about(i) } else { String::new() };
                let s = ui.spot(hit, &format!("{}: {title}", tr("Copy")), 12.0, Act::StashCopy(i.id));
                s.alt = Act::Open(What::Menu(Menu::Stash(i.id)));
                s.take = Some(i.id);
                r.cut_left(6.0);
                super::clips::tile(ui, i, r.cut_left(34.0).center(34.0, 34.0), 9.0);
                r.cut_left(10.0);
                ui.icon_button(r.cut_right(30.0).center(28.0, 28.0), g::CLOSE, tr("Delete"), Act::StashDelete(i.id));
                if i.pinned {
                    ui.p.icon(g::PIN, r.cut_right(20.0), 12.0, c.accent);
                }
                ui.right(&ago(st, i.at), r.cut_right(58.0), 11.5, 400, c.faint);
                r.cut_right(8.0);
                if sub.is_empty() {
                    ui.text(&title, r, 13.0, 400, c.text);
                } else {
                    ui.text(&title, rect(r.x, r.y + 5.0, r.w, 20.0), 14.0, 600, c.text);
                    ui.text(&sub, rect(r.x, r.y + 24.0, r.w, 16.0), 11.5, 400, c.dim);
                }
            }
            let [more, clear] = a.center(a.w.min(340.0), 28.0).columns(2, 8.0)[..] else { return };
            ui.button(more, None, tr("Show everything"), Kind::Quiet, Act::Open(What::Clips));
            ui.button(clear, None, tr("Clear everything"), Kind::Quiet, Act::StashClear);
        }
        Tab::Todo => {
            let (active, completed) = collect_todos(st);
            for item in &active {
                draw_todo_card(ui, &mut a, item);
            }
            if !completed.is_empty() {
                a.cut_top(6.0);
                let mut hdr = a.cut_top(30.0);
                ui.spot(hdr, tr("Completed"), 10.0, Act::TodoToggleDoneFilter).role = Role::Toggle(st.todo_show_done);
                hdr.cut_left(6.0);
                ui.p.icon(if st.todo_show_done { g::DOWN } else { g::RIGHT }, hdr.cut_left(16.0), 10.5, c.dim);
                hdr.cut_left(6.0);
                let lbl = tr("Completed");
                let lw = ui.p.measure(lbl, 12.5, 600) + 6.0;
                ui.text(lbl, hdr.cut_left(lw), 12.5, 600, c.dim);
                hdr.cut_left(4.0);
                let cnt = completed.len().to_string();
                let cw = (ui.p.measure(&cnt, 11.0, 600) + 14.0).max(22.0);
                let cr = hdr.cut_left(cw).center(cw, 19.0);
                ui.p.fill(cr, 9.5, c.track);
                ui.center(&cnt, cr, 11.0, 600, c.dim);
                a.cut_top(2.0);
                if st.todo_show_done {
                    for item in &completed {
                        draw_todo_card(ui, &mut a, item);
                    }
                }
            }
        }
        Tab::Notes => {
            let h = 62.0;
            for n in &st.notes {
                let mut r = a.cut_top(h);
                let hit = rect(r.x, r.y + 1.0, r.w, h - 2.0);
                ui.spot(hit, &format!("{}: {}. {}", n.app, n.title, n.body), 12.0, Act::NoteOpen(n.id));
                r.cut_left(8.0);
                ui.sender(n, r.cut_left(34.0).center(32.0, 32.0));
                r.cut_left(10.0);
                ui.icon_button(r.cut_right(30.0).center(28.0, 28.0), g::CLOSE, tr("Dismiss"), Act::NoteDismiss(n.id));
                ui.right(&ago(st, n.at), rect(r.right() - 60.0, r.y + 8.0, 56.0, 16.0), 11.5, 400, c.faint);
                ui.text(&n.title, rect(r.x, r.y + 6.0, r.w - 64.0, 20.0), 13.0, 600, c.text);
                let body = if n.body.is_empty() { n.app.clone() } else { n.body.replace('\n', " ") };
                ui.p.text(&body, rect(r.x, r.y + 25.0, r.w, 32.0), smooth_compose::TextStyle { size: 12.0, weight: 400, align: Align::Left, color: c.dim, wrap: true });
            }
            ui.button(a.center(170.0, 28.0), None, tr("Clear everything"), Kind::Quiet, Act::NotesClear);
        }
    }
}

fn draw_calendar_chrome(ui: &mut Ui, a: &mut Rect) {
    let (st, c) = (ui.st, ui.c);
    let cal = st.cfg.general.calendar;
    let jalali = cal.is_jalali();
    let dual = cal.is_dual();
    let monday = st.cfg.general.week_starts_monday;
    let today = st.today();
    let jday = st.day.to_jalali();
    let mut head = a.cut_top(34.0);
    let step = |n: i64| {
        let next = if st.month {
            if jalali {
                jday.add_months(n as i32).to_gregorian()
            } else {
                st.day.add_months(n as i32)
            }
        } else {
            st.day.add(n * 7)
        };
        Act::Day(next)
    };
    ui.icon_button(head.cut_right(30.0).center(28.0, 28.0), g::RIGHT, tr("Later"), step(1));
    ui.icon_button(head.cut_right(30.0).center(28.0, 28.0), g::LEFT, tr("Earlier"), step(-1));
    let mode_lbl = if st.cfg.home.timeline { tr("List") } else { tr("Timeline") };
    let mode_gl = if st.cfg.home.timeline { g::CALENDAR } else { g::CLOCK };
    let mb = head.cut_right(30.0).center(28.0, 28.0);
    if st.cfg.home.timeline {
        ui.p.fill(mb, 9.0, c.accent.alpha(0.18));
    }
    let ms = ui.icon_button(mb, mode_gl, mode_lbl, Act::Set(Rc::new(|c| c.home.timeline ^= true)));
    ms.tip = Some(mode_lbl.into());
    if st.day != today {
        ui.button(head.cut_right(64.0).inset(2.0, 3.0), None, tr("Today"), Kind::Normal, Act::Day(today));
    }
    let title = if jalali { jalali_month_title(jday) } else { smooth_core::i18n::month_year(st.day) };
    let w = ui.p.measure(&title, 14.0, 600) + 34.0;
    let mut t = head.cut_left(w);
    ui.spot(t.inset(-4.0, 3.0), tr("Whole month"), 9.0, Act::Month).role = Role::Toggle(st.month);
    ui.p.icon(g::DOWN, t.cut_right(20.0), 10.0, c.dim);
    ui.text(&title, t, 14.0, 600, c.text);

    let first = if jalali {
        let anchor = if st.month { JalaliDate::new(jday.y, jday.m, 1).to_gregorian() } else { st.day };
        anchor.week_start_day(5)
    } else {
        if st.month { Date::new(st.day.y, st.day.m, 1) } else { st.day }.week_start(monday)
    };
    if dual && head.w > 46.0 {
        let span_first = if st.month { JalaliDate::new(jday.y, jday.m, 1).to_gregorian() } else { first };
        let span_last = if st.month { JalaliDate::new(jday.y, jday.m, jday.month_len()).to_gregorian() } else { first.add(6) };
        let greg_span = if span_first.m == span_last.m {
            format!("{} {}", short_greg_month(span_first.m), span_first.y)
        } else if span_first.y == span_last.y {
            format!("{} – {} {}", short_greg_month(span_first.m), short_greg_month(span_last.m), span_first.y)
        } else {
            format!("{} – {}", short_greg_month(span_first.m), short_greg_month(span_last.m))
        };
        head.cut_left(4.0);
        ui.text(&greg_span, head, 11.5, 400, c.faint);
    }

    let names = a.cut_top(22.0).columns(7, 4.0);
    for (i, r) in names.into_iter().enumerate() {
        let wday = first.add(i as i64).weekday();
        let name = if jalali { jalali_weekday_short(wday) } else { weekday_short(wday).trim_end_matches('.') };
        ui.center(name, r, 11.5, 400, c.faint);
    }
    for week in 0..weeks(st) {
        for (i, r) in a.cut_top(38.0).inset(0.0, 1.0).columns(7, 4.0).into_iter().enumerate() {
            let d = first.add((week * 7 + i) as i64);
            let dj = jalali.then(|| d.to_jalali());
            let on = d == st.day;
            let q = r.center(if dual { 40.0 } else { 35.0 }, 36.0);
            if on {
                ui.p.fill(q, 11.0, c.accent);
            } else if d == today {
                ui.p.stroke(q, 11.0, 1.5, c.accent);
            }
            let outside = if let Some(dj) = dj { st.month && dj.m != jday.m } else { st.month && d.m != st.day.m };
            let col = if on {
                c.on_accent
            } else if outside {
                c.faint
            } else {
                c.text
            };
            let day_num = if let Some(dj) = dj { persian_digits(&dj.d.to_string()) } else { d.d.to_string() };
            if dual {
                ui.center(&day_num, rect(q.x, q.y + 3.0, q.w - 6.0, q.h - 10.0), 13.0, 600, col);
                let gcol = if on { c.on_accent.alpha(0.78) } else { c.faint };
                ui.right(&d.d.to_string(), rect(q.right() - 16.0, q.y + 2.0, 13.0, 11.0), 8.5, 500, gcol);
            } else {
                ui.center(&day_num, rect(q.x, q.y - 1.0, q.w, q.h - 4.0), 13.0, 600, col);
            }
            let day_events = st.agenda(d);
            let n = day_events.len().min(3);
            for (k, ev) in day_events.iter().take(n).enumerate() {
                let dot_col = if on { c.on_accent } else { ev.color.unwrap_or(c.accent) };
                ui.p.circle(q.cx() + (k as f32 - (n as f32 - 1.0) / 2.0) * 5.0, q.bottom() - 5.5, 1.8, dot_col);
            }
            let spot_label = if dual {
                format!("{} · {}", jalali_long_date(d), long_date(d))
            } else if jalali {
                jalali_long_date(d)
            } else {
                long_date(d)
            };
            ui.spot(q, &spot_label, 11.0, Act::Day(d)).role = Role::Radio(on);
        }
    }
    a.cut_top(8.0);
}

fn draw_agenda_list_body(ui: &mut Ui, a: &mut Rect, list: &[AgendaItem], clamp: bool) {
    let (st, c) = (ui.st, ui.c);
    let today = st.today();
    if list.is_empty() {
        ui.empty(rect(a.x, a.y, a.w, a.h.min(110.0)), g::CALENDAR, tr("Nothing planned"), "");
        return;
    }
    for item in list {
        let row_h = if !item.place.is_empty() { 50.0 } else { 44.0 };
        if clamp && a.h < row_h {
            break;
        }
        let mut r = a.cut_top(row_h).inset(0.0, 2.5);
        let past = if item.all_day { st.day < today } else { item.end.max(item.start) < st.now };
        let ongoing = !item.all_day && item.start <= st.now && item.end.max(item.start + 60) > st.now;
        let selected = is_selected_event(st, item);
        let ev_col = item.color.unwrap_or(c.accent);
        ui.p.fill(
            r,
            12.0,
            if selected {
                c.raised
            } else if ongoing {
                ev_col.alpha(0.15)
            } else {
                c.card
            },
        );
        ui.spot(r, &item.title, 12.0, Act::EventSelect(Some((item.start, item.title.clone()))));
        ui.p.fill(rect(r.x + 7.0, r.y + 7.0, 3.8, r.h - 14.0), 1.9, if past { c.faint } else { ev_col });
        r.cut_left(18.0);

        let time_col = r.cut_left(68.0);
        if item.all_day {
            let b = time_col.center(58.0, 20.0);
            ui.p.fill(b, 7.0, ev_col.alpha(0.18));
            ui.center(tr("All day"), b, 10.5, 600, if past { c.dim } else { ev_col });
        } else if item.end > item.start {
            ui.text(&clock(minutes(item.start), st.h24()), rect(time_col.x, time_col.y + 5.0, time_col.w, 16.0), 12.0, 600, if ongoing { ev_col } else { c.text });
            ui.text(&clock(minutes(item.end), st.h24()), rect(time_col.x, time_col.y + 21.0, time_col.w, 15.0), 10.5, 400, c.faint);
        } else {
            ui.text(&clock(minutes(item.start), st.h24()), time_col, 12.0, 600, if ongoing { ev_col } else { c.dim });
        }
        r.cut_left(4.0);

        if let Some(k) = item.own {
            ui.icon_button(r.cut_right(30.0).center(26.0, 26.0), g::CLOSE, tr("Delete"), Act::EventDelete(k));
        }
        if ongoing {
            let nw = ui.p.measure(tr("Now"), 10.5, 600) + 12.0;
            let nb = r.cut_right(nw).center(nw, 19.0);
            ui.p.fill(nb, 7.0, ev_col);
            ui.center(tr("Now"), nb, 10.5, 600, c.on_accent);
            r.cut_right(6.0);
        } else if !item.link.is_empty() {
            let meet = is_meeting_link(&item.link);
            ui.p.icon(if meet { g::CAMERA } else { g::GLOBE }, r.cut_right(22.0), 12.0, ev_col.alpha(0.85));
            r.cut_right(4.0);
        }
        r.cut_right(6.0);
        if item.place.is_empty() {
            ui.text(&item.title, r, 13.0, if ongoing { 600 } else { 500 }, if past { c.dim } else { c.text });
        } else {
            ui.text(&item.title, rect(r.x, r.y + 5.0, r.w, 19.0), 13.0, if ongoing { 600 } else { 500 }, if past { c.dim } else { c.text });
            ui.text(&item.place, rect(r.x, r.y + 24.0, r.w, 16.0), 11.5, 400, c.faint);
        }

        if selected {
            let dh = measure_event_detail(ui.p.shared(), item, ui.p.area().w);
            if !clamp || a.h >= dh + 4.0 {
                a.cut_top(4.0);
                draw_event_detail(ui, a.cut_top(dh), item);
                a.cut_top(6.0);
            }
        }
    }
}

fn draw_timeline_body(ui: &mut Ui, a: &mut Rect, list: &[AgendaItem], clamp: bool) {
    let (st, c) = (ui.st, ui.c);
    let today = st.today();
    let all_day: Vec<&AgendaItem> = list.iter().filter(|e| e.all_day).collect();
    let timed: Vec<&AgendaItem> = list.iter().filter(|e| !e.all_day).collect();
    let sel_ev = list.iter().find(|e| is_selected_event(st, e));

    // Show selected event's full detail card right at the top so clicking any block opens it immediately in view.
    if let Some(sel) = sel_ev {
        let dh = measure_event_detail(ui.p.shared(), sel, a.w);
        if !clamp || a.h >= dh + 96.0 {
            draw_event_detail(ui, a.cut_top(dh), sel);
            a.cut_top(10.0);
        }
    }

    // Show ALL all-day events as full-width colored rows (zero limit, zero 140px truncation).
    if !all_day.is_empty() {
        for item in &all_day {
            if clamp && a.h < 120.0 {
                break;
            }
            let col = item.color.unwrap_or(c.accent);
            let sel = is_selected_event(st, item);
            let mut r = a.cut_top(34.0).inset(0.0, 2.0);
            ui.p.fill(r, 10.0, col.alpha(if sel { 0.30 } else { 0.16 }));
            ui.p.fill(rect(r.x + 5.0, r.y + 5.0, 3.5, r.h - 10.0), 1.7, col);
            ui.spot(r, &item.title, 10.0, Act::EventSelect(Some((item.start, item.title.clone()))));
            r.cut_left(15.0);
            let tag_w = ui.p.measure(tr("All day"), 10.5, 600) + 14.0;
            let tag = r.cut_right(tag_w).center(tag_w - 4.0, 18.0);
            ui.p.fill(tag, 6.0, col.alpha(0.22));
            ui.center(tr("All day"), tag, 10.5, 600, col);
            r.cut_right(6.0);
            ui.text(&item.title, r, 12.5, 600, c.text);
        }
        a.cut_top(6.0);
    }

    let tl_h = if clamp { a.h.clamp(110.0, TIMELINE_H) } else { TIMELINE_H };
    let box_r = a.cut_top(tl_h);
    ui.p.fill(box_r, 14.0, c.card);
    let inner = box_r.inset(10.0, 10.0);
    let (mut start_h, mut end_h) = if timed.is_empty() {
        (8i64, 21i64)
    } else {
        let mut lo = 23i64;
        let mut hi = 1i64;
        for e in &timed {
            let sm = minutes(e.start);
            let em = if e.end > e.start { minutes(e.end) } else { sm + 45 };
            lo = lo.min((sm / 60).clamp(0, 23));
            hi = hi.max(((em + 59) / 60).clamp(1, 24));
        }
        if st.day == today {
            let cur_h = minutes(st.now) / 60;
            lo = lo.min(cur_h.clamp(0, 23));
            hi = hi.max((cur_h + 1).clamp(1, 24));
        }
        let s = (lo - 1).max(0);
        let e = (hi + 1).min(24).max((s + 6).min(24));
        (s, e)
    };
    if end_h - start_h < 4 {
        start_h = (end_h - 4).max(0);
        end_h = (start_h + 4).min(24);
    }
    let min_from = (start_h * 60) as f32;
    let min_span = ((end_h - start_h).max(4) * 60) as f32;
    let y_of = |m: f32| inner.y + ((m - min_from) / min_span).clamp(0.0, 1.0) * inner.h;

    let step_h = ((end_h - start_h) as f32 / 4.0).ceil().max(1.0) as i64;
    let track_x = inner.x + 54.0;
    let track_w = (inner.w - 56.0).max(40.0);
    let mut h = start_h;
    while h <= end_h {
        let y = y_of((h * 60) as f32);
        ui.p.fill(rect(track_x, y, track_w, 1.0), 0.0, c.line);
        let lbl = clock((h % 24) * 60, st.h24());
        ui.text(&lbl, rect(inner.x, y - 7.0, 50.0, 14.0), 10.5, 400, c.faint);
        h += step_h;
    }

    if timed.is_empty() {
        ui.center(tr("Nothing planned"), rect(track_x, inner.y, track_w, inner.h), 12.5, 400, c.dim);
    } else {
        // Visual-pixel greedy lane assignment so blocks never overlap vertically.
        let mut lane_bottoms: Vec<f32> = vec![];
        let mut assigned: Vec<(usize, &AgendaItem, i64, f32, f32)> = vec![];
        for e in &timed {
            let sm = minutes(e.start);
            let em = if e.end > e.start { minutes(e.end).max(sm + 25) } else { sm + 45 };
            let y0 = y_of(sm as f32) + 1.0;
            let y1 = y_of(em as f32) - 1.0;
            let bh = (y1 - y0).max(24.0).min((inner.bottom() - y0).max(18.0));
            let lane = lane_bottoms.iter().position(|&bot| bot + 3.0 <= y0).unwrap_or_else(|| {
                lane_bottoms.push(0.0);
                lane_bottoms.len() - 1
            });
            lane_bottoms[lane] = y0 + bh;
            assigned.push((lane, e, sm, y0, bh));
        }
        let lanes = lane_bottoms.len().max(1) as f32;
        let col_w = (track_w - (lanes - 1.0) * 5.0) / lanes;
        for (lane, e, sm, y0, bh) in assigned {
            let r = rect(track_x + lane as f32 * (col_w + 5.0), y0, col_w, bh);
            let col = e.color.unwrap_or(c.accent);
            let sel = is_selected_event(st, e);
            ui.p.fill(r, 8.0, col.alpha(if sel { 0.36 } else { 0.20 }));
            ui.p.fill(rect(r.x + 3.0, r.y + 3.0, 3.2, (r.h - 6.0).max(4.0)), 1.6, col);
            ui.spot(r, &e.title, 8.0, Act::EventSelect(Some((e.start, e.title.clone()))));
            let mut tx = rect(r.x + 10.0, r.y + 2.0, (r.w - 14.0).max(10.0), (r.h - 4.0).max(16.0));
            // Separate time column from title so RTL Persian titles and LTR times never scramble.
            if tx.w > 145.0 {
                let ts = clock(sm, st.h24());
                let tw = (ui.p.measure(&ts, 11.0, 600) + 8.0).min(64.0);
                ui.text(&ts, rect(tx.x, tx.y, tw, tx.h.min(18.0)), 11.0, 600, col);
                tx.cut_left(tw + 2.0);
            }
            ui.text(&e.title, rect(tx.x, tx.y, tx.w, tx.h.min(18.0)), 12.0, 600, c.text);
            if r.h >= 38.0 && !e.place.is_empty() {
                ui.text(&e.place, rect(r.x + 10.0, r.y + 20.0, (r.w - 14.0).max(10.0), 15.0), 10.5, 400, c.dim);
            }
        }
    }

    if st.day == today {
        let cur_m = minutes(st.now) as f32;
        if cur_m >= min_from && cur_m <= min_from + min_span {
            let y = y_of(cur_m);
            ui.p.fill(rect(track_x, y - 0.85, track_w, 1.7), 0.85, c.bad);
            ui.p.circle(track_x, y, 3.8, c.bad);
        }
    }
}

fn is_meeting_link(link: &str) -> bool {
    link.contains("meet.google.com") || link.contains("zoom.us") || link.contains("teams.microsoft.com")
}

fn draw_event_detail(ui: &mut Ui, r: Rect, item: &AgendaItem) {
    let (st, c) = (ui.st, ui.c);
    let ev_col = item.color.unwrap_or(c.accent);
    let ongoing = !item.all_day && item.start <= st.now && item.end.max(item.start + 60) > st.now;
    ui.p.fill_gradient(r, 15.0, &[(0.0, ev_col.alpha(0.18)), (1.0, c.card)], false);

    let mut a = r.inset(14.0, 12.0);
    // Header: colored accent bar + full wrapped title + circular close button.
    let title_w = (a.w - 42.0).max(80.0);
    let title_h = ui.p.shared().measure(&item.title, 14.5, 600, Some(title_w)).1.clamp(20.0, 62.0);
    let mut head = a.cut_top(title_h);
    let close_r = rect(head.right() - 26.0, head.y - 2.0, 26.0, 26.0);
    ui.p.fill(close_r, 13.0, c.track);
    ui.icon_button(close_r, g::CLOSE, tr("Close"), Act::EventSelect(None));
    head.cut_right(32.0);
    ui.p.fill(rect(head.x, head.y + 2.0, 4.0, (title_h - 4.0).max(14.0)), 2.0, ev_col);
    head.cut_left(10.0);
    ui.p.text(&item.title, head, smooth_compose::TextStyle { size: 14.5, weight: 600, align: Align::Left, color: c.text, wrap: true });

    // Metadata pills row: Time + Duration + Ongoing badge.
    a.cut_top(8.0);
    let mut chips = a.cut_top(24.0);
    let when = if item.all_day {
        tr("All day").to_string()
    } else if item.end > item.start {
        format!("{} – {}", clock(minutes(item.start), st.h24()), clock(minutes(item.end), st.h24()))
    } else {
        clock(minutes(item.start), st.h24())
    };
    let tw = (ui.p.measure(&when, 11.5, 600) + 32.0).min(chips.w);
    let mut time_chip = chips.cut_left(tw);
    ui.p.fill(time_chip, 8.0, ev_col.alpha(0.20));
    time_chip.cut_left(7.0);
    ui.p.icon(g::CLOCK, time_chip.cut_left(14.0), 11.5, ev_col);
    time_chip.cut_left(5.0);
    ui.text(&when, time_chip, 11.5, 600, ev_col);
    chips.cut_left(6.0);

    if !item.all_day && item.end > item.start {
        let dur = span(item.end - item.start);
        let dw = (ui.p.measure(&dur, 11.5, 600) + 16.0).min(chips.w);
        if dw >= 32.0 {
            let dc = chips.cut_left(dw);
            ui.p.fill(dc, 8.0, c.track);
            ui.center(&dur, dc, 11.5, 600, c.dim);
            chips.cut_left(6.0);
        }
    }
    if ongoing {
        let nw = (ui.p.measure(tr("Now"), 11.0, 600) + 14.0).min(chips.w);
        if nw >= 28.0 {
            let nc = chips.cut_left(nw);
            ui.p.fill(nc, 8.0, ev_col);
            ui.center(tr("Now"), nc, 11.0, 600, c.on_accent);
        }
    }

    // Location row.
    if !item.place.is_empty() {
        a.cut_top(8.0);
        let pw = (a.w - 22.0).max(80.0);
        let ph = ui.p.shared().measure(&item.place, 12.5, 400, Some(pw)).1.clamp(18.0, 38.0);
        let mut loc = a.cut_top(ph);
        ui.p.icon(g::PLACE, rect(loc.x, loc.y + 1.0, 16.0, 16.0), 13.0, ev_col);
        loc.cut_left(22.0);
        ui.p.text(&item.place, loc, smooth_compose::TextStyle { size: 12.5, weight: 400, align: Align::Left, color: c.text, wrap: true });
    }

    // Recessed description card.
    if !item.description.is_empty() {
        a.cut_top(8.0);
        let desc = item.description.replace('\n', " ");
        let dw = (a.w - 20.0).max(80.0);
        let dh = ui.p.shared().measure(&desc, 12.0, 400, Some(dw)).1.clamp(18.0, 96.0);
        let dbox = a.cut_top(dh + 16.0);
        ui.p.fill(dbox, 10.0, if c.dark { Color::BLACK.alpha(0.22) } else { c.track });
        ui.p.text(&desc, dbox.inset(10.0, 8.0), smooth_compose::TextStyle { size: 12.0, weight: 400, align: Align::Left, color: c.dim, wrap: true });
    }

    // Bottom action bar.
    a.cut_top(10.0);
    let mut actions = a.cut_top(30.0);
    if !item.link.is_empty() {
        let meet = is_meeting_link(&item.link);
        let lbl = if meet { tr("Join meeting") } else { tr("Open in Calendar") };
        let gl = if meet { g::CAMERA } else { g::GLOBE };
        let bw = (ui.p.measure(lbl, 12.0, 600) + 40.0).clamp(108.0, 180.0).min(actions.w);
        ui.button(actions.cut_left(bw), Some(gl), lbl, Kind::Primary, Act::Url(item.link.clone()));
        actions.cut_left(8.0);
    }
    let copy_text = [item.title.as_str(), when.as_str(), item.place.as_str(), item.link.as_str()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
    let cw = (ui.p.measure(tr("Copy"), 12.0, 600) + 34.0).clamp(68.0, 100.0).min(actions.w);
    ui.button(actions.cut_left(cw), Some(g::COPY), tr("Copy"), Kind::Normal, Act::Copy(copy_text));
    if let Some(k) = item.own {
        let dr = actions.cut_right(30.0).center(28.0, 28.0);
        ui.icon_button(dr, g::DELETE, tr("Delete"), Act::EventDelete(k));
    }
}

/// Short time-of-day greeting without appending the user's name so it never truncates on the Dashboard.
fn short_greeting(now: i64) -> &'static str {
    match minutes(now) / 60 {
        5..12 => tr("Good morning"),
        12..18 => tr("Good afternoon"),
        _ => tr("Good evening"),
    }
}

/// Unified 1-click segmented navigation pill bar shared across Today, Calendar, To do, Notes, and Tools.
/// `active`: 0 = Today, 1 = Calendar, 2 = To do, 3 = Notes, 4 = Tools.
pub fn draw_hub_nav(ui: &mut Ui, mut row: Rect, active: u8) {
    let (st, c) = (ui.st, ui.c);
    let tk = super::look::tokens(&c, st.cfg.look.style_for(smooth_core::config::LookPanel::Home));

    // Right utility icons: Look Studio + optional Update available indicator
    let look_b = row.cut_right(32.0).center(30.0, 30.0);
    ui.p.circle(look_b.cx(), look_b.cy(), 15.0, tk.card);
    ui.p.icon(g::BRUSH, look_b, 13.5, c.dim);
    ui.spot(look_b, tr("Look"), 15.0, Act::Open(What::Quick(Quick::Look))).tip = Some(tr("Look").into());
    if let Some(r) = st.update.newer() {
        row.cut_right(6.0);
        let up_b = row.cut_right(30.0).center(28.0, 28.0);
        ui.p.circle(up_b.cx(), up_b.cy(), 14.0, c.accent.alpha(0.20));
        ui.p.icon(g::DOWNLOAD, up_b, 13.0, c.accent);
        ui.spot(up_b, &tr("Update to {}").replace("{}", &r.version.to_string()), 14.0, Act::Open(What::Update));
    }
    row.cut_right(8.0);

    // Segmented capsule holding all 5 primary views — 1 click from anywhere!
    let capsule = row;
    ui.p.fill(capsule, 13.0, tk.card);
    if tk.hairline {
        ui.p.stroke(capsule, 13.0, 1.0, c.track);
    }
    let cal_has_today = !st.agenda(st.today()).is_empty();
    let items: [(&str, Act, bool); 5] = [
        (tr("Today"), Act::HomeMode(HomeMode::Dashboard), false),
        (tr("Calendar"), Act::HomeMode(HomeMode::Calendar), cal_has_today),
        (tr("To do"), Act::HomeMode(HomeMode::Reminders), false),
        (tr("Notes"), Act::Open(What::Notes), false),
        (tr("Tools"), Act::HomeMode(HomeMode::Tools), false),
    ];
    let cols = capsule.inset(3.0, 3.0).columns(5, 3.0);
    for (idx, ((label, act, dot), seg)) in items.into_iter().zip(cols).enumerate() {
        let on = idx as u8 == active;
        if on {
            let pill_bg = if tk.style == smooth_core::config::PanelStyle::Poster { tk.accent } else { c.raised };
            ui.p.fill(seg, 10.0, pill_bg);
        }
        let fg = if on {
            if tk.style == smooth_core::config::PanelStyle::Poster {
                rgb(0x111216)
            } else {
                c.text
            }
        } else {
            c.dim
        };
        ui.center(label, seg, 11.5, if on { 700 } else { 500 }, fg);
        if dot && !on {
            ui.p.circle(seg.right() - 6.0, seg.y + 6.0, 2.0, tk.accent);
        }
        ui.spot(seg, label, 10.0, act).role = Role::Radio(on);
    }
}

/// Hobabi Today Command Hub: 1-click navigation, live interactive Agenda + Week Strip, compact Focus pill,
/// sleek Media banner, inline-editable To do card, and slim System & Devices footer.
fn draw_dashboard(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let tk = super::look::tokens(&c, st.cfg.look.style_for(smooth_core::config::LookPanel::Home));
    let today = st.today();
    let sel = st.day;
    let jalali = st.cfg.general.calendar.is_jalali();
    let dual = st.cfg.general.calendar.is_dual();
    let has_media = st.cfg.home.media && st.track.is_some();
    let (max_ev, max_todo) = dashboard_caps(ui.ctx, has_media);

    let mut a = ui.p.area().inset(PAD, 14.0);
    let mut ord = 0u8;

    // 0. Unified 1-click Top Segmented Nav Bar
    let nav = a.cut_top(34.0);
    ui.stagger(nav, ord);
    ord += 1;
    draw_hub_nav(ui, nav, 0);
    a.cut_top(12.0);

    // 1. Editorial Hero Strip: Clock | Greeting + Date | Compact Interactive Focus Pill
    let mut hero = a.cut_top(44.0);
    ui.stagger(hero, ord);
    ord += 1;
    a.cut_top(10.0);

    // Interactive Focus Pill on the right (replaces the bulky 168px timer box!)
    let orange = if tk.style == smooth_core::config::PanelStyle::Graphite || tk.style == smooth_core::config::PanelStyle::Glow { tk.accent } else { rgb(0xf59e0b) };
    let running = st.timer.as_ref().is_some_and(|t| t.paused.is_none());
    let (t_frac, t_label) = match &st.timer {
        Some(t) => {
            let left = t.left().as_secs() as i64;
            let f = if t.total > 0 { (left as f32 / t.total as f32).clamp(0.0, 1.0) } else { 0.0 };
            (f, countdown(left))
        }
        None => (0.78, countdown(st.cfg.home.focus_minutes * 60)),
    };
    if st.timer.is_some() {
        let stop_b = hero.cut_right(26.0).center(24.0, 24.0);
        ui.p.circle(stop_b.cx(), stop_b.cy(), 12.0, tk.card);
        ui.p.icon(g::CLOSE, stop_b, 10.0, c.dim);
        ui.spot(stop_b, tr("Stop"), 12.0, Act::TimerStop).tip = Some(tr("Stop").into());
        hero.cut_right(4.0);
    }
    let focus_w = if st.timer.is_some() { 104.0 } else { 98.0 };
    let focus_pill = hero.cut_right(focus_w).center(focus_w, 34.0);
    ui.p.fill(focus_pill, 17.0, if running { orange.alpha(0.22) } else { tk.card });
    if running || tk.hairline {
        ui.p.stroke(focus_pill, 17.0, 1.0, if running { orange.alpha(0.55) } else { c.track });
    }
    let mut fp = focus_pill.inset(8.0, 0.0);
    let ring_r = fp.cut_left(22.0);
    ui.p.ring(ring_r.cx(), ring_r.cy(), 9.0, 2.2, t_frac, orange, c.track);
    ui.p.icon(if running { g::PAUSE } else { g::PLAY }, ring_r, 8.0, orange);
    fp.cut_left(6.0);
    ui.text(&t_label, fp, 13.0, 700, if running { orange } else { c.text });
    let focus_act = if st.timer.is_some() { Act::TimerPause } else { Act::Focus };
    ui.spot(focus_pill, if running { tr("Pause") } else { tr("Focus") }, 17.0, focus_act).tip = Some(tr("Focus").into());
    hero.cut_right(10.0);

    // Clock + subtle vertical divider + Greeting & Date
    let time = st.clock(minutes(st.now));
    let tw = ui.p.measure(&time, 29.0, 700) + 6.0;
    ui.text(&time, hero.cut_left(tw), 29.0, 700, c.text);
    hero.cut_left(6.0);
    ui.p.fill(rect(hero.x, hero.y + 8.0, 1.0, hero.h - 16.0), 0.5, c.track);
    hero.cut_left(10.0);
    ui.text(short_greeting(st.now), rect(hero.x, hero.y + 3.0, hero.w, 19.0), 13.5, 600, c.text);
    let date_str = if dual {
        format!("{} · {} {}", jalali_long_date(today), short_greg_month(today.m), today.d)
    } else if jalali {
        jalali_long_date(today)
    } else {
        capital(&long_date(today))
    };
    ui.text(&date_str, rect(hero.x, hero.y + 23.0, hero.w, 16.0), 11.5, 400, c.dim);

    // 2. Unified Interactive Agenda Card (Week Strip + Day's Live Schedule + Natural-Language Quick-Add)
    if st.cfg.home.calendar {
        let day_events = st.agenda(sel);
        let shown_ev = day_events.len().min(max_ev);
        let ev_h = if shown_ev == 0 { 36.0 } else { shown_ev as f32 * 38.0 + (shown_ev - 1) as f32 * 4.0 };
        let card_h = 20.0 + 61.0 + 26.0 + ev_h + 6.0 + 32.0;
        let card = a.cut_top(card_h);
        ui.stagger(card, ord);
        ord += 1;
        a.cut_top(10.0);

        ui.p.fill(card, tk.radius, tk.card);
        if tk.hairline {
            ui.p.stroke(card, tk.radius, 1.0, c.track);
        }
        let mut inner = card.inset(12.0, 10.0);

        // 7-day Interactive Week Strip (clicking ANY day shows that day's schedule right below in 1 click!)
        let week_r = inner.cut_top(48.0);
        let start = if jalali { sel.week_start_day(5) } else { sel.week_start(st.cfg.general.week_starts_monday) };
        for (i, r) in week_r.columns(7, 4.0).into_iter().enumerate() {
            let d = start.add(i as i64);
            let is_sel = d == sel;
            let is_today = d == today;
            if is_sel {
                let pill_col = if tk.style == smooth_core::config::PanelStyle::Graphite || tk.style == smooth_core::config::PanelStyle::Poster { tk.accent } else { rgb(0xf8fafc) };
                ui.p.fill(r, 12.0, pill_col);
            } else if is_today {
                ui.p.stroke(r, 12.0, 1.3, tk.accent);
            }
            let wd = if jalali { jalali_weekday_short(d.weekday()).to_string() } else { weekday_short(d.weekday()).to_string() };
            let day_num = if jalali { persian_digits(&d.to_jalali().d.to_string()) } else { d.d.to_string() };
            let fg = if is_sel { rgb(0x111216) } else { c.text };
            let wd_fg = if is_sel { rgb(0x374151) } else { c.dim };
            ui.center(&wd, rect(r.x, r.y + 3.0, r.w, 13.0), 9.5, 500, wd_fg);
            ui.center(&day_num, rect(r.x, r.y + 16.0, r.w, 18.0), 13.0, 700, fg);
            // Colored event dots under each day (up to 3)
            let evs = st.agenda(d);
            if !evs.is_empty() {
                let n = evs.len().min(3);
                let dot_y = r.bottom() - 5.5;
                let span_w = (n as f32 - 1.0) * 6.0;
                let x0 = r.cx() - span_w * 0.5;
                for (di, ev) in evs.iter().take(3).enumerate() {
                    let dc = if is_sel { rgb(0x111216).alpha(0.65) } else { ev.color.unwrap_or(tk.accent) };
                    ui.p.circle(x0 + di as f32 * 6.0, dot_y, 2.0, dc);
                }
            }
            ui.spot(r, &day_num, 12.0, Act::Day(d));
        }

        inner.cut_top(6.0);
        ui.p.fill(inner.cut_top(1.0), 0.0, c.track.alpha(0.55));
        inner.cut_top(6.0);

        // Schedule header: live status ("Free after 17:00" / "Free all day") + Today jump + Month button
        let mut sh = inner.cut_top(22.0);
        inner.cut_top(4.0);
        let month_lbl = format!("{} ›", tr("Calendar"));
        let mw = ui.p.measure(&month_lbl, 11.0, 600) + 12.0;
        let mb = sh.cut_right(mw);
        ui.right(&month_lbl, mb, 11.0, 600, tk.accent);
        ui.spot(mb, tr("Calendar"), 8.0, Act::HomeMode(HomeMode::Calendar));
        if sel != today {
            sh.cut_right(4.0);
            let tw = ui.p.measure(tr("Today"), 10.5, 600) + 12.0;
            let tb = sh.cut_right(tw).center(tw, 20.0);
            ui.p.fill(tb, 7.0, c.raised);
            ui.center(tr("Today"), tb, 10.5, 600, c.text);
            ui.spot(tb, tr("Today"), 7.0, Act::Day(today));
        }
        let last_end_min = day_events.iter().filter(|e| !e.all_day && e.end > e.start).map(|e| minutes(e.end)).max();
        let day_tag = if sel == today {
            String::new()
        } else if jalali {
            format!("{} · ", jalali_long_date(sel))
        } else {
            format!("{} {} · ", short_greg_month(sel.m), sel.d)
        };
        let status_txt = match (day_events.len(), last_end_min) {
            (0, _) => format!("{day_tag}{}", tr("Free all day")),
            (n, Some(end_m)) if n > max_ev => format!("{day_tag}+{more} · {} {}", tr("Free after"), st.clock(end_m), more = n - max_ev),
            (n, Some(end_m)) => format!("{day_tag}{n} · {} {}", tr("Free after"), st.clock(end_m)),
            (n, None) => format!("{day_tag}{n} · {}", tr("All day")),
        };
        ui.p.circle(sh.x + 4.0, sh.cy(), 3.5, if day_events.is_empty() { tk.secondary } else { tk.accent });
        sh.cut_left(13.0);
        ui.text(&status_txt, sh, 11.5, 600, c.dim);

        // Events list (or calm single-line empty state)
        if day_events.is_empty() {
            let empty_r = inner.cut_top(36.0);
            ui.center(tr("Nothing scheduled"), empty_r, 12.0, 400, c.faint);
        } else {
            for (ei, ev) in day_events.iter().take(max_ev).enumerate() {
                if ei > 0 {
                    inner.cut_top(4.0);
                }
                let row = inner.cut_top(38.0);
                let col = ev.color.unwrap_or(tk.accent);
                let row_bg = if c.dark { rgb(0xffffff).alpha(0.045) } else { rgb(0x000000).alpha(0.035) };
                ui.p.fill(row, 11.0, row_bg);
                let mut ri = row.inset(8.0, 3.0);
                let bar_slot = ri.cut_left(8.0);
                ui.p.fill(rect(bar_slot.x + 1.0, bar_slot.y + 3.0, 3.2, bar_slot.h - 6.0), 1.6, col);
                ri.cut_left(6.0);
                let t_lbl = if ev.all_day { tr("All day").to_string() } else { st.clock(minutes(ev.start)) };
                let tw = ui.p.measure(&t_lbl, 11.5, 600) + 8.0;
                ui.right(&t_lbl, ri.cut_right(tw), 11.5, 600, c.dim);
                if !ev.link.is_empty() {
                    ui.p.icon(g::GLOBE, ri.cut_right(18.0), 11.5, tk.accent);
                }
                if ev.place.is_empty() {
                    ui.text(&ev.title, ri, 12.5, 600, c.text);
                } else {
                    ui.text(&ev.title, rect(ri.x, ri.y + 1.0, ri.w, 16.0), 12.5, 600, c.text);
                    ui.text(&ev.place, rect(ri.x, ri.y + 17.0, ri.w, 14.0), 10.5, 400, c.dim);
                }
                let act = if !ev.link.is_empty() { Act::Url(ev.link.clone()) } else { Act::HomeMode(HomeMode::Calendar) };
                ui.spot(row, &ev.title, 11.0, act);
            }
        }

        // Inline natural-language quick-add right inside Today!
        inner.cut_top(6.0);
        let mut qa = inner.cut_top(32.0);
        let draft = st.draft(Field::Agenda).trim();
        if let Some(parsed) = smooth_core::quickadd::parse(draft, today, sel) {
            let day_lbl = if parsed.day == today {
                tr("Today").to_string()
            } else if parsed.day == today.add(1) {
                tr("Tomorrow").to_string()
            } else if jalali {
                persian_digits(&parsed.day.to_jalali().d.to_string())
            } else {
                format!("{} {}", short_greg_month(parsed.day.m), parsed.day.d)
            };
            let badge = match parsed.minutes {
                Some(m) => format!("{day_lbl} {}", st.clock(m)),
                None => day_lbl,
            };
            let bw = (ui.p.measure(&badge, 10.5, 600) + 16.0).min(118.0);
            let br = qa.cut_right(bw).center(bw, 26.0);
            ui.p.fill(br, 9.0, tk.accent.alpha(0.22));
            ui.center(&badge, br, 10.5, 600, tk.accent);
            ui.spot(br, &badge, 9.0, Act::Submit(Field::Agenda));
            qa.cut_right(6.0);
        }
        ui.field(qa, Field::Agenda, tr("Dentist 16:00"), Some(g::ADD), 11.5);
    }

    // 3. Sleek Compact Live Media Strip (ONLY when playing — 68px tall, clicks open Full-Bleed Music Player!)
    if has_media {
        if let Some(t) = &st.track {
            let card = a.cut_top(68.0);
            ui.stagger(card, ord);
            ord += 1;
            a.cut_top(10.0);
            let tint = music_color(st);
            ui.p.fill_gradient(card, tk.radius.min(18.0), &[(0.0, tint.alpha(0.26)), (1.0, tint.alpha(0.08))], true);
            if tk.hairline {
                ui.p.stroke(card, tk.radius.min(18.0), 1.0, c.track);
            }
            let mut inner = card.inset(10.0, 8.0);
            let bar = inner.cut_bottom(3.5);
            inner.cut_bottom(5.0);

            let cov = inner.cut_left(44.0).center(44.0, 44.0);
            match &st.cover {
                Some(k) => ui.p.image(&k.1, cov, 10.0, 1.0),
                None => {
                    ui.p.fill(cov, 10.0, c.track);
                    ui.picture(&IconRef::App(t.app.clone()), cov.center(24.0, 24.0));
                }
            }
            ui.spot(cov, tr("Music"), 10.0, Act::HomeMode(HomeMode::Music));
            inner.cut_left(10.0);

            let next_b = inner.cut_right(26.0).center(24.0, 24.0);
            inner.cut_right(4.0);
            let play_b = inner.cut_right(34.0).center(34.0, 34.0);
            inner.cut_right(4.0);
            let prev_b = inner.cut_right(26.0).center(24.0, 24.0);
            ui.icon_button(prev_b, g::PREV, tr("Previous"), Act::Media(smooth_platform::media::Cmd::Prev));
            ui.p.circle(play_b.cx(), play_b.cy(), 17.0, rgb(0xf8fafc));
            ui.p.icon(if t.playing { g::PAUSE } else { g::PLAY }, play_b, 14.0, rgb(0x111216));
            ui.spot(play_b, if t.playing { tr("Pause") } else { tr("Play") }, 17.0, Act::Media(smooth_platform::media::Cmd::Toggle));
            ui.icon_button(next_b, g::NEXT, tr("Next"), Act::Media(smooth_platform::media::Cmd::Next));
            inner.cut_right(6.0);

            ui.text(&t.title, rect(inner.x, inner.y + 4.0, inner.w, 18.0), 13.5, 700, c.text);
            ui.text(&t.artist, rect(inner.x, inner.y + 23.0, inner.w, 15.0), 11.5, 400, c.dim);
            ui.spot(inner, &t.title, 10.0, Act::HomeMode(HomeMode::Music));

            // Razor-thin seek bar along the bottom edge
            let pos = t.now();
            let frac = if t.duration > 0.0 { (pos / t.duration).clamp(0.0, 1.0) as f32 } else { 0.0 };
            if tk.segmented {
                let segs = 36usize;
                let lit = (frac * segs as f32).round() as usize;
                for (i, seg) in bar.columns(segs, 2.0).into_iter().enumerate() {
                    ui.p.fill(seg, 1.5, if i < lit { tk.accent } else { c.track });
                }
            } else {
                ui.p.fill(bar, 1.75, c.track);
                if frac > 0.0 {
                    ui.p.fill(rect(bar.x, bar.y, bar.w * frac, bar.h), 1.75, if tk.style == smooth_core::config::PanelStyle::Poster { tk.accent } else { rgb(0xf8fafc) });
                }
            }
            let s = ui.spot(bar.inset(0.0, -4.0), tr("Seek"), 4.0, Act::Slide(Slide::Seek));
            s.role = Role::Slider;
            s.value = frac;
            s.glow = None;
        }
    }

    // 4. Live To do Card (1-click checkable circles + inline quick-add right on Today!)
    if st.cfg.home.todo {
        let (active, _) = collect_todos(st);
        let n_t = active.len().min(max_todo);
        let list_h = if n_t == 0 { 26.0 } else { n_t as f32 * 28.0 };
        let card_h = 20.0 + 24.0 + list_h + 6.0 + 32.0;
        let card = a.cut_top(card_h);
        ui.stagger(card, ord);
        ord += 1;
        a.cut_top(10.0);

        ui.p.fill(card, tk.radius, tk.card);
        if tk.hairline {
            ui.p.stroke(card, tk.radius, 1.0, c.track);
        }
        let mut inner = card.inset(12.0, 10.0);
        let mut th = inner.cut_top(20.0);
        inner.cut_top(4.0);
        ui.p.circle(th.x + 5.0, th.cy(), 4.0, tk.secondary);
        th.cut_left(14.0);
        let all_lbl = if active.len() > max_todo { format!("+{} ›", active.len() - max_todo) } else { format!("{} ›", tr("All")) };
        let aw = ui.p.measure(&all_lbl, 11.0, 600) + 12.0;
        let ab = th.cut_right(aw);
        ui.right(&all_lbl, ab, 11.0, 600, tk.accent);
        ui.spot(ab, tr("To do"), 8.0, Act::HomeMode(HomeMode::Reminders));
        let title_str = if active.is_empty() { tr("To do").to_string() } else { format!("{} · {}", tr("To do"), active.len()) };
        ui.text(&title_str, th, 12.0, 600, c.text);

        if active.is_empty() {
            ui.center(tr("All clear"), inner.cut_top(26.0), 11.5, 400, c.faint);
        } else {
            for row in active.into_iter().take(max_todo) {
                let mut rr = inner.cut_top(28.0);
                let chk = rr.cut_left(22.0).center(15.0, 15.0);
                ui.p.ring(chk.cx(), chk.cy(), 6.5, 1.5, 1.0, c.dim, c.dim);
                ui.spot(chk.inset(-3.0, -3.0), tr("Mark done"), 8.0, row.toggle_act);
                rr.cut_left(6.0);
                ui.text(row.title, rr, 12.5, 500, c.text);
            }
        }
        inner.cut_top(6.0);
        let add_box = inner.cut_top(32.0);
        ui.field(add_box, Field::Todo, tr("Add a to-do"), Some(g::ADD), 11.5);
    }

    // 5. Ultra-Slim System & Devices Footer Pill Strip (34px single row — zero vertical bloat!)
    let foot = a.cut_top(34.0);
    ui.stagger(foot, ord);
    let mem_frac = if st.stats.mem_total > 0 { st.stats.mem_used as f32 / st.stats.mem_total as f32 } else { 0.0 };
    let mem_txt = format!("{} {}%", tr("Memory"), (mem_frac * 100.0).round() as u32);
    let (disk_frac, disk_txt) = st
        .stats
        .disks
        .first()
        .map(|d| {
            let used = if d.total > 0 { 1.0 - (d.free as f32 / d.total as f32) } else { 0.0 };
            (used, format!("{:.0} GB {}", d.free as f64 / 1_073_741_824.0, tr("Free")))
        })
        .unwrap_or((0.0, format!("— {}", tr("Free"))));
    let bt_dev = st.net.devices.iter().find(|d| d.connected && d.battery.is_some());
    let n_pills = if bt_dev.is_some() { 3 } else { 2 };
    let cols = foot.columns(n_pills, 8.0);

    let draw_mini_pill = |ui: &mut Ui, r: Rect, frac: f32, col: Color, label: &str, act: Act| {
        ui.p.fill(r, 12.0, tk.card);
        if tk.hairline {
            ui.p.stroke(r, 12.0, 1.0, c.track);
        }
        let mut pi = r.inset(9.0, 0.0);
        let ring_r = pi.cut_left(16.0);
        ui.p.ring(ring_r.cx(), ring_r.cy(), 6.5, 2.1, frac.clamp(0.0, 1.0), col, c.track);
        pi.cut_left(6.0);
        ui.text(label, pi, 11.0, 600, c.text);
        ui.spot(r, label, 12.0, act);
    };
    draw_mini_pill(ui, cols[0], mem_frac, tk.accent, &mem_txt, Act::Open(What::Widget(Island::Memory)));
    draw_mini_pill(ui, cols[1], disk_frac, tk.secondary, &disk_txt, Act::Open(What::Widget(Island::Disk)));
    if let Some(d) = bt_dev {
        let pct = d.battery.unwrap_or(0);
        let col = if pct <= 20 { c.warn } else { tk.secondary };
        let short_name: String = d.name.chars().take(9).collect();
        let lbl = format!("{short_name} {pct}%");
        draw_mini_pill(ui, cols[2], pct as f32 / 100.0, col, &lbl, Act::Open(What::Quick(Quick::Bluetooth)));
    }
}

/// Full-bleed album-art Music player (edge-to-edge cover art + vertical dark scrim + crisp controls).
fn draw_full_music(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let full = ui.p.area();
    let tint = music_color(st);
    let dark_base = rgb(((tint.r * 0.16).clamp(0.04, 0.19) * 255.0) as u32 * 0x10000 + ((tint.g * 0.14).clamp(0.04, 0.17) * 255.0) as u32 * 0x100 + ((tint.b * 0.15).clamp(0.05, 0.19) * 255.0) as u32);

    // 1. Ambient cover glow + crisp hero cover across top 68%
    ui.p.fill(full, 22.0, dark_base);
    if let Some(k) = &st.cover {
        ui.p.image(&k.1, full, 22.0, 0.16);
        let art_box = rect(full.x, full.y, full.w, full.h * 0.68);
        ui.p.image(&k.1, art_box, 22.0, 1.0);
    } else if let Some(t) = &st.track {
        let art_box = rect(full.x, full.y, full.w, full.h * 0.54);
        ui.p.fill_gradient(art_box, 22.0, &[(0.0, tint.alpha(0.55)), (1.0, dark_base)], false);
        ui.picture(&IconRef::App(t.app.clone()), art_box.center(88.0, 88.0));
    }
    // 2. Multi-stop vertical scrim hitting 0.99 solid at 0.61 (above art_box bottom at 0.68 -> zero seam!)
    ui.p.fill_gradient(
        full,
        22.0,
        &[
            (0.0, rgb(0x000000).alpha(0.30)),
            (0.22, rgb(0x000000).alpha(0.0)),
            (0.40, dark_base.alpha(0.36)),
            (0.52, dark_base.alpha(0.84)),
            (0.61, dark_base.alpha(0.99)),
            (0.74, dark_base.alpha(0.96)),
            (1.0, dark_base.alpha(0.94)),
        ],
        false,
    );

    let mut a = full.inset(20.0, 18.0);
    // Floating circular back pill (left) + playing app pill (right)
    let mut top_row = a.cut_top(34.0);
    let back_btn = top_row.cut_left(34.0);
    ui.p.circle(back_btn.cx(), back_btn.cy(), 16.0, rgb(0x000000).alpha(0.42));
    ui.p.icon(g::LEFT, back_btn, 13.0, rgb(0xf8fafc));
    ui.spot(back_btn, tr("Back"), 16.0, Act::HomeMode(HomeMode::Dashboard));

    let Some(t) = &st.track else {
        ui.empty(a, g::HEADPHONES, tr("Nothing playing"), "");
        return;
    };

    let app_name = st.app_name(&t.app);
    if !app_name.is_empty() {
        let pw = (ui.p.measure(&app_name, 11.0, 600) + 22.0).min(150.0);
        let pill = top_row.cut_right(pw).center(pw, 26.0);
        ui.p.fill(pill, 13.0, rgb(0x000000).alpha(0.42));
        ui.center(&app_name, pill, 11.0, 600, rgb(0xf8fafc).alpha(0.9));
        ui.spot(pill, &app_name, 13.0, Act::App(t.app.clone()));
    }

    // Push controls cleanly into the lower half over the seamless scrim
    let bottom_h = 232.0;
    let spacer = (a.h - bottom_h).max(12.0);
    a.cut_top(spacer);

    let fg = rgb(0xf8fafc);
    let dim = rgb(0xf8fafc).alpha(0.68);
    let track_bg = rgb(0xf8fafc).alpha(0.24);

    // Title & Artist
    ui.text(&t.title, a.cut_top(26.0), 19.5, 700, fg);
    ui.text(&t.artist, a.cut_top(20.0), 13.0, 400, dim);
    a.cut_top(16.0);

    // Sleek 4px seek bar + timestamps
    let pos = t.now();
    let frac = if t.duration > 0.0 { (pos / t.duration).clamp(0.0, 1.0) as f32 } else { 0.0 };
    let bar = a.cut_top(4.5);
    ui.p.fill(bar, 2.25, track_bg);
    if frac > 0.0 {
        ui.p.fill(rect(bar.x, bar.y, bar.w * frac, bar.h), 2.25, fg);
    }
    let s = ui.spot(bar.inset(0.0, -7.0), tr("Seek"), 4.0, Act::Slide(Slide::Seek));
    s.role = Role::Slider;
    s.value = frac;
    s.glow = None;
    a.cut_top(7.0);

    let mut times = a.cut_top(16.0);
    ui.text(&countdown(pos as i64), times.cut_left(64.0), 11.0, 500, dim);
    if t.duration > 0.0 {
        let rem = (t.duration - pos).max(0.0) as i64;
        ui.right(&format!("-{}", countdown(rem)), times.cut_right(64.0), 11.0, 500, dim);
    }
    a.cut_top(14.0);

    // Bold minimalist transport controls: Prev / Play-Pause / Next (no heavy white circle)
    let ctrl = a.cut_top(46.0);
    let mid_btn = ctrl.center(46.0, 46.0);
    let prev_btn = rect(mid_btn.x - 68.0, mid_btn.y + 3.0, 40.0, 40.0);
    let next_btn = rect(mid_btn.right() + 28.0, mid_btn.y + 3.0, 40.0, 40.0);
    ui.p.icon(g::PREV, prev_btn, 22.0, fg);
    ui.spot(prev_btn, tr("Previous"), 20.0, Act::Media(smooth_platform::media::Cmd::Prev));
    ui.p.icon(if t.playing { g::PAUSE } else { g::PLAY }, mid_btn, 28.0, fg);
    ui.spot(mid_btn, if t.playing { tr("Pause") } else { tr("Play") }, 23.0, Act::Media(smooth_platform::media::Cmd::Toggle));
    ui.p.icon(g::NEXT, next_btn, 22.0, fg);
    ui.spot(next_btn, tr("Next"), 20.0, Act::Media(smooth_platform::media::Cmd::Next));
    a.cut_top(16.0);

    // Per-app volume control when the active player has an audio session, else System volume!
    let app_low = t.app.to_ascii_lowercase();
    let app_sess = st
        .sound
        .sessions
        .iter()
        .find(|s| {
            !s.exe.is_empty()
                && (s.exe.to_ascii_lowercase().contains(&app_low) || app_low.contains(&std::path::Path::new(&s.exe).file_stem().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase()))
        })
        .or_else(|| st.sound.sessions.iter().find(|s| s.playing && !s.exe.is_empty()));

    let (vol, muted, mute_act, vol_slide, vol_label) = if let Some(sess) = app_sess {
        (
            if sess.muted { 0.0 } else { sess.volume.clamp(0.0, 1.0) },
            sess.muted,
            Act::MuteApp(sess.exe.clone(), !sess.muted),
            Slide::App(sess.exe.clone()),
            format!("{} · {}%", app_name, (sess.volume * 100.0).round() as u32),
        )
    } else {
        (if st.sound.muted { 0.0 } else { st.sound.volume.clamp(0.0, 1.0) }, st.sound.muted, Act::Mute, Slide::Volume, format!("{}%", (st.sound.volume * 100.0).round() as u32))
    };

    let mut vol_row = a.cut_top(24.0);
    let mute_r = vol_row.cut_left(22.0);
    ui.p.icon(if muted { g::MUTE } else { g::VOLUME[1] }, mute_r, 13.0, dim);
    ui.spot(mute_r, tr("Mute"), 10.0, mute_act);
    let hi_r = vol_row.cut_right(22.0);
    ui.p.icon(g::VOLUME[3], hi_r, 13.0, dim);
    let vbar_area = vol_row.inset(8.0, 0.0);
    let vbar = rect(vbar_area.x, vbar_area.cy() - 2.0, vbar_area.w, 4.0);
    ui.p.fill(vbar, 2.0, track_bg);
    if vol > 0.0 {
        ui.p.fill(rect(vbar.x, vbar.y, vbar.w * vol, vbar.h), 2.0, fg);
    }
    let vs = ui.spot(vbar_area, &vol_label, 6.0, Act::Slide(vol_slide));
    vs.role = Role::Slider;
    vs.value = vol;
    vs.glow = None;
    vs.tip = Some(vol_label);
    a.cut_top(14.0);

    // Bottom 4-button icon toolbar: Open player / Sound output & mixer / Dashboard / Tools
    let bar_cols = a.cut_top(28.0).columns(4, 8.0);
    for (r, gl, lbl, act) in [
        (bar_cols[0], g::WINDOW, tr("Open"), Act::App(t.app.clone())),
        (bar_cols[1], g::HEADPHONES, tr("Sound"), Act::Open(What::Quick(Quick::Sound))),
        (bar_cols[2], g::HOME, tr("Today"), Act::HomeMode(HomeMode::Dashboard)),
        (bar_cols[3], g::APPS, tr("Tools"), Act::HomeMode(HomeMode::Tools)),
    ] {
        ui.p.icon(gl, r, 15.0, dim);
        ui.spot(r, lbl, 12.0, act).tip = Some(lbl.into());
    }
    let _ = c;
}

/// Poster Music Look: Bold vibrant coral-orange surface, huge dark title, giant black Play circle + peeking cover art.
fn draw_poster_music(ui: &mut Ui) {
    let st = ui.st;
    let full = ui.p.area();
    let coral = rgb(0xff7a3c);
    let ink = rgb(0x111216);
    ui.p.fill(full, 24.0, coral);

    let mut a = full.inset(20.0, 18.0);
    let back = a.cut_top(34.0).cut_left(34.0);
    ui.p.circle(back.cx(), back.cy(), 17.0, ink.alpha(0.14));
    ui.p.icon(g::LEFT, back, 13.0, ink);
    ui.spot(back, tr("Back"), 17.0, Act::HomeMode(HomeMode::Dashboard));

    let Some(t) = &st.track else {
        ui.empty(a, g::HEADPHONES, tr("Nothing playing"), "");
        return;
    };

    a.cut_top(12.0);
    ui.text(&t.title, a.cut_top(42.0), 34.0, 800, ink);
    ui.text(&t.artist, a.cut_top(22.0), 15.0, 500, ink.alpha(0.75));
    a.cut_top(24.0);

    // Middle row: Left giant black Play circle + 2 small circles below; Right peeking rounded album cover
    let mut mid = a.cut_top(196.0);
    let mut left = mid.cut_left(136.0);
    let play_r = left.cut_top(112.0).center(96.0, 96.0);
    ui.p.circle(play_r.cx(), play_r.cy(), 48.0, ink);
    ui.p.icon(if t.playing { g::PAUSE } else { g::PLAY }, play_r, 28.0, rgb(0xffffff));
    ui.spot(play_r, if t.playing { tr("Pause") } else { tr("Play") }, 48.0, Act::Media(smooth_platform::media::Cmd::Toggle));
    left.cut_top(14.0);
    let sm = left.cut_top(46.0).columns(2, 12.0);
    for (r, gl, lbl, cmd) in
        [(sm[0].center(44.0, 44.0), g::PREV, tr("Previous"), smooth_platform::media::Cmd::Prev), (sm[1].center(44.0, 44.0), g::NEXT, tr("Next"), smooth_platform::media::Cmd::Next)]
    {
        ui.p.circle(r.cx(), r.cy(), 22.0, ink.alpha(0.16));
        ui.p.icon(gl, r, 15.0, ink);
        ui.spot(r, lbl, 22.0, Act::Media(cmd));
    }
    mid.cut_left(14.0);
    let cov = rect(mid.x, mid.y + 8.0, mid.w + 20.0, 180.0);
    ui.p.clip(full);
    if let Some((_, bmp, _)) = &st.cover {
        ui.p.image(bmp, cov, 24.0, 1.0);
    } else {
        ui.p.fill_gradient(cov, 24.0, &[(0.0, rgb(0x3a243b)), (1.0, rgb(0x9a4c2a))], false);
        ui.p.icon(g::HEADPHONES, cov, 44.0, rgb(0xffffff).alpha(0.6));
    }
    ui.p.unclip();

    a.cut_top(16.0);
    let pos = t.now();
    let frac = if t.duration > 0.0 { (pos / t.duration).clamp(0.0, 1.0) as f32 } else { 0.0 };
    let bar = a.cut_top(6.0);
    ui.p.fill(bar, 3.0, ink.alpha(0.22));
    if frac > 0.0 {
        ui.p.fill(rect(bar.x, bar.y, (bar.w * frac).max(6.0), bar.h), 3.0, ink);
    }
    let seek = ui.spot(bar.inset(0.0, -6.0), tr("Seek"), 6.0, Act::Slide(Slide::Seek));
    seek.role = Role::Slider;
    seek.value = frac;
    a.cut_top(6.0);
    let mut times = a.cut_top(18.0);
    ui.text(&countdown(pos as i64), times.cut_left(64.0), 12.0, 600, ink.alpha(0.75));
    let rem = if t.duration > pos { format!("-{}", countdown((t.duration - pos) as i64)) } else { "0:00".into() };
    ui.right(&rem, times.cut_right(64.0), 12.0, 600, ink.alpha(0.75));

    a.cut_top(12.0);
    let foot = a.cut_top(34.0).columns(4, 8.0);
    for (r, gl, lbl, act) in [
        (foot[0], g::WINDOW, tr("Open"), Act::App(t.app.clone())),
        (foot[1], g::HEADPHONES, tr("Sound"), Act::Open(What::Quick(Quick::Sound))),
        (foot[2], g::HOME, tr("Today"), Act::HomeMode(HomeMode::Dashboard)),
        (foot[3], g::MORE, tr("Tools"), Act::HomeMode(HomeMode::Tools)),
    ] {
        ui.p.icon(gl, r, 16.0, ink.alpha(0.8));
        ui.spot(r, lbl, 10.0, act);
    }
}

/// Ink Music Look: Pure deep black surface, bold white title, interactive 38-bar coral waveform scrubber.
fn draw_ink_music(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let full = ui.p.area();
    let coral = rgb(0xff7a3c);
    ui.p.fill(full, 24.0, if c.dark { rgb(0x0b0c10) } else { c.solid });

    let mut a = full.inset(22.0, 18.0);
    let back = a.cut_top(30.0).cut_left(30.0);
    ui.icon_button(back, g::LEFT, tr("Back"), Act::HomeMode(HomeMode::Dashboard));

    let Some(t) = &st.track else {
        ui.empty(a, g::HEADPHONES, tr("Nothing playing"), "");
        return;
    };

    a.cut_top(8.0);
    ui.text(&t.title, a.cut_top(40.0), 32.0, 800, c.text);
    ui.text(&t.artist, a.cut_top(22.0), 14.5, 400, c.dim);
    a.cut_top(26.0);

    // 38-bar interactive waveform scrubber
    let pos = t.now();
    let frac = if t.duration > 0.0 { (pos / t.duration).clamp(0.0, 1.0) as f32 } else { 0.0 };
    let wave = a.cut_top(74.0);
    let bars = 38usize;
    let lit = (frac * bars as f32).round() as usize;
    let step = wave.w / bars as f32;
    let seed = t.title.bytes().fold(17u32, |acc, b| acc.wrapping_mul(31).wrapping_add(b as u32));
    for i in 0..bars {
        let phase = (i as f32 * 0.48 + (seed % 11) as f32).sin().abs();
        let env = (1.0 - ((i as f32 / (bars - 1) as f32) * 2.0 - 1.0).abs() * 0.45).clamp(0.25, 1.0);
        let live = if t.playing { st.levels[i % st.levels.len()] * 0.25 } else { 0.0 };
        let h = (wave.h * (0.18 + phase * 0.68 + live) * env).clamp(8.0, wave.h);
        let x = wave.x + i as f32 * step + 1.5;
        let col = if i < lit { coral } else { c.dim.alpha(0.32) };
        ui.p.fill(rect(x, wave.cy() - h * 0.5, (step - 3.0).max(2.5), h), 2.0, col);
    }
    let seek = ui.spot(wave, tr("Seek"), 12.0, Act::Slide(Slide::Seek));
    seek.role = Role::Slider;
    seek.value = frac;
    seek.glow = None;

    a.cut_top(12.0);
    let mut times = a.cut_top(18.0);
    ui.text(&countdown(pos as i64), times.cut_left(64.0), 12.0, 500, c.dim);
    let rem = if t.duration > pos { format!("-{}", countdown((t.duration - pos) as i64)) } else { "0:00".into() };
    ui.right(&rem, times.cut_right(64.0), 12.0, 500, c.dim);

    a.cut_top(12.0);
    let ctrl = a.cut_top(48.0).center(216.0, 48.0).columns(3, 12.0);
    for (r, gl, sz, lbl, cmd) in [
        (ctrl[0], g::PREV, 18.0, tr("Previous"), smooth_platform::media::Cmd::Prev),
        (ctrl[1], if t.playing { g::PAUSE } else { g::PLAY }, 24.0, if t.playing { tr("Pause") } else { tr("Play") }, smooth_platform::media::Cmd::Toggle),
        (ctrl[2], g::NEXT, 18.0, tr("Next"), smooth_platform::media::Cmd::Next),
    ] {
        ui.p.icon(gl, r, sz, c.text);
        ui.spot(r, lbl, 14.0, Act::Media(cmd));
    }

    a.cut_top(16.0);
    let foot = a.cut_top(32.0).columns(4, 8.0);
    for (r, gl, lbl, act) in [
        (foot[0], g::WINDOW, tr("Open"), Act::App(t.app.clone())),
        (foot[1], g::HEADPHONES, tr("Sound"), Act::Open(What::Quick(Quick::Sound))),
        (foot[2], g::HOME, tr("Today"), Act::HomeMode(HomeMode::Dashboard)),
        (foot[3], g::MORE, tr("Tools"), Act::HomeMode(HomeMode::Tools)),
    ] {
        ui.p.icon(gl, r, 15.0, c.dim);
        ui.spot(r, lbl, 10.0, act);
    }
}

/// Pebbles Music Look: Square cover + EQ bars on top, giant coral pill Play flanked by circular Prev/Next, progress & volume.
fn draw_pebbles_music(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let full = ui.p.area();
    let coral = rgb(0xff7a3c);
    let ink = rgb(0x111216);

    let mut a = full.inset(20.0, 18.0);
    let Some(t) = &st.track else {
        ui.icon_button(a.cut_top(30.0).cut_left(30.0), g::LEFT, tr("Back"), Act::HomeMode(HomeMode::Dashboard));
        ui.empty(a, g::HEADPHONES, tr("Nothing playing"), "");
        return;
    };

    // Top row: rounded square cover (with floating < back circle) + track title & live coral EQ bars
    let mut top = a.cut_top(124.0);
    let cov = top.cut_left(124.0);
    if let Some((_, bmp, _)) = &st.cover {
        ui.p.image(bmp, cov, 22.0, 1.0);
    } else {
        ui.p.fill_gradient(cov, 22.0, &[(0.0, rgb(0x4a2545)), (1.0, coral)], false);
        ui.p.icon(g::HEADPHONES, cov, 34.0, rgb(0xffffff).alpha(0.8));
    }
    let back = rect(cov.x + 8.0, cov.y + 8.0, 28.0, 28.0);
    ui.p.circle(back.cx(), back.cy(), 14.0, rgb(0x0b0c10).alpha(0.68));
    ui.p.icon(g::LEFT, back, 11.5, rgb(0xffffff));
    ui.spot(back, tr("Back"), 14.0, Act::HomeMode(HomeMode::Dashboard));

    top.cut_left(14.0);
    ui.text(&t.title, rect(top.x, top.y + 6.0, top.w, 26.0), 21.0, 700, c.text);
    ui.text(&t.artist, rect(top.x, top.y + 34.0, top.w, 18.0), 13.0, 400, c.dim);
    // Live 5-bar coral equalizer
    let eq_y = top.bottom() - 26.0;
    for i in 0..5 {
        let lv = if t.playing { st.levels[i % st.levels.len()].max(0.25 + (i % 3) as f32 * 0.2) } else { 0.2 };
        let bh = (22.0 * lv).clamp(5.0, 22.0);
        ui.p.fill(rect(top.x + i as f32 * 9.0, eq_y + (22.0 - bh), 4.5, bh), 2.2, coral);
    }

    a.cut_top(16.0);
    // Giant tactile Pebbles transport row: [Prev circle] [Giant Coral Pill Play] [Next circle]
    let mut mid = a.cut_top(72.0);
    let prev_r = mid.cut_left(72.0);
    let next_r = mid.cut_right(72.0);
    let play_r = mid.inset(10.0, 0.0);
    ui.p.circle(prev_r.cx(), prev_r.cy(), 36.0, c.card);
    ui.p.icon(g::PREV, prev_r, 18.0, c.text);
    ui.spot(prev_r, tr("Previous"), 36.0, Act::Media(smooth_platform::media::Cmd::Prev));

    ui.p.fill(play_r, 36.0, coral);
    ui.p.icon(if t.playing { g::PAUSE } else { g::PLAY }, play_r, 24.0, ink);
    ui.spot(play_r, if t.playing { tr("Pause") } else { tr("Play") }, 36.0, Act::Media(smooth_platform::media::Cmd::Toggle));

    ui.p.circle(next_r.cx(), next_r.cy(), 36.0, c.card);
    ui.p.icon(g::NEXT, next_r, 18.0, c.text);
    ui.spot(next_r, tr("Next"), 36.0, Act::Media(smooth_platform::media::Cmd::Next));

    a.cut_top(16.0);
    let pos = t.now();
    let frac = if t.duration > 0.0 { (pos / t.duration).clamp(0.0, 1.0) as f32 } else { 0.0 };
    let bar = a.cut_top(6.0);
    ui.p.fill(bar, 3.0, coral.alpha(0.22));
    if frac > 0.0 {
        ui.p.fill(rect(bar.x, bar.y, (bar.w * frac).max(6.0), bar.h), 3.0, coral);
    }
    let seek = ui.spot(bar.inset(0.0, -5.0), tr("Seek"), 6.0, Act::Slide(Slide::Seek));
    seek.role = Role::Slider;
    seek.value = frac;
    a.cut_top(5.0);
    let mut times = a.cut_top(16.0);
    ui.text(&countdown(pos as i64), times.cut_left(56.0), 11.5, 500, c.dim);
    let rem = if t.duration > pos { format!("-{}", countdown((t.duration - pos) as i64)) } else { "0:00".into() };
    ui.right(&rem, times.cut_right(56.0), 11.5, 500, c.dim);

    a.cut_top(12.0);
    let mut vol_row = a.cut_top(22.0);
    ui.p.icon(super::bar::volume_glyph(st), vol_row.cut_left(24.0), 14.0, c.dim);
    vol_row.cut_left(6.0);
    let v_val = if st.sound.muted { 0.0 } else { st.sound.volume };
    let v_bar = rect(vol_row.x, vol_row.cy() - 3.5, vol_row.w, 7.0);
    ui.p.fill(v_bar, 3.5, c.track);
    if v_val > 0.0 {
        ui.p.fill(rect(v_bar.x, v_bar.y, (v_bar.w * v_val).max(7.0), v_bar.h), 3.5, c.text);
    }
    let vs = ui.spot(vol_row, tr("Volume"), 8.0, Act::Slide(Slide::Volume));
    vs.role = Role::Slider;
    vs.value = v_val;

    a.cut_top(14.0);
    let foot = a.cut_top(30.0).columns(4, 8.0);
    for (r, gl, lbl, act) in [
        (foot[0], g::WINDOW, tr("Open"), Act::App(t.app.clone())),
        (foot[1], g::HEADPHONES, tr("Sound"), Act::Open(What::Quick(Quick::Sound))),
        (foot[2], g::HOME, tr("Today"), Act::HomeMode(HomeMode::Dashboard)),
        (foot[3], g::MORE, tr("Tools"), Act::HomeMode(HomeMode::Tools)),
    ] {
        ui.p.icon(gl, r, 15.0, c.dim);
        ui.spot(r, lbl, 10.0, act);
    }
}

/// Wide Vinyl / Turntable Music Look (Graphite / Pebbles / Poster / Bento / Deck):
/// album sleeve on left with a black vinyl LP disc peeking out + warm accent seek bar + bright lime Play button.
fn draw_vinyl_music(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let full = ui.p.area();
    let tint = music_color(st);
    let warm_bg = rgb(((tint.r * 0.22).clamp(0.08, 0.26) * 255.0) as u32 * 0x10000 + ((tint.g * 0.16).clamp(0.06, 0.20) * 255.0) as u32 * 0x100 + ((tint.b * 0.14).clamp(0.06, 0.20) * 255.0) as u32);
    ui.p.fill_gradient(full, 22.0, &[(0.0, warm_bg), (1.0, rgb(0x161212))], true);

    let mut a = full.inset(20.0, 20.0);
    let Some(t) = &st.track else {
        let back_btn = a.cut_top(30.0).cut_left(30.0);
        ui.icon_button(back_btn, g::LEFT, tr("Back"), Act::HomeMode(HomeMode::Dashboard));
        ui.empty(a, g::HEADPHONES, tr("Nothing playing"), "");
        return;
    };

    // Left: Vinyl sleeve + peeking black LP record with grooves & warm center label!
    let left = a.cut_left(248.0);
    let sleeve = rect(left.x, left.cy() - 92.0, 184.0, 184.0);
    let disc_cx = sleeve.right() - 10.0;
    let disc_cy = sleeve.cy();
    // Black vinyl LP + subtle groove rings + colored center label + spindle hole
    ui.p.circle(disc_cx, disc_cy, 86.0, rgb(0x0b0b0d));
    ui.p.ring(disc_cx, disc_cy, 74.0, 1.0, 1.0, rgb(0xffffff).alpha(0.08), rgb(0xffffff).alpha(0.08));
    ui.p.ring(disc_cx, disc_cy, 58.0, 1.0, 1.0, rgb(0xffffff).alpha(0.07), rgb(0xffffff).alpha(0.07));
    ui.p.ring(disc_cx, disc_cy, 44.0, 1.0, 1.0, rgb(0xffffff).alpha(0.06), rgb(0xffffff).alpha(0.06));
    ui.p.circle(disc_cx, disc_cy, 31.0, rgb(0xf08c5b));
    ui.p.circle(disc_cx, disc_cy, 5.0, rgb(0x0b0b0d));
    // Rounded album sleeve sitting on top of the left half of the vinyl
    match &st.cover {
        Some(k) => ui.p.image(&k.1, sleeve, 16.0, 1.0),
        None => {
            ui.p.fill(sleeve, 16.0, c.card);
            ui.picture(&IconRef::App(t.app.clone()), sleeve.center(64.0, 64.0));
        }
    }
    // Floating back pill tucked in top-left of album sleeve
    let back_btn = rect(sleeve.x + 10.0, sleeve.y + 10.0, 28.0, 28.0);
    ui.p.circle(back_btn.cx(), back_btn.cy(), 14.0, rgb(0x000000).alpha(0.45));
    ui.p.icon(g::LEFT, back_btn, 12.0, rgb(0xf8fafc));
    ui.spot(back_btn, tr("Back"), 14.0, Act::HomeMode(HomeMode::Dashboard));

    a.cut_left(14.0);
    let fg = rgb(0xf8fafc);
    let dim = rgb(0xf8fafc).alpha(0.66);
    let coral = rgb(0xf08c5b);
    let lime = rgb(0xd4f258);
    let track_bg = rgb(0xf8fafc).alpha(0.20);

    // Right: Title, Artist, coral Seek bar, Prev + Lime Play/Pause + Next, Volume, Bottom icons
    ui.text(&t.title, a.cut_top(26.0), 19.0, 700, fg);
    ui.text(&t.artist, a.cut_top(20.0), 13.0, 400, dim);
    a.cut_top(16.0);

    let pos = t.now();
    let frac = if t.duration > 0.0 { (pos / t.duration).clamp(0.0, 1.0) as f32 } else { 0.0 };
    let bar = a.cut_top(5.0);
    ui.p.fill(bar, 2.5, track_bg);
    if frac > 0.0 {
        ui.p.fill(rect(bar.x, bar.y, bar.w * frac, bar.h), 2.5, coral);
    }
    let s = ui.spot(bar.inset(0.0, -6.0), tr("Seek"), 4.0, Act::Slide(Slide::Seek));
    s.role = Role::Slider;
    s.value = frac;
    s.glow = None;
    a.cut_top(5.0);

    let mut ts = a.cut_top(16.0);
    ui.text(&countdown(pos as i64), ts.cut_left(58.0), 10.5, 500, dim);
    if t.duration > 0.0 {
        let rem = (t.duration - pos).max(0.0) as i64;
        ui.right(&format!("-{}", countdown(rem)), ts.cut_right(58.0), 10.5, 500, dim);
    }
    a.cut_top(10.0);

    let ctrl = a.cut_top(48.0);
    let mid_btn = ctrl.center(46.0, 46.0);
    let prev_btn = rect(mid_btn.x - 56.0, mid_btn.y + 5.0, 36.0, 36.0);
    let next_btn = rect(mid_btn.right() + 20.0, mid_btn.y + 5.0, 36.0, 36.0);
    ui.p.icon(g::PREV, prev_btn, 18.0, fg);
    ui.spot(prev_btn, tr("Previous"), 18.0, Act::Media(smooth_platform::media::Cmd::Prev));
    ui.p.circle(mid_btn.cx(), mid_btn.cy(), 23.0, lime);
    ui.p.icon(if t.playing { g::PAUSE } else { g::PLAY }, mid_btn, 18.0, rgb(0x14170a));
    ui.spot(mid_btn, if t.playing { tr("Pause") } else { tr("Play") }, 23.0, Act::Media(smooth_platform::media::Cmd::Toggle));
    ui.p.icon(g::NEXT, next_btn, 18.0, fg);
    ui.spot(next_btn, tr("Next"), 18.0, Act::Media(smooth_platform::media::Cmd::Next));
    a.cut_top(12.0);

    // Per-app volume slider
    let app_low = t.app.to_ascii_lowercase();
    let app_sess = st
        .sound
        .sessions
        .iter()
        .find(|s| {
            !s.exe.is_empty()
                && (s.exe.to_ascii_lowercase().contains(&app_low) || app_low.contains(&std::path::Path::new(&s.exe).file_stem().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase()))
        })
        .or_else(|| st.sound.sessions.iter().find(|s| s.playing && !s.exe.is_empty()));
    let (vol, muted, mute_act, vol_slide) = if let Some(sess) = app_sess {
        (if sess.muted { 0.0 } else { sess.volume.clamp(0.0, 1.0) }, sess.muted, Act::MuteApp(sess.exe.clone(), !sess.muted), Slide::App(sess.exe.clone()))
    } else {
        (if st.sound.muted { 0.0 } else { st.sound.volume.clamp(0.0, 1.0) }, st.sound.muted, Act::Mute, Slide::Volume)
    };
    let mut vol_row = a.cut_top(22.0);
    let mute_r = vol_row.cut_left(20.0);
    ui.p.icon(if muted { g::MUTE } else { g::VOLUME[1] }, mute_r, 12.0, dim);
    ui.spot(mute_r, tr("Mute"), 10.0, mute_act);
    let hi_r = vol_row.cut_right(20.0);
    ui.p.icon(g::VOLUME[3], hi_r, 12.0, dim);
    let vb = vol_row.inset(8.0, 0.0);
    let vbar = rect(vb.x, vb.cy() - 2.0, vb.w, 4.0);
    ui.p.fill(vbar, 2.0, track_bg);
    if vol > 0.0 {
        ui.p.fill(rect(vbar.x, vbar.y, vbar.w * vol, vbar.h), 2.0, fg);
    }
    let vs = ui.spot(vb, tr("Volume"), 6.0, Act::Slide(vol_slide));
    vs.role = Role::Slider;
    vs.value = vol;
    vs.glow = None;
    a.cut_top(10.0);

    let bar_cols = a.cut_top(26.0).columns(4, 6.0);
    for (r, gl, lbl, act) in [
        (bar_cols[0], g::WINDOW, tr("Open"), Act::App(t.app.clone())),
        (bar_cols[1], g::HEADPHONES, tr("Sound"), Act::Open(What::Quick(Quick::Sound))),
        (bar_cols[2], g::HOME, tr("Today"), Act::HomeMode(HomeMode::Dashboard)),
        (bar_cols[3], g::APPS, tr("Tools"), Act::HomeMode(HomeMode::Tools)),
    ] {
        ui.p.icon(gl, r, 14.0, dim);
        ui.spot(r, lbl, 10.0, act).tip = Some(lbl.into());
    }
}

/// Practical Hobabi Tools Hub tailored to Hobabi's actual power features (with unified top nav).
fn draw_tools(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, 14.0);
    let nav = a.cut_top(34.0);
    ui.stagger(nav, 0);
    draw_hub_nav(ui, nav, 4);
    a.cut_top(12.0);

    // Focus hero banner (98px) with quick 5m / 15m / 25m pills
    let focus_card = a.cut_top(98.0);
    ui.stagger(focus_card, 1);
    ui.p.fill(focus_card, 20.0, c.card);
    let mut fi = focus_card.inset(16.0, 12.0);
    let ring = fi.cut_right(64.0);
    let orange = rgb(0xf59e0b);
    let running = st.timer.as_ref().is_some_and(|t| t.paused.is_none());
    let left_s = st.timer.as_ref().map(|t| t.left().as_secs() as i64).unwrap_or(st.cfg.home.focus_minutes * 60);
    ui.p.ring(ring.cx(), ring.cy(), 26.0, 5.0, if running { 0.65 } else { 0.78 }, orange, c.track);
    ui.p.icon(if running { g::PAUSE } else { g::PLAY }, ring, 14.0, c.text);
    ui.spot(ring, tr("Focus"), 28.0, if st.timer.is_some() { Act::TimerPause } else { Act::Focus });
    let mut top_f = fi.cut_top(18.0);
    ui.text(tr("Focus"), top_f.cut_left(64.0), 12.0, 500, c.dim);
    for (mins, lbl) in [(5, "5m"), (15, "15m"), (25, "25m")] {
        let pr = top_f.cut_left(34.0).center(30.0, 18.0);
        ui.p.fill(pr, 9.0, c.raised);
        ui.center(lbl, pr, 10.0, 600, c.dim);
        ui.spot(pr, lbl, 9.0, Act::Timer(mins * 60));
    }
    fi.cut_top(4.0);
    let time_s = countdown(left_s);
    let tw = ui.p.measure(&time_s, 30.0, 700) + 10.0;
    let mut tr_row = fi.cut_top(38.0);
    ui.text(&time_s, tr_row.cut_left(tw), 30.0, 700, c.text);
    ui.text(if running { tr("Running") } else { tr("Ready") }, rect(tr_row.x, tr_row.y + 12.0, tr_row.w, 18.0), 12.5, 400, c.dim);
    a.cut_top(10.0);

    // 3 square quick cards: Calendar, To do, Notes
    let row = a.cut_top(90.0).columns(3, 10.0);
    for (i, r) in row.iter().enumerate() {
        ui.stagger(*r, 2 + i as u8);
    }
    a.cut_top(10.0);
    let (active_todos, _) = collect_todos(st);
    let todo_sub = if active_todos.is_empty() { tr("All clear").to_string() } else { active_todos.len().to_string() };
    let notes_sub = if st.cfg.home.notes_dir.is_empty() { tr("Folder").to_string() } else { st.md_notes.len().to_string() };
    for (r, gl, title, sub, col, act) in [
        (row[0], g::CALENDAR, tr("Calendar"), format!("{}", st.agenda(st.today()).len()), rgb(0xef4444), Act::HomeMode(HomeMode::Calendar)),
        (row[1], g::TODO, tr("To do"), todo_sub, rgb(0x4ade80), Act::HomeMode(HomeMode::Reminders)),
        (row[2], g::EDIT, tr("Notes"), notes_sub, rgb(0xfacc15), Act::Open(What::Notes)),
    ] {
        ui.p.fill(r, 18.0, c.card);
        ui.p.icon(gl, rect(r.x + 12.0, r.y + 12.0, 22.0, 22.0), 18.0, col);
        ui.text(title, rect(r.x + 12.0, r.bottom() - 36.0, r.w - 24.0, 16.0), 12.5, 600, c.text);
        ui.text(&sub, rect(r.x + 12.0, r.bottom() - 20.0, r.w - 24.0, 14.0), 11.0, 400, c.dim);
        ui.spot(r, title, 18.0, act);
    }

    // 2 tall cards: Clipboard & Look Studio
    let row2 = a.cut_top(112.0).columns(2, 10.0);
    ui.stagger(row2[0], 5);
    ui.stagger(row2[1], 6);
    a.cut_top(10.0);
    let clip_sub = format!("{} · Win+V", st.stash.items.len());
    for (r, gl, title, sub, col, act) in [
        (row2[0], g::STASH, tr("Clipboard"), clip_sub.as_str(), rgb(0x38bdf8), Act::Open(What::Clips)),
        (row2[1], g::BRUSH, tr("Look"), st.cfg.look.panel_style.name(), rgb(0xa78bfa), Act::Open(What::Quick(Quick::Look))),
    ] {
        ui.p.fill(r, 18.0, c.card);
        ui.p.icon(gl, rect(r.x + 14.0, r.y + 14.0, 22.0, 22.0), 18.0, col);
        ui.text(title, rect(r.x + 14.0, r.bottom() - 40.0, r.w - 28.0, 18.0), 14.0, 700, c.text);
        ui.text(sub, rect(r.x + 14.0, r.bottom() - 22.0, r.w - 28.0, 16.0), 11.5, 400, c.dim);
        ui.spot(r, title, 18.0, act);
    }

    // Practical Hobabi quick-action rows: Colour picker / Screenshot / Task Manager
    for (idx, (gl, lbl, hint, act)) in [
        (g::PICKER, tr("Colour picker"), "HEX", Act::ColorPicker),
        (g::PICTURE, tr("Screenshot"), "Win+Shift+S", Act::Url("ms-screenclip:".into())),
        (g::CPU, tr("Task Manager"), "CPU · Memory", Act::Url("taskmgr.exe".into())),
    ]
    .into_iter()
    .enumerate()
    {
        let mut r = a.cut_top(34.0);
        ui.stagger(r, 7 + idx as u8);
        let hw = ui.p.measure(hint, 11.5, 400) + 12.0;
        let full_w = r.w;
        ui.p.icon(gl, r.cut_left(22.0), 14.0, c.dim);
        r.cut_left(8.0);
        ui.text(hint, r.cut_right(hw), 11.5, 400, c.dim);
        ui.text(lbl, r, 13.0, 600, c.text);
        ui.spot(rect(r.x - 30.0, r.y, full_w, r.h), lbl, 10.0, act);
        a.cut_top(2.0);
    }
    a.cut_top(6.0);

    // Bottom Settings pill
    let set_r = a.cut_top(46.0);
    ui.stagger(set_r, 10);
    ui.p.fill(set_r, 16.0, c.card);
    let mut si = set_r.inset(14.0, 0.0);
    ui.p.icon(g::SETTINGS, si.cut_left(24.0), 16.0, c.dim);
    si.cut_left(8.0);
    ui.p.icon(g::RIGHT, si.cut_right(16.0), 11.0, c.dim);
    ui.text(tr("Settings"), si, 13.5, 600, c.text);
    ui.spot(set_r, tr("Settings"), 16.0, Act::Open(What::Settings(Page::General)));
}

/// 2-Column Calendar (Refract-inspired): Month grid + colored event dots + natural-language quick-add on left;
/// Selected day's "free after ..." summary, events & To-do list on right. Supports Jalali / Dual / Gregorian!
fn draw_calendar_2col(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let today = st.today();
    let sel = st.day;
    let jalali = st.cfg.general.calendar.is_jalali();
    let dual = st.cfg.general.calendar.is_dual();

    let mut a = ui.p.area().inset(PAD, 14.0);
    let nav = a.cut_top(34.0);
    ui.stagger(nav, 0);
    draw_hub_nav(ui, nav, 1);
    a.cut_top(12.0);

    let mut left = a.cut_left((a.w * 0.51).round());
    ui.stagger(left, 1);
    a.cut_left(14.0);
    let mut right = a;
    ui.stagger(right, 2);

    // --- LEFT COLUMN: Month header + 7-col grid + natural-language quick-add ---
    let mut mh = left.cut_top(32.0);
    let (prev_day, next_day, month_title) = if jalali {
        let j = sel.to_jalali();
        let (py, pm) = if j.m == 1 { (j.y - 1, 12) } else { (j.y, j.m - 1) };
        let (ny, nm) = if j.m == 12 { (j.y + 1, 1) } else { (j.y, j.m + 1) };
        (JalaliDate::new(py, pm, 1).to_gregorian(), JalaliDate::new(ny, nm, 1).to_gregorian(), jalali_month_title(j))
    } else {
        let (py, pm) = if sel.m == 1 { (sel.y - 1, 12) } else { (sel.y, sel.m - 1) };
        let (ny, nm) = if sel.m == 12 { (sel.y + 1, 1) } else { (sel.y, sel.m + 1) };
        (Date::new(py, pm, 1), Date::new(ny, nm, 1), format!("{} {}", month(sel.m), sel.y))
    };
    ui.icon_button(mh.cut_right(26.0), g::RIGHT, tr("Next"), Act::Day(next_day));
    ui.icon_button(mh.cut_right(26.0), g::LEFT, tr("Previous"), Act::Day(prev_day));
    ui.text(&month_title, mh, 15.5, 700, c.text);
    left.cut_top(8.0);

    // Natural-language quick-add bar pinned at bottom of left column
    let qa_bar = left.cut_bottom(38.0);
    left.cut_bottom(10.0);
    ui.p.fill(qa_bar, 13.0, c.card);
    let mut qa_in = qa_bar.inset(6.0, 3.0);
    let draft = st.draft(Field::Agenda).trim();
    if let Some(parsed) = smooth_core::quickadd::parse(draft, today, sel) {
        let day_lbl = if parsed.day == today {
            tr("Today").to_string()
        } else if parsed.day == today.add(1) {
            tr("Tomorrow").to_string()
        } else if jalali {
            persian_digits(&parsed.day.to_jalali().d.to_string())
        } else {
            format!("{} {}", short_greg_month(parsed.day.m), parsed.day.d)
        };
        let badge = match parsed.minutes {
            Some(m) => format!("{day_lbl} {}", st.clock(m)),
            None => day_lbl,
        };
        let bw = (ui.p.measure(&badge, 11.0, 600) + 18.0).min(126.0);
        let br = qa_in.cut_right(bw).center(bw, 26.0);
        ui.p.fill(br, 9.0, c.accent.alpha(0.24));
        ui.center(&badge, br, 11.0, 600, c.accent);
        ui.spot(br, &badge, 9.0, Act::Submit(Field::Agenda));
        qa_in.cut_right(4.0);
    }
    ui.field(qa_in, Field::Agenda, tr("Dentist 16:00"), Some(g::ADD), 12.0);

    // Weekday headers
    let wd_row = left.cut_top(20.0).columns(7, 2.0);
    for (i, r) in wd_row.into_iter().enumerate() {
        let lbl = if jalali {
            jalali_weekday_short((5 + i) % 7)
        } else {
            let base = if st.cfg.general.week_starts_monday { 0 } else { 6 };
            weekday_short((base + i) % 7)
        };
        ui.center(lbl, r, 10.5, 500, c.dim);
    }
    left.cut_top(4.0);

    // Month grid (5 or 6 rows)
    let (start_day, n_weeks, cur_month) = if jalali {
        let j = sel.to_jalali();
        let first = JalaliDate::new(j.y, j.m, 1).to_gregorian();
        let start = first.week_start_day(5);
        let w = ((first.days() - start.days()) as usize + j.month_len() as usize).div_ceil(7).max(5);
        (start, w, j.m)
    } else {
        let first = Date::new(sel.y, sel.m, 1);
        let start = first.week_start(st.cfg.general.week_starts_monday);
        let w = ((first.days() - start.days()) as usize + first.month_len() as usize).div_ceil(7).max(5);
        (start, w, sel.m)
    };
    let row_h = (left.h / n_weeks as f32).min(52.0);
    for w in 0..n_weeks {
        let cols = left.cut_top(row_h).columns(7, 2.0);
        for (col_i, cell) in cols.into_iter().enumerate() {
            let d = start_day.add((w * 7 + col_i) as i64);
            let in_month = if jalali { d.to_jalali().m == cur_month } else { d.m == cur_month };
            let is_sel = d == sel;
            let is_today = d == today;
            let pill = cell.center(32.0, 32.0);
            if is_sel {
                ui.p.fill(pill, 10.0, rgb(0xf8fafc));
            } else if is_today {
                ui.p.stroke(pill, 10.0, 1.4, c.accent);
            }
            let num = if jalali { persian_digits(&d.to_jalali().d.to_string()) } else { d.d.to_string() };
            let col = if is_sel {
                rgb(0x111216)
            } else if in_month {
                c.text
            } else {
                c.faint.alpha(0.45)
            };
            ui.center(&num, rect(pill.x, pill.y + if dual { 2.0 } else { 5.0 }, pill.w, 18.0), 12.5, if is_sel || is_today { 700 } else { 500 }, col);
            if dual {
                let g_sub = format!("{}", d.d);
                ui.center(&g_sub, rect(pill.x, pill.y + 18.0, pill.w, 12.0), 8.5, 400, if is_sel { rgb(0x374151) } else { c.dim.alpha(0.7) });
            }
            // Colored event dots under the day number (up to 4)
            let evs = st.agenda(d);
            if !evs.is_empty() {
                let n = evs.len().min(4);
                let dot_y = (pill.bottom() + 4.0).min(cell.bottom() - 3.0);
                let span_w = (n as f32 - 1.0) * 6.5;
                let x0 = cell.cx() - span_w * 0.5;
                for (di, ev) in evs.iter().take(4).enumerate() {
                    ui.p.circle(x0 + di as f32 * 6.5, dot_y, 2.2, ev.color.unwrap_or(c.accent));
                }
            }
            ui.spot(cell, &num, 10.0, Act::Day(d));
        }
    }

    // --- RIGHT COLUMN: Selected day header + Timeline toggle + "free after ..." + Events/Timeline + To do ---
    let mut rh = right.cut_top(44.0);
    let tl_on = st.cfg.home.timeline;
    let tl_btn = rh.cut_right(28.0).center(26.0, 26.0);
    if tl_on {
        ui.p.fill(tl_btn, 8.0, c.accent.alpha(0.24));
    }
    ui.p.icon(g::CLOCK, tl_btn, 14.0, if tl_on { c.accent } else { c.dim });
    ui.spot(tl_btn, tr("Timeline"), 8.0, Act::Set(Rc::new(|cfg| cfg.home.timeline ^= true))).tip = Some(tr("Timeline").into());
    if sel != today {
        rh.cut_right(4.0);
        let tw = ui.p.measure(tr("Today"), 11.0, 600) + 14.0;
        let tb = rh.cut_right(tw).center(tw, 24.0);
        ui.p.fill(tb, 8.0, c.raised);
        ui.center(tr("Today"), tb, 11.0, 600, c.text);
        ui.spot(tb, tr("Today"), 8.0, Act::Day(today));
    }
    let day_title = if jalali { jalali_long_date(sel) } else { capital(&long_date(sel)) };
    ui.text(&day_title, rect(rh.x, rh.y, rh.w, 22.0), 15.0, 700, c.text);

    let day_events = st.agenda(sel);
    let last_end_min = day_events.iter().filter(|e| !e.all_day && e.end > e.start).map(|e| minutes(e.end)).max();
    let summary = match (day_events.len(), last_end_min) {
        (0, _) => tr("Free all day").to_string(),
        (n, Some(end_m)) => format!("{n} · {} {}", tr("Free after"), st.clock(end_m)),
        (n, None) => format!("{n} · {}", tr("All day")),
    };
    ui.text(&summary, rect(rh.x, rh.y + 23.0, rh.w, 16.0), 11.5, 400, c.dim);
    right.cut_top(8.0);

    // Events card
    let (active_todos, _) = collect_todos(st);
    let todo_h = if active_todos.is_empty() { 0.0 } else { (34.0 + active_todos.len().min(3) as f32 * 30.0 + 10.0).min(138.0) };
    let todo_box = if todo_h > 0.0 {
        let b = right.cut_bottom(todo_h);
        right.cut_bottom(10.0);
        Some(b)
    } else {
        None
    };

    let bento_cal = matches!(
        st.cfg.look.style_for(smooth_core::config::LookPanel::Calendar),
        smooth_core::config::PanelStyle::Pebbles | smooth_core::config::PanelStyle::Poster | smooth_core::config::PanelStyle::Bento
    );
    ui.p.fill(right, 16.0, if bento_cal { rgb(0x000000).alpha(0.0) } else { c.card });
    let mut ei = if bento_cal { right } else { right.inset(12.0, 10.0) };
    if day_events.is_empty() {
        if bento_cal {
            ui.p.fill(right, 16.0, c.card);
        }
        ui.empty(ei, g::CALENDAR, tr("Nothing scheduled"), tr("Dentist 16:00"));
    } else if bento_cal && !st.cfg.home.timeline {
        // 2x2 Colorful Event Bento Cards (Pebbles / Poster / Bento Calendar Look!)
        let card_pal = [rgb(0xf472b6), rgb(0x4ade80), rgb(0xfacc15), rgb(0x38bdf8)];
        let mut idx = 0usize;
        while idx < day_events.len().min(4) && ei.h >= 78.0 {
            let row_h = ((ei.h - 8.0) / 2.0).clamp(78.0, 112.0);
            let cols = ei.cut_top(row_h).columns(2, 8.0);
            for (ci, tile) in cols.into_iter().enumerate() {
                let Some(ev) = day_events.get(idx + ci) else { continue };
                let accent = ev.color.unwrap_or(card_pal[(idx + ci) % card_pal.len()]);
                ui.p.fill(tile, 16.0, accent.alpha(0.18));
                let inner = tile.inset(12.0, 11.0);
                // Top glowing accent pill bar + status circle on right
                ui.p.fill(rect(inner.x, inner.y + 3.0, 22.0, 4.0), 2.0, accent);
                ui.p.ring(inner.right() - 8.0, inner.y + 6.0, 6.5, 1.6, 1.0, accent, accent);
                ui.text(&ev.title, rect(inner.x, inner.bottom() - 38.0, inner.w, 20.0), 13.0, 700, c.text);
                let t_lbl = if ev.all_day { tr("All day").to_string() } else { st.clock(minutes(ev.start)) };
                let sub = if ev.place.is_empty() { t_lbl } else { format!("{t_lbl} · {}", ev.place) };
                ui.text(&sub, rect(inner.x, inner.bottom() - 18.0, inner.w, 16.0), 11.0, 400, c.dim);
                let act = if !ev.link.is_empty() { Act::Url(ev.link.clone()) } else { Act::EventSelect(Some((ev.start, ev.title.clone()))) };
                ui.spot(tile, &ev.title, 16.0, act);
            }
            ei.cut_top(8.0);
            idx += 2;
        }
    } else if st.cfg.home.timeline || st.cfg.look.style_for(smooth_core::config::LookPanel::Calendar) == smooth_core::config::PanelStyle::Ink {
        // Inline Visual Day Timeline inside the 2-column Calendar (with all-day chips + red current-time line!)
        let all_day: Vec<&AgendaItem> = day_events.iter().filter(|e| e.all_day).collect();
        for ev in all_day.iter().take(2) {
            let mut row = ei.cut_top(22.0);
            let col = ev.color.unwrap_or(c.accent);
            ui.p.circle(row.x + 6.0, row.cy(), 3.5, col);
            row.cut_left(16.0);
            ui.text(&ev.title, row, 11.5, 600, c.text);
            ei.cut_top(4.0);
        }
        let timed: Vec<&AgendaItem> = day_events.iter().filter(|e| !e.all_day).collect();
        let start_hr = timed.iter().map(|e| (minutes(e.start) / 60).clamp(0, 22)).min().unwrap_or(8).saturating_sub(1).max(0);
        let end_hr = timed.iter().map(|e| ((minutes(e.end.max(e.start + 1800)) + 59) / 60).clamp(1, 24)).max().unwrap_or(18).min(24);
        let span_hrs = (end_hr - start_hr).max(6) as f32;
        let px_per_min = ei.h / (span_hrs * 60.0);
        let axis_w = 40.0;
        let lane = rect(ei.x + axis_w, ei.y, (ei.w - axis_w).max(60.0), ei.h);
        let step = if span_hrs > 10.0 { 2 } else { 1 };
        let mut h = start_hr;
        while h <= end_hr {
            let y = lane.y + ((h - start_hr) * 60) as f32 * px_per_min;
            if y <= lane.bottom() - 8.0 {
                ui.text(&format!("{h:02}:00"), rect(ei.x, y - 6.0, axis_w - 4.0, 14.0), 9.5, 500, c.faint);
                ui.p.fill(rect(lane.x, y, lane.w, 1.0), 0.0, c.track.alpha(0.55));
            }
            h += step;
        }
        if sel == today {
            let now_m = minutes(st.now) - start_hr * 60;
            if now_m >= 0 && now_m <= (end_hr - start_hr) * 60 {
                let ny = lane.y + now_m as f32 * px_per_min;
                let red = rgb(0xef4444);
                ui.p.circle(lane.x + 3.0, ny, 3.2, red);
                ui.p.fill(rect(lane.x + 5.0, ny - 0.9, (lane.w - 6.0).max(4.0), 1.8), 0.9, red);
            }
        }
        let mut prev_end = -1.0f32;
        let mut prev_right = false;
        for ev in timed {
            let s_min = (minutes(ev.start) - start_hr * 60).max(0) as f32;
            let e_min = ((minutes(ev.end.max(ev.start + 1800)) - start_hr * 60) as f32).max(s_min + 30.0);
            let y = lane.y + s_min * px_per_min;
            let max_bh = (lane.bottom() - y).max(24.0);
            let bh = ((e_min - s_min) * px_per_min).clamp(24.0, max_bh);
            let overlaps = y < prev_end - 2.0;
            let (cx, cw) = if overlaps && !prev_right {
                prev_right = true;
                (lane.x + lane.w * 0.5 + 2.0, lane.w * 0.5 - 4.0)
            } else {
                prev_right = false;
                (lane.x + 2.0, lane.w - 4.0)
            };
            prev_end = (y + bh).max(prev_end);
            let col = ev.color.unwrap_or(c.accent);
            let card = rect(cx, y, cw.max(40.0), (bh - 2.0).max(20.0));
            ui.p.fill(card, 9.0, col.alpha(0.24));
            ui.p.fill(rect(card.x + 1.0, card.y + 3.0, 3.0, (card.h - 6.0).max(6.0)), 1.5, col);
            ui.text(&ev.title, rect(card.x + 9.0, card.y + 3.0, (card.w - 13.0).max(20.0), 16.0), 11.5, 600, c.text);
            if card.h >= 34.0 {
                let rng = format!("{} – {}", st.clock(minutes(ev.start)), st.clock(minutes(ev.end.max(ev.start + 1800))));
                ui.text(&rng, rect(card.x + 9.0, card.y + 19.0, (card.w - 13.0).max(20.0), 14.0), 10.0, 400, c.dim);
            }
            let act = if !ev.link.is_empty() { Act::Url(ev.link.clone()) } else { Act::EventSelect(Some((ev.start, ev.title.clone()))) };
            ui.spot(card, &ev.title, 9.0, act);
        }
    } else {
        for ev in &day_events {
            if ei.h < 42.0 {
                break;
            }
            let selected = is_selected_event(st, ev);
            let mut r = ei.cut_top(44.0);
            let col = ev.color.unwrap_or(c.accent);
            let dot_r = r.cut_left(20.0);
            ui.p.circle(dot_r.cx(), dot_r.cy(), 5.0, col);
            r.cut_left(6.0);
            let t_lbl = if ev.all_day { tr("All day").to_string() } else { st.clock(minutes(ev.start)) };
            let tw = ui.p.measure(&t_lbl, 11.5, 500) + 8.0;
            ui.right(&t_lbl, r.cut_right(tw), 11.5, 500, c.dim);
            if ev.place.is_empty() {
                ui.text(&ev.title, r, 13.0, 600, c.text);
            } else {
                ui.text(&ev.title, rect(r.x, r.y + 4.0, r.w, 18.0), 13.0, 600, c.text);
                ui.text(&ev.place, rect(r.x, r.y + 22.0, r.w, 15.0), 11.0, 400, c.dim);
            }
            let toggle_act = if selected { Act::EventSelect(None) } else { Act::EventSelect(Some((ev.start, ev.title.clone()))) };
            ui.spot(rect(dot_r.x, r.y, r.right() - dot_r.x + tw, r.h), &ev.title, 10.0, toggle_act);
            if selected && ei.h >= 34.0 {
                let mut det = ei.cut_top(32.0);
                if !ev.link.is_empty() {
                    let lw = ui.p.measure(tr("Open"), 11.0, 600) + 22.0;
                    ui.button(det.cut_left(lw), Some(g::GLOBE), tr("Open"), Kind::Primary, Act::Url(ev.link.clone()));
                    det.cut_left(6.0);
                }
                if let Some(oi) = ev.own {
                    ui.icon_button(det.cut_right(28.0), g::DELETE, tr("Delete"), Act::EventDelete(oi));
                }
                if !ev.description.is_empty() {
                    ui.text(&ev.description.replace('\n', " "), det, 11.0, 400, c.dim);
                }
            }
            ei.cut_top(4.0);
        }
    }

    // Bottom To-do card inside Right column
    if let Some(tb) = todo_box {
        ui.p.fill(tb, 16.0, c.card);
        let mut ti = tb.inset(12.0, 8.0);
        let mut th = ti.cut_top(20.0);
        ui.text(tr("To do"), th.cut_left(120.0), 11.5, 600, c.dim);
        ui.spot(th, tr("To do"), 8.0, Act::HomeMode(HomeMode::Reminders));
        ti.cut_top(4.0);
        for row in active_todos.into_iter().take(3) {
            let mut rr = ti.cut_top(28.0);
            let chk = rr.cut_left(20.0).center(15.0, 15.0);
            ui.p.ring(chk.cx(), chk.cy(), 6.5, 1.5, 1.0, c.dim, c.dim);
            ui.spot(chk.inset(-3.0, -3.0), tr("Mark done"), 8.0, row.toggle_act);
            rr.cut_left(6.0);
            ui.text(row.title, rr, 12.0, 500, c.text);
            ti.cut_top(2.0);
        }
    }
}

/// Unified To do panel (synced with local To-dos & Google Tasks lists, with unified top nav).
fn draw_reminders(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, 14.0);

    let nav = a.cut_top(34.0);
    ui.stagger(nav, 0);
    draw_hub_nav(ui, nav, 2);
    a.cut_top(12.0);

    // Google Tasks list filter chips + Sync button when connected
    if !st.google_lists.is_empty() || st.google_connected {
        let mut bar = a.cut_top(28.0);
        if st.google_connected {
            ui.icon_button(bar.cut_right(28.0), g::REFRESH, tr("Sync"), Act::GoogleSync).tip = Some(tr("Sync").into());
            bar.cut_right(4.0);
        }
        let all_on = st.google_list.is_none();
        let aw = ui.p.measure(tr("All"), 11.0, 600) + 18.0;
        let ar = bar.cut_left(aw).center(aw, 24.0);
        ui.p.fill(ar, 12.0, if all_on { c.accent.alpha(0.24) } else { c.card });
        ui.center(tr("All"), ar, 11.0, 600, if all_on { c.accent } else { c.dim });
        ui.spot(ar, tr("All"), 12.0, Act::GoogleList(None));
        bar.cut_left(5.0);
        for gl in &st.google_lists {
            let w = (ui.p.measure(&gl.title, 11.0, 600) + 18.0).min(110.0);
            if bar.w < w {
                break;
            }
            let on = st.google_list.as_deref() == Some(gl.id.as_str());
            let lr = bar.cut_left(w).center(w, 24.0);
            ui.p.fill(lr, 12.0, if on { c.accent.alpha(0.24) } else { c.card });
            ui.center(&gl.title, lr, 11.0, 600, if on { c.accent } else { c.dim });
            ui.spot(lr, &gl.title, 12.0, Act::GoogleList(Some(gl.id.clone())));
            bar.cut_left(5.0);
        }
        a.cut_top(8.0);
    }

    // Natural-language "+ Add" input with "To do" pill badge
    let input_card = a.cut_top(40.0);
    ui.stagger(input_card, 1);
    ui.p.fill(input_card, 13.0, c.card);
    let mut ii = input_card.inset(6.0, 4.0);
    let badge_w = ui.p.measure(tr("To do"), 11.0, 600) + 18.0;
    let badge = ii.cut_right(badge_w).center(badge_w, 26.0);
    ui.p.fill(badge, 9.0, c.accent.alpha(0.24));
    ui.center(tr("To do"), badge, 11.0, 600, c.accent);
    ui.spot(badge, tr("Add"), 9.0, Act::Submit(Field::Todo));
    ii.cut_right(4.0);
    ui.field(ii, Field::Todo, tr("Add a to-do"), Some(g::ADD), 12.5);
    a.cut_top(12.0);

    let (active, completed) = collect_todos(st);
    let list_card = a;
    ui.stagger(list_card, 2);
    ui.p.fill(list_card, 16.0, c.card);
    let mut li = list_card.inset(12.0, 10.0);
    if active.is_empty() && completed.is_empty() {
        ui.empty(li, g::TODO, tr("All clear"), tr("Add a reminder"));
        return;
    }
    ui.text(tr("To do"), li.cut_top(20.0), 11.5, 600, c.dim);
    li.cut_top(4.0);
    for row in active {
        if li.h < 36.0 {
            break;
        }
        let mut rr = li.cut_top(34.0);
        let chk = rr.cut_left(24.0).center(16.0, 16.0);
        ui.p.ring(chk.cx(), chk.cy(), 7.0, 1.5, 1.0, c.dim, c.dim);
        ui.spot(chk.inset(-3.0, -3.0), tr("Mark done"), 8.0, row.toggle_act);
        rr.cut_left(6.0);
        ui.icon_button(rr.cut_right(26.0), g::CLOSE, tr("Delete"), row.delete_act);
        ui.text(row.title, rr, 13.0, 500, c.text);
        li.cut_top(2.0);
    }
    if !completed.is_empty() && li.h >= 34.0 {
        li.cut_top(6.0);
        let mut hdr = li.cut_top(24.0);
        let lbl = format!("{} ({})", tr("Completed"), completed.len());
        ui.text(&lbl, hdr.cut_left(160.0), 11.5, 600, c.dim);
        ui.spot(hdr, &lbl, 8.0, Act::TodoToggleDoneFilter);
        if st.todo_show_done {
            for row in completed.into_iter().take(4) {
                if li.h < 30.0 {
                    break;
                }
                let mut rr = li.cut_top(28.0);
                let chk = rr.cut_left(24.0).center(15.0, 15.0);
                ui.p.circle(chk.cx(), chk.cy(), 7.5, rgb(0x4ade80));
                ui.p.icon(g::CHECK, chk, 9.5, rgb(0x111216));
                ui.spot(chk.inset(-3.0, -3.0), tr("Undo"), 8.0, row.toggle_act);
                rr.cut_left(6.0);
                ui.text(row.title, rr, 12.0, 400, c.dim);
            }
        }
    }
}

/// 7-Column Weekly Time Grid Calendar Look (Graphite / Deck / Glow):
/// Full Mon–Sun week columns, highlighted Today column with live red current-time line, floating colored event chips & quick-add bar.
fn draw_calendar_week_grid(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let today = st.today();
    let sel = st.day;
    let jalali = st.cfg.general.calendar.is_jalali();

    let mut a = ui.p.area().inset(PAD, 14.0);
    let nav = a.cut_top(34.0);
    ui.stagger(nav, 0);
    draw_hub_nav(ui, nav, 1);
    a.cut_top(10.0);

    let start = if jalali { sel.week_start_day(5) } else { sel.week_start(st.cfg.general.week_starts_monday) };
    let end = start.add(6);

    // Header: Week range title ("December 21 to 27") + Today + < > week navigation
    let mut head = a.cut_top(30.0);
    ui.stagger(head, 1);
    ui.icon_button(head.cut_right(26.0), g::RIGHT, tr("Next"), Act::Day(sel.add(7)));
    ui.icon_button(head.cut_right(26.0), g::LEFT, tr("Previous"), Act::Day(sel.add(-7)));
    if sel != today {
        head.cut_right(6.0);
        let tw = ui.p.measure(tr("Today"), 11.0, 600) + 14.0;
        let tb = head.cut_right(tw).center(tw, 24.0);
        ui.p.fill(tb, 8.0, c.raised);
        ui.center(tr("Today"), tb, 11.0, 600, c.text);
        ui.spot(tb, tr("Today"), 8.0, Act::Day(today));
    }
    let range_title = if jalali {
        let js = start.to_jalali();
        let je = end.to_jalali();
        format!("{} {} – {}", jalali_month(js.m), persian_digits(&js.d.to_string()), persian_digits(&je.d.to_string()))
    } else {
        format!("{} {} – {}", month(start.m), start.d, end.d)
    };
    ui.text(&range_title, head, 15.5, 700, c.text);
    a.cut_top(8.0);

    // Bottom natural-language quick-add bar pinned across the full width
    let mut qa = a.cut_bottom(34.0);
    ui.stagger(qa, 3);
    a.cut_bottom(8.0);
    let draft = st.draft(Field::Agenda).trim();
    if let Some(parsed) = smooth_core::quickadd::parse(draft, today, sel) {
        let day_lbl = if parsed.day == today {
            tr("Today").to_string()
        } else if parsed.day == today.add(1) {
            tr("Tomorrow").to_string()
        } else {
            format!("{} {}", short_greg_month(parsed.day.m), parsed.day.d)
        };
        let badge = match parsed.minutes {
            Some(m) => format!("{day_lbl} {}", st.clock(m)),
            None => day_lbl,
        };
        let bw = (ui.p.measure(&badge, 11.0, 600) + 18.0).min(130.0);
        let br = qa.cut_right(bw).center(bw, 28.0);
        ui.p.fill(br, 9.0, c.accent.alpha(0.24));
        ui.center(&badge, br, 11.0, 600, c.accent);
        ui.spot(br, &badge, 9.0, Act::Submit(Field::Agenda));
        qa.cut_right(6.0);
    }
    ui.field(qa, Field::Agenda, tr("Dentist 16:00"), Some(g::ADD), 12.0);

    // Main 7-Column Weekly Grid
    let grid_area = a;
    ui.stagger(grid_area, 2);
    let axis_w = 42.0;
    let header_h = 44.0;
    let body_top = grid_area.y + header_h;
    let body_h = (grid_area.h - header_h).max(120.0);
    let cols_area = rect(grid_area.x + axis_w, grid_area.y, (grid_area.w - axis_w).max(200.0), grid_area.h);
    let day_cols = cols_area.columns(7, 4.0);

    // Day column backgrounds & headers
    let start_hr: i64 = 7;
    let end_hr: i64 = 21;
    let total_mins = ((end_hr - start_hr) * 60) as f32;
    let px_per_min = body_h / total_mins;
    let red = rgb(0xef4444);

    for (i, col) in day_cols.iter().enumerate() {
        let d = start.add(i as i64);
        let is_today = d == today;
        if is_today {
            ui.p.fill(*col, 14.0, c.card);
        }
        let wd = if jalali { jalali_weekday_short(d.weekday()).to_string() } else { weekday_short(d.weekday()).to_string() };
        let num = if jalali { persian_digits(&d.to_jalali().d.to_string()) } else { d.d.to_string() };
        ui.center(&wd, rect(col.x, col.y + 4.0, col.w, 14.0), 10.5, 500, if is_today { c.text } else { c.dim });
        ui.center(&num, rect(col.x, col.y + 18.0, col.w, 22.0), 16.0, 700, if is_today { red } else { c.text });
        ui.spot(rect(col.x, col.y, col.w, header_h), &num, 10.0, Act::Day(d));
    }

    // Horizontal hour lines every 2 hours
    let mut hr = start_hr;
    while hr <= end_hr {
        let y = body_top + ((hr - start_hr) * 60) as f32 * px_per_min;
        if y <= grid_area.bottom() - 6.0 {
            ui.text(&format!("{hr}:00"), rect(grid_area.x, y - 7.0, axis_w - 6.0, 14.0), 9.5, 500, c.faint);
            ui.p.fill(rect(cols_area.x, y, cols_area.w, 1.0), 0.0, c.track.alpha(0.45));
        }
        hr += 2;
    }

    // Live red current-time line on Today (drawn cleanly beneath event chips) + floating event chips per day
    for (i, col) in day_cols.iter().enumerate() {
        let d = start.add(i as i64);
        if d == today {
            let now_m = minutes(st.now) - start_hr * 60;
            if now_m >= 0 && now_m <= (end_hr - start_hr) * 60 {
                let ny = body_top + now_m as f32 * px_per_min;
                ui.p.circle(col.x + 4.0, ny, 3.2, red);
                ui.p.fill(rect(col.x + 6.0, ny - 0.9, (col.w - 8.0).max(4.0), 1.8), 0.9, red);
            }
        }
        let mut prev_bottom = body_top;
        for ev in st.agenda(d) {
            let s_min = if ev.all_day { 0.0 } else { (minutes(ev.start) - start_hr * 60).clamp(0, (end_hr - start_hr) * 60 - 30) as f32 };
            let e_min = if ev.all_day { 45.0 } else { ((minutes(ev.end.max(ev.start + 1800)) - start_hr * 60) as f32).max(s_min + 35.0) };
            let y = (body_top + s_min * px_per_min).max(prev_bottom);
            if y >= grid_area.bottom() - 14.0 {
                continue;
            }
            let max_h = (grid_area.bottom() - y).max(22.0);
            let h = ((e_min - s_min) * px_per_min).clamp(22.0, max_h);
            prev_bottom = y + h + 2.0;
            let chip = rect(col.x + 2.0, y, (col.w - 4.0).max(20.0), (h - 2.0).max(18.0));
            let col_ev = ev.color.unwrap_or(rgb(0x38bdf8));
            ui.p.fill(chip, 8.0, col_ev.alpha(0.24));
            ui.p.fill(rect(chip.x + 1.0, chip.y + 3.0, 2.5, (chip.h - 6.0).max(6.0)), 1.2, col_ev);
            ui.text(&ev.title, rect(chip.x + 6.0, chip.y + 2.0, (chip.w - 8.0).max(10.0), 16.0), 10.5, 600, c.text);
            let act = if !ev.link.is_empty() { Act::Url(ev.link.clone()) } else { Act::Day(d) };
            ui.spot(chip, &ev.title, 8.0, act);
        }
    }
}
