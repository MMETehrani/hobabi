//! The pill's main panel: music, timer, things kept, the day.
use super::bar::{greeting, music_color};
use crate::state::*;
use crate::ui::*;
use smooth_compose::Align;
use smooth_core::color::Color;
use smooth_core::config::Calendar;
use smooth_core::date::{clock, countdown, minutes, persian_digits, Date, JalaliDate};
use smooth_core::google::GoogleTask;
use smooth_core::i18n::{capital, jalali_long_date, jalali_month, jalali_month_title, jalali_weekday_short, long_date, month, tr, weekday_short};
use smooth_core::stash::StashKind;
use smooth_core::{rect, Rect};
use std::rc::Rc;

const W: f32 = 456.0;
const PAD: f32 = 18.0;
const LIST: f32 = 196.0;
const TIMELINE_H: f32 = 160.0;

fn tabs(st: &State) -> Vec<Tab> {
    let h = &st.cfg.home;
    [(h.stash, Tab::Stash), (h.todo, Tab::Todo), (h.notifications, Tab::Notes)].into_iter().filter(|t| t.0).map(|t| t.1).collect()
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
    if st.cfg.general.calendar == Calendar::Jalali {
        let j = st.day.to_jalali();
        let first = JalaliDate::new(j.y, j.m, 1).to_gregorian();
        let start = first.week_start_day(5);
        return ((first.days() - start.days()) as usize + j.month_len() as usize).div_ceil(7);
    }
    let first = Date::new(st.day.y, st.day.m, 1);
    let start = first.week_start(st.cfg.general.week_starts_monday);
    ((first.days() - start.days()) as usize + first.month_len() as usize).div_ceil(7)
}

fn is_selected_event(st: &State, item: &AgendaItem) -> bool {
    st.selected_event.as_ref().is_some_and(|(s, t)| *s == item.start && t == &item.title)
}
fn detail_height(item: &AgendaItem) -> f32 {
    let mut h = 34.0;
    if !item.description.is_empty() {
        h += 34.0;
    }
    if !item.link.is_empty() {
        h += 34.0;
    }
    h
}
fn agenda_height(st: &State) -> f32 {
    let list = st.agenda(st.day);
    let detail = list.iter().find(|e| is_selected_event(st, e)).map_or(0.0, |e| detail_height(e) + 6.0);
    if st.cfg.home.timeline {
        let has_all_day = list.iter().any(|e| e.all_day);
        return (if has_all_day { 30.0 } else { 0.0 }) + TIMELINE_H + detail;
    }
    let n = list.len();
    if n == 0 {
        40.0
    } else {
        n.min(4) as f32 * 40.0 + detail
    }
}

fn visible_google_tasks(st: &State) -> Vec<(usize, &GoogleTask)> {
    let mut active = vec![];
    let mut done = vec![];
    for (i, t) in st.google_tasks.iter().enumerate() {
        if let Some(lid) = &st.google_list {
            if &t.list_id != lid {
                continue;
            }
        }
        if t.done {
            if st.todo_show_done {
                done.push((i, t));
            }
        } else {
            active.push((i, t));
        }
    }
    active.extend(done);
    active
}
fn todo_has_bar(st: &State) -> bool {
    st.google_connected || !st.google_lists.is_empty()
}
fn task_row_height(notes: &str) -> f32 {
    if notes.is_empty() {
        36.0
    } else {
        48.0
    }
}
fn body_height(st: &State, on: Tab) -> f32 {
    match on {
        Tab::Stash => st.stash.items.len() as f32 * 46.0 + 34.0,
        Tab::Todo => {
            let g: f32 = visible_google_tasks(st).iter().map(|(_, t)| task_row_height(&t.notes)).sum();
            let l: f32 = st.todos.iter().filter(|t| st.todo_show_done || !todo_has_bar(st) || !t.done).count() as f32 * 36.0;
            g + l
        }
        Tab::Notes => st.notes.len() as f32 * 62.0 + 34.0,
    }
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let h = &st.cfg.home;
    let mut y = PAD + 50.0 + 12.0;
    if h.media && st.track.is_some() {
        y += 116.0 + 10.0;
    }
    if h.timer {
        y += 52.0 + 10.0;
    }
    if tab(st).is_some() {
        y += 36.0 + 10.0 + LIST + 10.0;
    }
    if h.calendar {
        y += 34.0 + 22.0 + weeks(st) as f32 * 40.0 + 8.0 + agenda_height(st) + 8.0 + 40.0 + PAD - 4.0;
    }
    (W, y.min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let h = &st.cfg.home;
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut head = a.cut_top(50.0);
    a.cut_top(12.0);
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
    let today_str = if st.cfg.general.calendar == Calendar::Jalali { jalali_long_date(st.today()) } else { capital(&long_date(st.today())) };
    ui.text(&today_str, rect(head.x, head.y + 28.0, head.w, 18.0), 12.5, 400, c.dim);

    if h.media && st.track.is_some() {
        media(ui, a.cut_top(116.0));
        a.cut_top(10.0);
    }
    if h.timer {
        timer(ui, a.cut_top(52.0));
        a.cut_top(10.0);
    }
    if let Some(on) = tab(st) {
        let items: Vec<_> = tabs(st)
            .into_iter()
            .map(|t| {
                let (name, n) = match t {
                    Tab::Stash => (tr("Stash"), 0),
                    Tab::Todo => (tr("To do"), st.todos.iter().filter(|t| !t.done).count() + st.google_tasks.iter().filter(|t| !t.done).count()),
                    Tab::Notes => (tr("Notifications"), st.unread()),
                };
                (if n > 0 { format!("{name}  {n}") } else { name.to_string() }, t == on, Act::Tab(t))
            })
            .collect();
        ui.segments(a.cut_top(36.0), &items);
        a.cut_top(10.0);
        let mut list = a.cut_top(LIST);
        a.cut_top(10.0);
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
            ui.out.body = Some((list, body_height(st, on)));
        }
    }
    if h.calendar {
        calendar(ui, a);
    }
}

fn todo_bar(ui: &mut Ui, mut r: Rect) {
    let (st, c) = (ui.st, ui.c);
    // Right controls: Sync icon + Done filter pill.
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
    if st.todo_show_done {
        ui.p.stroke(dr, 9.0, 1.0, c.accent);
    }
    ui.center(&done_lbl, dr, 11.5, 600, if st.todo_show_done { c.accent } else { c.dim });
    ui.spot(dr, &done_lbl, 9.0, Act::TodoToggleDoneFilter).role = Role::Toggle(st.todo_show_done);
    r.cut_right(6.0);

    // Left controls: Google Task list chips.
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

fn media(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let Some(t) = &st.track else { return };
    let tint = music_color(st);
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
    a.cut_left(14.0);
    let mut top = a.cut_top(40.0);
    if t.sources > 1 {
        let b = top.cut_right(30.0);
        ui.icon_button(rect(b.x, b.y, 28.0, 28.0), g::CAST, tr("Another player"), Act::Media(smooth_platform::media::Cmd::Other));
    }
    ui.text(&t.title, rect(top.x, top.y, top.w, 21.0), 14.5, 600, c.text);
    ui.text(if t.artist.is_empty() { tr("Unknown artist") } else { &t.artist }, rect(top.x, top.y + 20.0, top.w, 18.0), 12.5, 400, c.dim);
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
    let m = keys.center(128.0, 32.0);
    use smooth_platform::media::Cmd;
    let [p, k, n] = [0.0, 48.0, 96.0].map(|x| rect(m.x + x, m.y, 32.0, 32.0));
    if t.can_prev {
        ui.icon_button(p, g::PREV, tr("Previous"), Act::Media(Cmd::Prev));
    }
    ui.p.circle(k.cx(), k.cy(), 16.0, c.text);
    let ink = if c.dark { smooth_core::color::rgb(0x111114) } else { Color::WHITE };
    ui.p.icon(if t.playing { g::PAUSE } else { g::PLAY }, k, 14.0, ink);
    ui.spot(k, if t.playing { tr("Pause") } else { tr("Play") }, 16.0, Act::Media(Cmd::Toggle));
    if t.can_next {
        ui.icon_button(n, g::NEXT, tr("Next"), Act::Media(Cmd::Next));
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
        ui.button(a.cut_right(if n > 9 { 62.0 } else { 55.0 }), None, &format!("{n} min"), Kind::Normal, Act::Timer(n * 60)).label = format!("{} {n} min", tr("Timer"));
        a.cut_right(6.0);
    }
    ui.spot(a, tr("Set a timer"), 10.0, Act::Field(Field::Timer)).role = Role::Field;
    ui.p.icon(g::TIMER, a.cut_left(20.0), 15.0, c.dim);
    a.cut_left(6.0);
    ui.edit(a, Field::Timer, tr("Timer: 1h 30…"), 13.0);
}

fn rows(st: &State, t: Tab) -> usize {
    match t {
        Tab::Stash => st.stash.items.len(),
        Tab::Todo => visible_google_tasks(st).len() + st.todos.iter().filter(|t| st.todo_show_done || !todo_has_bar(st) || !t.done).count(),
        Tab::Notes => st.notes.len(),
    }
}
pub fn ago(st: &State, utc: i64) -> String {
    let s = (super::bar::utc(st) - utc).max(0);
    match s {
        0..=59 => tr("now").into(),
        60..=3599 => format!("{} min", s / 60),
        3600..=86399 => format!("{} h", s / 3600),
        _ => smooth_core::i18n::plural((s / 86400) as u64, "day", "days", ["dzień", "dni", "dni"]),
    }
}

fn due_label(st: &State, d: Date) -> String {
    let today = st.today();
    if d == today {
        tr("Today").into()
    } else if d == today.add(1) {
        tr("Tomorrow").into()
    } else if st.cfg.general.calendar == Calendar::Jalali {
        let j = d.to_jalali();
        format!("\u{200F}{} {}", persian_digits(&j.d.to_string()), jalali_month(j.m))
    } else {
        let m = month(d.m);
        let short = m.chars().take(3).collect::<String>();
        format!("{short} {}", d.d)
    }
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let Some(t) = tab(st) else { return };
    let mut a = ui.p.area();
    match t {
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
            let today = st.today();
            for (i, t) in visible_google_tasks(st) {
                let h = task_row_height(&t.notes);
                let mut r = a.cut_top(h);
                let hit = rect(r.x, r.y + 1.0, r.w, h - 2.0);
                let s = ui.spot(hit, &t.title, 10.0, Act::GoogleTaskDone(i));
                s.role = Role::Toggle(t.done);
                r.cut_left(8.0);
                let b = r.cut_left(20.0).center(18.0, 18.0);
                if t.done {
                    ui.p.fill(b, 6.0, c.accent);
                    ui.p.icon(g::CHECK, b, 11.0, c.on_accent);
                } else {
                    ui.p.stroke(b, 6.0, 1.6, c.accent);
                }
                r.cut_left(10.0);
                ui.icon_button(r.cut_right(28.0).center(24.0, 24.0), g::CLOSE, tr("Delete"), Act::GoogleTaskDelete(i));
                if let Some(due) = t.due {
                    let lbl = due_label(st, due);
                    let w = (ui.p.measure(&lbl, 11.0, 600) + 14.0).clamp(44.0, 96.0);
                    let badge = r.cut_right(w).center(w, 20.0);
                    let (bg, fg) = if !t.done && due < today {
                        (c.bad.alpha(0.18), c.bad)
                    } else if !t.done && due == today {
                        (c.accent.alpha(0.18), c.accent)
                    } else {
                        (c.track, c.dim)
                    };
                    ui.p.fill(badge, 7.0, bg);
                    ui.center(&lbl, badge, 11.0, 600, fg);
                    r.cut_right(6.0);
                }
                if t.notes.is_empty() {
                    ui.text(&t.title, r, 13.0, 400, if t.done { c.faint } else { c.text });
                } else {
                    ui.text(&t.title, rect(r.x, r.y + 5.0, r.w, 19.0), 13.0, 500, if t.done { c.faint } else { c.text });
                    let note = t.notes.replace('\n', " ");
                    ui.text(&note, rect(r.x, r.y + 25.0, r.w, 16.0), 11.5, 400, c.dim);
                }
            }
            for (i, t) in st.todos.iter().enumerate() {
                if todo_has_bar(st) && !st.todo_show_done && t.done {
                    continue;
                }
                let h = 36.0;
                let mut r = a.cut_top(h);
                let hit = rect(r.x, r.y + 1.0, r.w, h - 2.0);
                let s = ui.spot(hit, &t.text, 10.0, Act::TodoDone(i));
                s.role = Role::Toggle(t.done);
                r.cut_left(8.0);
                let b = r.cut_left(20.0).center(18.0, 18.0);
                if t.done {
                    ui.p.fill(b, 6.0, c.accent);
                    ui.p.icon(g::CHECK, b, 11.0, c.on_accent);
                } else {
                    ui.p.stroke(b, 6.0, 1.6, c.faint);
                }
                r.cut_left(10.0);
                ui.icon_button(r.cut_right(28.0).center(24.0, 24.0), g::CLOSE, tr("Delete"), Act::TodoDelete(i));
                ui.text(&t.text, r, 13.0, 400, if t.done { c.faint } else { c.text });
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

fn calendar(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let jalali = st.cfg.general.calendar == Calendar::Jalali;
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
    let title = if jalali { jalali_month_title(jday) } else { format!("{} {}", month(st.day.m), st.day.y) };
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
    let names = a.cut_top(22.0).columns(7, 4.0);
    for (i, r) in names.into_iter().enumerate() {
        let wday = first.add(i as i64).weekday();
        let name = if jalali { jalali_weekday_short(wday) } else { weekday_short(wday).trim_end_matches('.') };
        ui.center(name, r, 11.5, 400, c.faint);
    }
    for week in 0..weeks(st) {
        for (i, r) in a.cut_top(40.0).inset(0.0, 1.0).columns(7, 4.0).into_iter().enumerate() {
            let d = first.add((week * 7 + i) as i64);
            let dj = jalali.then(|| d.to_jalali());
            let on = d == st.day;
            let q = r.center(36.0, 36.0);
            if on {
                ui.p.fill(q, 12.0, c.accent);
            } else if d == today {
                ui.p.stroke(q, 12.0, 1.5, c.accent);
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
            ui.center(&day_num, rect(q.x, q.y - 1.0, q.w, q.h - 4.0), 13.5, 600, col);
            let day_events = st.agenda(d);
            let n = day_events.len().min(3);
            for (k, ev) in day_events.iter().take(n).enumerate() {
                let dot_col = if on { c.on_accent } else { ev.color.unwrap_or(c.accent) };
                ui.p.circle(q.cx() + (k as f32 - (n as f32 - 1.0) / 2.0) * 5.0, q.bottom() - 6.5, 1.8, dot_col);
            }
            let spot_label = if jalali { jalali_long_date(d) } else { long_date(d) };
            ui.spot(q, &spot_label, 12.0, Act::Day(d)).role = Role::Radio(on);
        }
    }
    a.cut_top(8.0);
    let add_r = a.cut_bottom(40.0);
    a.cut_bottom(8.0);
    let list = st.agenda(st.day);
    if st.cfg.home.timeline {
        draw_timeline(ui, &mut a, &list);
    } else {
        draw_agenda_list(ui, &mut a, &list);
    }
    let hint = if st.day == today { tr("Add to today: lunch 13:00") } else { tr("Add to this day: lunch 13:00") };
    ui.field(add_r, Field::Agenda, hint, Some(g::ADD), 13.0);
}

fn draw_agenda_list(ui: &mut Ui, a: &mut Rect, list: &[AgendaItem]) {
    let (st, c) = (ui.st, ui.c);
    let today = st.today();
    if list.is_empty() {
        ui.text(tr("Nothing planned"), a.cut_top(40.0).inset(4.0, 0.0), 13.0, 400, c.dim);
        return;
    }
    for (i, item) in list.iter().take(4).enumerate() {
        if a.h < 38.0 {
            break;
        }
        let mut r = a.cut_top(40.0).inset(0.0, 2.0);
        let past = if item.all_day { st.day < today } else { item.end.max(item.start) < st.now };
        let ongoing = !item.all_day && item.start <= st.now && item.end.max(item.start + 60) > st.now;
        let selected = is_selected_event(st, item);
        let ev_col = item.color.unwrap_or(c.accent);
        ui.p.fill(r, 11.0, if ongoing { ev_col.alpha(0.15) } else { c.card });
        if selected {
            ui.p.stroke(r, 11.0, 1.2, ev_col);
        }
        ui.spot(r, &item.title, 11.0, Act::EventSelect(Some((item.start, item.title.clone()))));
        ui.p.fill(rect(r.x + 7.0, r.y + 7.0, 3.5, r.h - 14.0), 1.7, if past { c.faint } else { ev_col });
        r.cut_left(18.0);
        let when = if item.all_day { tr("All day").to_string() } else { clock(minutes(item.start), st.h24()) };
        ui.text(&when, r.cut_left(62.0), 12.5, 600, if ongoing { ev_col } else { c.dim });
        if let Some(k) = item.own {
            ui.icon_button(r.cut_right(32.0).center(26.0, 26.0), g::CLOSE, tr("Delete"), Act::EventDelete(k));
        }
        if ongoing {
            let nw = ui.p.measure(tr("Now"), 11.0, 600) + 12.0;
            let nb = r.cut_right(nw).center(nw, 19.0);
            ui.p.fill(nb, 7.0, ev_col.alpha(0.22));
            ui.center(tr("Now"), nb, 11.0, 600, ev_col);
            r.cut_right(6.0);
        }
        if i == 3 && list.len() > 4 {
            ui.right(&format!("+{}", list.len() - 4), r.cut_right(34.0).inset(6.0, 0.0), 12.0, 600, c.dim);
        }
        let w = ui.p.measure(&item.title, 13.0, 500).min(r.w);
        ui.text(&item.title, r, 13.0, if ongoing { 600 } else { 400 }, if past { c.dim } else { c.text });
        if !item.place.is_empty() && r.w - w > 60.0 {
            ui.text(&item.place, rect(r.x + w + 10.0, r.y, r.w - w - 18.0, r.h), 12.0, 400, c.faint);
        }
        if selected {
            a.cut_top(4.0);
            let h = detail_height(item).min(a.h);
            if h >= 32.0 {
                draw_event_detail(ui, a.cut_top(h), item);
                a.cut_top(2.0);
            }
        }
    }
}

fn draw_timeline(ui: &mut Ui, a: &mut Rect, list: &[AgendaItem]) {
    let (st, c) = (ui.st, ui.c);
    let today = st.today();
    let all_day: Vec<&AgendaItem> = list.iter().filter(|e| e.all_day).collect();
    let timed: Vec<&AgendaItem> = list.iter().filter(|e| !e.all_day).collect();

    if !all_day.is_empty() {
        let mut strip = a.cut_top(26.0);
        a.cut_top(4.0);
        for item in all_day.iter().take(4) {
            let col = item.color.unwrap_or(c.accent);
            let w = (ui.p.measure(&item.title, 11.5, 600) + 18.0).clamp(56.0, 140.0).min(strip.w);
            if w < 36.0 {
                break;
            }
            let chip = strip.cut_left(w).inset(0.0, 1.0);
            let sel = is_selected_event(st, item);
            ui.p.fill(chip, 8.0, col.alpha(if sel { 0.32 } else { 0.2 }));
            if sel {
                ui.p.stroke(chip, 8.0, 1.0, col);
            }
            ui.center(&item.title, chip.inset(6.0, 0.0), 11.5, 600, c.text);
            ui.spot(chip, &item.title, 8.0, Act::EventSelect(Some((item.start, item.title.clone()))));
            strip.cut_left(6.0);
        }
    }

    let sel_ev = list.iter().find(|e| is_selected_event(st, e));
    let sel_h = sel_ev.map_or(0.0, |e| detail_height(e) + 6.0);
    let tl_h = (a.h - sel_h).clamp(96.0, TIMELINE_H);
    let box_r = a.cut_top(tl_h);
    ui.p.fill(box_r, 12.0, c.card);
    let inner = box_r.inset(8.0, 8.0);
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

    // Hour guide lines (up to 5 evenly spaced marks).
    let step_h = ((end_h - start_h) as f32 / 4.0).ceil().max(1.0) as i64;
    let track_x = inner.x + 48.0;
    let track_w = (inner.w - 50.0).max(40.0);
    let mut h = start_h;
    while h <= end_h {
        let y = y_of((h * 60) as f32);
        ui.p.fill(rect(track_x, y, track_w, 1.0), 0.0, c.line);
        let lbl = clock((h % 24) * 60, st.h24());
        ui.text(&lbl, rect(inner.x, y - 7.0, 44.0, 14.0), 10.5, 400, c.faint);
        h += step_h;
    }

    if timed.is_empty() {
        ui.center(tr("Nothing planned"), rect(track_x, inner.y, track_w, inner.h), 12.5, 400, c.dim);
    } else {
        // Greedy lane assignment in visual pixel space so minimum-height event blocks never overlap.
        let mut lane_bottoms: Vec<f32> = vec![];
        let mut assigned: Vec<(usize, &AgendaItem, i64, f32, f32)> = vec![];
        for e in &timed {
            let sm = minutes(e.start);
            let em = if e.end > e.start { minutes(e.end).max(sm + 25) } else { sm + 45 };
            let y0 = y_of(sm as f32) + 1.0;
            let y1 = y_of(em as f32) - 1.0;
            let bh = (y1 - y0).max(20.0).min((inner.bottom() - y0).max(16.0));
            let lane = lane_bottoms.iter().position(|&bot| bot + 2.0 <= y0).unwrap_or_else(|| {
                lane_bottoms.push(0.0);
                lane_bottoms.len() - 1
            });
            lane_bottoms[lane] = y0 + bh;
            assigned.push((lane, e, sm, y0, bh));
        }
        let lanes = lane_bottoms.len().max(1) as f32;
        let col_w = (track_w - (lanes - 1.0) * 4.0) / lanes;
        for (lane, e, sm, y0, bh) in assigned {
            let r = rect(track_x + lane as f32 * (col_w + 4.0), y0, col_w, bh);
            let col = e.color.unwrap_or(c.accent);
            let sel = is_selected_event(st, e);
            ui.p.fill(r, 7.0, col.alpha(if sel { 0.34 } else { 0.22 }));
            ui.p.fill(rect(r.x + 2.0, r.y + 3.0, 3.0, (r.h - 6.0).max(4.0)), 1.5, col);
            if sel {
                ui.p.stroke(r, 7.0, 1.2, col);
            }
            ui.spot(r, &e.title, 7.0, Act::EventSelect(Some((e.start, e.title.clone()))));
            let label = if r.w > 130.0 { format!("{}  {}", clock(sm, st.h24()), e.title) } else { e.title.clone() };
            ui.text(&label, rect(r.x + 9.0, r.y + 2.0, (r.w - 12.0).max(10.0), (r.h - 4.0).min(18.0)), 11.5, 600, c.text);
        }
    }

    // Current time line when viewing today.
    if st.day == today {
        let cur_m = minutes(st.now) as f32;
        if cur_m >= min_from && cur_m <= min_from + min_span {
            let y = y_of(cur_m);
            ui.p.fill(rect(track_x, y - 0.75, track_w, 1.5), 0.75, c.bad);
            ui.p.circle(track_x, y, 3.5, c.bad);
        }
    }

    if let Some(sel) = sel_ev {
        a.cut_top(6.0);
        let h = detail_height(sel).min(a.h);
        if h >= 32.0 {
            draw_event_detail(ui, a.cut_top(h), sel);
        }
    }
}

fn draw_event_detail(ui: &mut Ui, r: Rect, item: &AgendaItem) {
    let (st, c) = (ui.st, ui.c);
    let ev_col = item.color.unwrap_or(c.accent);
    ui.p.fill(r, 12.0, ev_col.alpha(0.11));
    ui.p.stroke(r, 12.0, 1.0, ev_col.alpha(0.45));
    let mut a = r.inset(12.0, 6.0);
    let mut top = a.cut_top(20.0);
    ui.icon_button(top.cut_right(22.0).center(20.0, 20.0), g::CLOSE, tr("Close"), Act::EventSelect(None));
    let when = if item.all_day {
        tr("All day").to_string()
    } else if item.end > item.start {
        format!("{} – {}", clock(minutes(item.start), st.h24()), clock(minutes(item.end), st.h24()))
    } else {
        clock(minutes(item.start), st.h24())
    };
    let head = if item.place.is_empty() { when } else { format!("{when}  ·  {}", item.place) };
    ui.p.icon(g::CLOCK, top.cut_left(16.0), 12.0, ev_col);
    top.cut_left(6.0);
    ui.text(&head, top, 12.0, 600, c.text);

    if !item.description.is_empty() && a.h >= 24.0 {
        a.cut_top(3.0);
        let desc = item.description.replace('\n', " ");
        let dh = if !item.link.is_empty() { (a.h - 32.0).clamp(16.0, 32.0) } else { a.h.min(34.0) };
        ui.p.text(&desc, a.cut_top(dh), smooth_compose::TextStyle { size: 11.5, weight: 400, align: Align::Left, color: c.dim, wrap: true });
    }
    if !item.link.is_empty() && a.h >= 28.0 {
        a.cut_top(4.0);
        let meet = item.link.contains("meet.google.com") || item.link.contains("zoom.us") || item.link.contains("teams.microsoft.com");
        let lbl = if meet { tr("Join") } else { tr("Open") };
        let bw = (ui.p.measure(lbl, 12.0, 600) + 38.0).clamp(76.0, 130.0);
        ui.button(a.cut_top(26.0).cut_left(bw), Some(g::GLOBE), lbl, Kind::Primary, Act::Url(item.link.clone()));
    }
}
