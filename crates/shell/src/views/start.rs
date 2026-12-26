//! Start and search are one panel: typing turns the first into the second.
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_core::config::StartIconSize;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

const PAD: f32 = 18.0;
pub const ROWS: usize = 7;
const ROW: f32 = 50.0;
/// The card next to the results: its picture, names and button, and a line for everything else that can be done.
const CARD: f32 = 198.0;
const LINE: f32 = 34.0;
const TAB_H: f32 = 26.0;
const TAB_GAP: f32 = 5.0;

struct Metrics {
    tile_w: f32,
    tile_h: f32,
    icon: f32,
    folder_box: f32,
    mini: f32,
    font: f32,
}
fn metrics(st: &State) -> Metrics {
    match st.cfg.search.start_icon_size {
        StartIconSize::Compact => Metrics { tile_w: 78.0, tile_h: 82.0, icon: 32.0, folder_box: 40.0, mini: 14.0, font: 11.5 },
        StartIconSize::Normal => Metrics { tile_w: 90.0, tile_h: 92.0, icon: 40.0, folder_box: 48.0, mini: 18.0, font: 12.0 },
        StartIconSize::Large => Metrics { tile_w: 106.0, tile_h: 108.0, icon: 48.0, folder_box: 56.0, mini: 22.0, font: 12.5 },
    }
}
fn cols(st: &State) -> usize {
    st.cfg.search.start_cols.clamp(6, 10) as usize
}
fn panel_width(st: &State, ctx: Ctx) -> f32 {
    let m = metrics(st);
    (cols(st) as f32 * m.tile_w + PAD * 2.0 + 8.0).clamp(560.0, ctx.w - 24.0)
}

#[derive(Clone)]
struct TabChip {
    label: String,
    folder: Option<usize>,
    add: bool,
    w: f32,
}
fn show_tabs(st: &State) -> bool {
    st.cfg.search.start_tabs && (!st.cfg.bar.start_folders.is_empty() || st.start_folder_adding)
}
fn tab_rows(st: &State, sh: &Shared, avail_w: f32) -> Vec<Vec<TabChip>> {
    if !show_tabs(st) {
        return vec![];
    }
    let mut chips = vec![TabChip { label: tr("All").into(), folder: None, add: false, w: (sh.measure(tr("All"), 12.0, 600, None).0 + 22.0).ceil() }];
    for (i, f) in st.cfg.bar.start_folders.iter().enumerate() {
        let w = (sh.measure(&f.name, 12.0, 600, None).0 + 22.0).clamp(44.0, 148.0).ceil();
        chips.push(TabChip { label: f.name.clone(), folder: Some(i), add: false, w });
    }
    chips.push(TabChip { label: "+".into(), folder: None, add: true, w: 30.0 });

    let mut rows: Vec<Vec<TabChip>> = vec![];
    let mut cur: Vec<TabChip> = vec![];
    let mut used = 0.0;
    for ch in chips {
        let need = if cur.is_empty() { ch.w } else { TAB_GAP + ch.w };
        if !cur.is_empty() && used + need > avail_w {
            rows.push(cur);
            cur = vec![];
            used = 0.0;
        }
        used += if cur.is_empty() { ch.w } else { TAB_GAP + ch.w };
        cur.push(ch);
    }
    if !cur.is_empty() {
        rows.push(cur);
    }
    rows
}
fn tabs_height(st: &State, sh: &Shared, avail_w: f32) -> f32 {
    let n = tab_rows(st, sh, avail_w).len();
    if n == 0 {
        0.0
    } else {
        n as f32 * TAB_H + (n - 1) as f32 * TAB_GAP + 10.0
    }
}

/// What is pinned in Start (excluding apps already placed inside folders): the user's choice, or else the taskbar's pins.
pub fn pinned(st: &State) -> Vec<String> {
    let mut v = match &st.cfg.bar.start_pins {
        Some(p) => p.clone(),
        None => st.pins().to_vec(),
    };
    if !st.cfg.bar.start_folders.is_empty() {
        v.retain(|id| !st.cfg.bar.start_folders.iter().any(|f| f.apps.iter().any(|a| a == id)));
    }
    v
}
fn pinned_count(st: &State) -> usize {
    if let Some(f) = st.start_folder.and_then(|i| st.cfg.bar.start_folders.get(i)) {
        f.apps.len()
    } else {
        st.cfg.bar.start_folders.len() + pinned(st).len()
    }
}
/// The apps listed below the pins.
fn listed(st: &State) -> &[smooth_platform::apps::App] {
    if st.cfg.search.all_apps {
        &st.apps
    } else {
        &[]
    }
}
fn searching(st: &State) -> bool {
    !st.draft(Field::Search).trim().is_empty()
}

pub fn size(st: &State, sh: &Shared, ctx: Ctx) -> (f32, f32) {
    if searching(st) {
        let list = (st.results.len().min(ROWS) as f32 * ROW).max(CARD + 3.0 * LINE);
        // Enough for any of them, so that it stays as it is while going through the list.
        let list = st.results.iter().take(ROWS).map(|h| CARD + h.more.len() as f32 * LINE).fold(list, f32::max);
        return (800.0f32.min(ctx.w - 24.0), PAD + 48.0 + 12.0 + list + 12.0 + 20.0 + PAD);
    }
    let w = panel_width(st, ctx);
    let m = metrics(st);
    let c = cols(st);
    let th = tabs_height(st, sh, w - PAD * 2.0);
    let pins = pinned_count(st).div_ceil(c).clamp(1, 4) as f32;
    let recent = if st.cfg.search.recent { st.recent.len().min(6).div_ceil(2) as f32 } else { 0.0 };
    // Pins, recent files and the beginning of all apps, so that it is clear there is more below.
    let apps = if listed(st).is_empty() { 0.0 } else { 34.0 + 2.2 * m.tile_h };
    let list = 34.0 + pins * m.tile_h + if recent > 0.0 { 34.0 + recent * 48.0 } else { 0.0 } + apps;
    (w, (PAD + 48.0 + 10.0 + th + list + 10.0 + 40.0 + PAD).min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let top = a.cut_top(48.0);
    ui.field(top, Field::Search, tr("Search apps, files and the web"), Some(g::SEARCH), 15.0);
    a.cut_top(10.0);
    if searching(st) {
        a.cut_top(2.0);
        return results(ui, a);
    }

    let rows = tab_rows(st, ui.p.shared(), a.w);
    if !rows.is_empty() {
        for (ri, row) in rows.iter().enumerate() {
            let mut line = a.cut_top(TAB_H);
            for ch in row {
                let r = line.cut_left(ch.w);
                if ch.add {
                    ui.p.fill(r, 11.0, c.track);
                    ui.p.icon(g::ADD, r, 12.0, c.dim);
                    ui.spot(r, tr("New folder"), 11.0, Act::StartFolderAddStart);
                } else {
                    let on = st.start_folder == ch.folder;
                    ui.p.fill(r, 11.0, if on { c.accent } else { c.card });
                    ui.center(&ch.label, r.inset(6.0, 0.0), 12.0, 600, if on { c.on_accent } else { c.text });
                    let s = ui.spot(r, &ch.label, 11.0, Act::StartFolderOpen(ch.folder));
                    s.role = Role::Radio(on);
                    if let Some(idx) = ch.folder {
                        s.alt = Act::Open(What::Menu(Menu::StartFolder(idx)));
                    }
                }
                line.cut_left(TAB_GAP);
            }
            if ri + 1 < rows.len() {
                a.cut_top(TAB_GAP);
            }
        }
        a.cut_top(10.0);
    }

    let mut foot = a.cut_bottom(40.0);
    a.cut_bottom(10.0);
    let m = metrics(st);
    let col_n = cols(st);
    let list = 34.0
        + pinned_count(st).div_ceil(col_n).max(1) as f32 * m.tile_h
        + if recent(st) > 0 { 34.0 + recent(st).div_ceil(2) as f32 * 48.0 } else { 0.0 }
        + if listed(st).is_empty() { 0.0 } else { 34.0 + listed(st).len().div_ceil(col_n) as f32 * m.tile_h };
    ui.out.body = Some((a, list));

    let me = foot.cut_left(260.0);
    let pic = rect(me.x, me.cy() - 15.0, 30.0, 30.0);
    ui.p.fill(pic, 15.0, c.accent);
    let name = if st.user.is_empty() { &st.cfg.general.name } else { &st.user };
    let initial: String = name.chars().next().unwrap_or('S').to_uppercase().collect();
    ui.center(&initial, pic, 13.5, 600, c.on_accent);
    ui.text(name, rect(pic.right() + 10.0, me.y, me.w - 40.0, me.h), 13.0, 600, c.text);
    ui.spot(me.inset(-4.0, 1.0), tr("Account settings"), 16.0, Act::Url("ms-settings:yourinfo".into()));
    for (gl, l, act) in [
        // Behind a menu, so that no single click turns the computer off.
        (g::POWER, tr("Power"), Act::Open(What::Menu(Menu::Power))),
        (g::LOCK, tr("Lock"), Act::Session(Session::Lock)),
        (g::SETTINGS, tr("Windows settings"), Act::Url("ms-settings:".into())),
    ] {
        let b = foot.cut_right(40.0);
        ui.icon_button(b.center(36.0, 36.0), gl, l, act).tip = Some(l.into());
    }
}
fn recent(st: &State) -> usize {
    if st.cfg.search.recent {
        st.recent.len().min(6)
    } else {
        0
    }
}

fn tile(ui: &mut Ui, r: Rect, id: &str, m: &Metrics, draggable: bool) {
    let name = ui.st.app_name(id);
    let q = r.inset(3.0, 3.0);
    let s = ui.spot(q, &name, 14.0, Act::Launch(id.into()));
    s.alt = Act::Open(What::Menu(Menu::StartApp(id.into())));
    if draggable {
        s.drag = Some(id.into());
    }
    let key = ui.st.cfg.bar.icons.get(id).map_or(id, |s| s.as_str());
    let top_pad = ((q.h - m.icon - 24.0) * 0.45).max(6.0);
    ui.picture(&IconRef::App(key.into()), rect(q.cx() - m.icon / 2.0, q.y + top_pad, m.icon, m.icon));
    ui.center(&name, rect(q.x + 4.0, q.bottom() - 25.0, q.w - 8.0, 19.0), m.font, 400, ui.c.text);
}

fn folder_tile(ui: &mut Ui, r: Rect, idx: usize, name: &str, apps: &[String], m: &Metrics) {
    let c = ui.c;
    let q = r.inset(3.0, 3.0);
    ui.spot(q, name, 14.0, Act::StartFolderOpen(Some(idx))).alt = Act::Open(What::Menu(Menu::StartFolder(idx)));
    let top_pad = ((q.h - m.folder_box - 22.0) * 0.45).max(5.0);
    let box_r = rect(q.cx() - m.folder_box / 2.0, q.y + top_pad, m.folder_box, m.folder_box);
    ui.p.fill(box_r, 12.0, c.card);
    ui.p.stroke(box_r, 12.0, 1.0, c.line);
    if apps.is_empty() {
        ui.p.icon(g::FOLDER, box_r, m.icon * 0.5, c.dim);
    } else {
        let gap = (m.folder_box - 2.0 * m.mini) / 3.0;
        for (i, id) in apps.iter().take(4).enumerate() {
            let (col, row) = ((i % 2) as f32, (i / 2) as f32);
            let ir = rect(box_r.x + gap + col * (m.mini + gap), box_r.y + gap + row * (m.mini + gap), m.mini, m.mini);
            let key = ui.st.cfg.bar.icons.get(id).map_or(id.as_str(), |s| s.as_str());
            ui.picture(&IconRef::App(key.into()), ir);
        }
    }
    ui.center(name, rect(q.x + 4.0, q.bottom() - 25.0, q.w - 8.0, 19.0), m.font, 400, c.text);
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let m = metrics(st);
    let col_n = cols(st);
    let mut a = ui.p.area();
    if let Some((idx, folder)) = st.start_folder.and_then(|i| Some((i, st.cfg.bar.start_folders.get(i)?))) {
        let mut head = a.cut_top(34.0).inset(4.0, 0.0);
        ui.icon_button(head.cut_left(30.0).center(28.0, 28.0), g::BACK, tr("Back"), Act::StartFolderOpen(None));
        head.cut_left(6.0);
        if st.start_folder_adding {
            ui.field(head.cut_right(190.0).inset(0.0, 2.0), Field::StartFolder, tr("New folder…"), Some(g::ADD), 12.0);
            head.cut_right(6.0);
        }
        ui.icon_button(head.cut_right(30.0).center(28.0, 28.0), g::DELETE, tr("Delete folder"), Act::StartFolderDelete(idx));
        ui.text(&folder.name, head, 13.5, 600, c.text);
        if folder.apps.is_empty() {
            ui.text(tr("Right-click an app to add it to this folder"), a.cut_top(m.tile_h).inset(6.0, 0.0), 13.0, 400, c.faint);
        }
        for row in folder.apps.chunks(col_n) {
            for (id, r) in row.iter().zip(a.cut_top(m.tile_h).columns(col_n, 0.0)) {
                tile(ui, r, id, &m, true);
            }
        }
    } else {
        let mut head = a.cut_top(34.0).inset(6.0, 0.0);
        if st.start_folder_adding {
            ui.field(head.cut_right(190.0).inset(0.0, 2.0), Field::StartFolder, tr("New folder…"), Some(g::ADD), 12.0);
        } else {
            let lbl = tr("New folder");
            let w = ui.p.measure(lbl, 12.5, 600) + 46.0;
            ui.button(head.cut_right(w).inset(0.0, 3.0), Some(g::ADD), lbl, Kind::Quiet, Act::StartFolderAddStart);
        }
        ui.text(tr("Pinned"), head, 13.0, 600, c.dim);
        let pins = pinned(st);
        let total = st.cfg.bar.start_folders.len() + pins.len();
        if total == 0 {
            ui.text(tr("Right-click an app to pin it here"), a.cut_top(m.tile_h).inset(6.0, 0.0), 13.0, 400, c.faint);
        }
        enum PinItem<'a> {
            Folder(usize, &'a str, &'a [String]),
            App(&'a str),
        }
        let mut items: Vec<PinItem> = st.cfg.bar.start_folders.iter().enumerate().map(|(i, f)| PinItem::Folder(i, &f.name, &f.apps)).collect();
        items.extend(pins.iter().map(|id| PinItem::App(id)));
        for row in items.chunks(col_n) {
            for (item, r) in row.iter().zip(a.cut_top(m.tile_h).columns(col_n, 0.0)) {
                match item {
                    PinItem::Folder(i, name, apps) => folder_tile(ui, r, *i, name, apps, &m),
                    PinItem::App(id) => tile(ui, r, id, &m, true),
                }
            }
        }
    }
    if recent(st) > 0 {
        ui.text(tr("Recent"), a.cut_top(34.0).inset(6.0, 0.0), 13.0, 600, c.dim);
        for row in st.recent[..recent(st)].chunks(2) {
            for ((name, path), mut r) in row.iter().zip(a.cut_top(48.0).columns(2, 6.0)) {
                r = r.inset(2.0, 2.0);
                ui.spot(r, name, 12.0, Act::Url(path.clone())).alt = Act::Open(What::Menu(Menu::File(path.clone())));
                r.cut_left(8.0);
                ui.picture(&IconRef::File(path.clone()), r.cut_left(28.0).center(26.0, 26.0));
                r.cut_left(10.0);
                ui.text(name, r, 12.5, 400, c.text);
            }
        }
    }
    // The list takes a moment after the start.
    if !listed(st).is_empty() {
        ui.text(tr("All apps"), a.cut_top(34.0).inset(6.0, 0.0), 13.0, 600, c.dim);
    }
    for row in listed(st).chunks(col_n) {
        for (app, r) in row.iter().zip(a.cut_top(m.tile_h).columns(col_n, 0.0)) {
            tile(ui, r, &app.id, &m, true);
        }
    }
}

fn results(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut foot = a.cut_bottom(20.0);
    for (key, what) in [("Enter", tr("Open")), ("Ctrl + Enter", tr("As administrator")), ("↑ ↓", tr("Choose")), ("Esc", tr("Close"))] {
        let w = ui.p.measure(key, 11.0, 600) + 12.0;
        let k = foot.cut_left(w);
        ui.p.fill(k, 6.0, c.track);
        ui.center(key, k, 11.0, 600, c.dim);
        foot.cut_left(7.0);
        let w = ui.p.measure(what, 11.5, 400) + 18.0;
        ui.text(what, foot.cut_left(w), 11.5, 400, c.faint);
    }
    a.cut_bottom(12.0);
    let mut side = a.cut_right(a.w * 0.4);
    a.cut_right(14.0);
    if st.results.is_empty() {
        ui.empty(a, g::SEARCH, tr("Nothing found"), st.draft(Field::Search));
        return;
    }
    for (i, h) in st.results.iter().take(ROWS).enumerate() {
        let r = a.cut_top(ROW);
        let q = r.inset(0.0, 1.5);
        if i == st.selected {
            ui.out.ring = Some((q, 13.0));
        }
        let s = ui.spot(q, &format!("{}. {}", h.title, h.kind), 13.0, Act::Result(i));
        s.role = Role::Radio(i == st.selected);
        s.alt = match (&h.act, &h.icon) {
            (Act::Launch(id), _) => Act::Open(What::Menu(Menu::StartApp(id.clone()))),
            (_, IconRef::File(p)) => Act::Open(What::Menu(Menu::File(p.clone()))),
            _ => Act::None,
        };
        let mut r = q.inset(10.0, 0.0);
        ui.picture(&h.icon, r.cut_left(30.0).center(28.0, 28.0));
        r.cut_left(12.0);
        let w = ui.p.measure(h.kind, 11.5, 400) + 4.0;
        ui.right(h.kind, r.cut_right(w), 11.5, 400, c.faint);
        r.cut_right(8.0);
        if h.sub.is_empty() {
            ui.text(&h.title, r, 13.5, 600, c.text);
        } else {
            ui.text(&h.title, rect(r.x, r.y + 5.0, r.w, 20.0), 13.5, 600, c.text);
            ui.text(&h.sub, rect(r.x, r.y + 24.0, r.w, 17.0), 11.5, 400, c.dim);
        }
    }
    let Some(h) = st.results.get(st.selected) else { return };
    ui.card(side);
    side = side.inset(14.0, 16.0);
    let file = matches!(h.icon, IconRef::File(_));
    let pic = side.cut_top(if file { 76.0 } else { 62.0 });
    match &h.icon {
        IconRef::File(p) => ui.picture(&IconRef::File(format!("preview:{p}")), pic.center(110.0, 72.0)),
        i => ui.picture(i, pic.center(58.0, 58.0)),
    }
    side.cut_top(10.0);
    ui.center(&h.title, side.cut_top(24.0), 16.0, 600, c.text);
    ui.center(if h.sub.is_empty() { h.kind } else { &h.sub }, side.cut_top(20.0), 12.0, 400, c.dim);
    side.cut_top(12.0);
    ui.button(side.cut_top(36.0), None, tr("Open"), Kind::Primary, Act::Result(st.selected));
    for (gl, l, act) in &h.more {
        if side.h < LINE {
            break;
        }
        side.cut_top(2.0);
        let mut r = side.cut_top(32.0);
        let bad = *gl == g::DELETE;
        ui.spot(r, l, 10.0, act.clone());
        r.cut_left(10.0);
        ui.p.icon(*gl, r.cut_left(18.0), 14.0, if bad { c.bad } else { c.dim });
        r.cut_left(10.0);
        ui.text(l, r, 13.0, 400, if bad { c.bad } else { c.text });
    }
}
