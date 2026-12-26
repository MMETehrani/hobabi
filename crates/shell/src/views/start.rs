//! Start and search are one panel: typing turns the first into the second.
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_compose::Align;
use smooth_core::categories::{self, AppMeta};
use smooth_core::config::StartIconSize;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use std::collections::HashMap;

const PAD: f32 = 20.0;
const SEARCH_H: f32 = 42.0;
const NAV_H: f32 = 34.0;
const FOOTER_H: f32 = 40.0;
const PHONE_GAP: f32 = 22.0;
const PHONE_W: f32 = 264.0;
pub const ROWS: usize = 7;
const ROW: f32 = 50.0;
/// The card next to the results: its picture, names and button, and a line for everything else that can be done.
const CARD: f32 = 198.0;
const LINE: f32 = 34.0;
const LIB_POD_SZ: f32 = 144.0;
const LIB_POD_H: f32 = LIB_POD_SZ + 30.0;
const LIB_GAP: f32 = 16.0;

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
        StartIconSize::Compact => Metrics { tile_w: 80.0, tile_h: 92.0, icon: 32.0, folder_box: 42.0, mini: 15.0, font: 11.0 },
        StartIconSize::Normal => Metrics { tile_w: 90.0, tile_h: 102.0, icon: 40.0, folder_box: 48.0, mini: 18.0, font: 11.5 },
        StartIconSize::Large => Metrics { tile_w: 104.0, tile_h: 116.0, icon: 48.0, folder_box: 56.0, mini: 22.0, font: 12.0 },
    }
}
/// The Phone Link companion only joins Start when enabled, connected, not searching, and the screen fits both.
fn show_phone(st: &State, ctx: Ctx) -> bool {
    st.cfg.search.phone_link && st.phone.connected && !searching(st) && ctx.w >= panel_width(st, ctx) + PHONE_GAP + PHONE_W + 24.0
}
fn cols(st: &State) -> usize {
    st.cfg.search.start_cols.clamp(6, 10) as usize
}
fn panel_width(st: &State, ctx: Ctx) -> f32 {
    let m = metrics(st);
    (cols(st) as f32 * m.tile_w + PAD * 2.0 + 8.0).clamp(640.0, ctx.w - 32.0)
}

pub fn category_glyph(name: &str) -> char {
    match name {
        "Develop" => g::CODE,
        "AI" => g::BOLT,
        "Browsers" => g::GLOBE,
        "Social" => g::PERSON,
        "Creative" => g::BRUSH,
        "Office" => g::FILE,
        "Media" => g::PLAY,
        "Games" => g::SPEED,
        "Network" => g::NETWORK,
        "Utilities" => g::SETTINGS,
        _ => g::FOLDER,
    }
}

pub fn category_label(name: &str) -> String {
    if let Some(&k) = categories::ALL.iter().find(|&&c| c.eq_ignore_ascii_case(name)) {
        tr(k).into()
    } else {
        name.to_string()
    }
}

pub fn usage_rank(st: &State) -> HashMap<String, usize> {
    st.screen.recent_apps(st.today(), 80).into_iter().enumerate().map(|(i, id)| (id, i)).collect()
}

pub fn grouped_categories(st: &State) -> Vec<(String, Vec<String>)> {
    let metas: Vec<AppMeta<'_>> = st.apps.iter().map(|a| AppMeta { id: &a.id, name: &a.name, target: &a.target }).collect();
    let rank = usage_rank(st);
    categories::group(&metas, &st.cfg.search.app_categories, &st.cfg.search.hidden_categories, &rank).into_iter().map(|(cat, ids)| (cat, ids.into_iter().map(str::to_string).collect())).collect()
}

/// The two clean Start views (`Pinned` and `Library`), switched with a click or `Tab`.
pub fn tabs(st: &State) -> Vec<(String, char, StartTab)> {
    let mut out = vec![(tr("Pinned").into(), g::PIN, StartTab::Pinned)];
    if st.cfg.search.library_tab {
        out.push((tr("Library").into(), g::APPS, StartTab::Library));
    }
    out
}

fn header_h(st: &State) -> f32 {
    if st.cfg.search.library_tab {
        SEARCH_H + 10.0 + NAV_H
    } else {
        SEARCH_H
    }
}

/// Whether two app identifiers refer to the same app (case-insensitive ID or resolved executable target).
pub fn same_app(st: &State, a: &str, b: &str) -> bool {
    if a.eq_ignore_ascii_case(b) {
        return true;
    }
    fn norm<'a>(st: &'a State, s: &'a str) -> &'a str {
        if let Some(app) = st.app(s).or_else(|| st.apps.iter().find(|x| x.id.eq_ignore_ascii_case(s))) {
            if !app.target.is_empty() {
                return app.target.as_str();
            }
            return app.id.as_str();
        }
        s
    }
    norm(st, a).eq_ignore_ascii_case(norm(st, b))
}

/// What is pinned in Start (excluding apps already placed inside folders): the user's choice, or else the taskbar's pins.
pub fn pinned(st: &State) -> Vec<String> {
    let mut v = match &st.cfg.bar.start_pins {
        Some(p) => p.clone(),
        None => st.pins().to_vec(),
    };
    if !st.cfg.bar.start_folders.is_empty() {
        v.retain(|id| !st.cfg.bar.start_folders.iter().any(|f| f.apps.iter().any(|a| same_app(st, a, id))));
    }
    v
}

/// True if an app is pinned anywhere in Start — either loose in Pinned OR inside any Start folder.
pub fn is_pinned(st: &State, id: &str) -> bool {
    pinned(st).iter().any(|p| same_app(st, p, id)) || st.cfg.bar.start_folders.iter().any(|f| f.apps.iter().any(|a| same_app(st, a, id)))
}
fn most_used(st: &State) -> Vec<String> {
    if !st.cfg.search.most_used {
        return vec![];
    }
    st.screen.recent_apps(st.today(), 24).into_iter().filter(|id| st.app(id).is_some()).take(cols(st)).collect()
}
fn listed(st: &State) -> &[smooth_platform::apps::App] {
    if st.cfg.search.all_apps {
        &st.apps
    } else {
        &[]
    }
}
fn phone_pane(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let p = &st.phone;

    // Footer aligned with Start's bottom bar.
    let mut foot = a.cut_bottom(FOOTER_H);
    a.cut_bottom(8.0);
    let set_btn = foot.cut_right(36.0).center(34.0, 34.0);
    ui.icon_button(set_btn, g::SETTINGS, tr("Phone Link settings"), Act::Url(p.settings_url.clone())).tip = Some(tr("Phone Link settings").into());
    if let Some(screen_url) = &p.screen_url {
        foot.cut_right(4.0);
        let scr_btn = foot.cut_right(36.0).center(34.0, 34.0);
        ui.icon_button(scr_btn, g::CAST, tr("Phone screen"), Act::Url(screen_url.clone())).tip = Some(tr("Phone screen").into());
    }
    foot.cut_right(6.0);
    ui.button(foot.inset(0.0, 3.0), Some(g::MOBILE), tr("Phone Link"), Kind::Normal, Act::Url(p.open_url.clone())).tip = Some(tr("Open Phone Link").into());

    // Header card: borderless phone screen preview, device name, status and battery.
    let head = a.cut_top(86.0);
    ui.card(head);
    let head_url = p.screen_url.clone().unwrap_or_else(|| p.open_url.clone());
    let head_tip = if p.screen_url.is_some() { tr("Phone screen") } else { tr("Open Phone Link") };
    ui.spot(head, head_tip, 16.0, Act::Url(head_url)).tip = Some(head_tip.into());
    let mut inner = head.inset(12.0, 11.0);
    let bezel = inner.cut_left(38.0).center(38.0, 64.0);
    ui.p.fill(bezel, 9.0, c.well);
    if let Some(bmp) = &p.screen_thumb {
        ui.p.image(bmp, bezel.inset(2.0, 2.0), 7.0, 1.0);
    } else {
        ui.p.icon(g::MOBILE, bezel, 20.0, c.accent);
    }
    inner.cut_left(12.0);
    let title = if p.device_name.is_empty() { tr("Phone Link") } else { p.device_name.as_str() };
    ui.text(title, inner.cut_top(22.0), 14.0, 600, c.text);
    let mut st_row = inner.cut_top(18.0);
    let dot_col = if p.connected { c.good } else { c.faint };
    ui.p.circle(st_row.x + 4.0, st_row.cy(), 3.5, dot_col);
    st_row.cut_left(13.0);
    let st_label = if p.connected { tr("Connected") } else { tr("Not connected") };
    ui.text(st_label, st_row, 11.5, 400, c.dim);
    inner.cut_top(4.0);
    let mut badges = inner.cut_top(20.0);
    if let Some(pct) = p.battery {
        let idx = ((pct as usize + 5) / 10).min(10);
        let bcol = if pct <= 15 {
            c.bad
        } else if pct >= 80 {
            c.good
        } else {
            c.dim
        };
        let pct_s = format!("{pct}%");
        let bw = ui.p.measure(&pct_s, 11.5, 600).ceil() + 38.0;
        let pill = badges.cut_left(bw.min(badges.w));
        ui.p.fill(pill, 7.0, c.well);
        let mut pr = pill.inset(6.0, 0.0);
        ui.p.icon(g::BATTERY[idx], pr.cut_left(15.0), 13.0, bcol);
        pr.cut_left(4.0);
        ui.text(&pct_s, pr, 11.5, 600, c.text);
        badges.cut_left(6.0);
    }
    if p.bluetooth && badges.w >= 24.0 {
        let bt = badges.cut_left(24.0);
        ui.p.fill(bt, 7.0, c.well);
        ui.p.icon(g::BLUETOOTH, bt, 12.0, c.accent);
    }

    // 2x2 Quick Actions grid (Calls, Messages, Photos, Send files).
    a.cut_top(10.0);
    let actions = [
        (g::PHONE, tr("Calls"), tr("Open dialer and calls"), &p.calls_url),
        (g::MESSAGE, tr("Messages"), tr("View and send messages"), &p.messages_url),
        (g::PICTURE, tr("Photos"), tr("Browse recent photos"), &p.photos_url),
        (g::SHARE, tr("Send files"), tr("Send files to your phone"), &p.files_url),
    ];
    for (row_idx, pair) in actions.chunks(2).enumerate() {
        if row_idx > 0 {
            a.cut_top(8.0);
        }
        let row = a.cut_top(58.0);
        for ((gl, label, tip, url), cell) in pair.iter().zip(row.columns(2, 8.0)) {
            ui.card(cell);
            let sp = ui.spot(cell, label, 14.0, Act::Url((*url).clone()));
            sp.tip = Some((*tip).into());
            ui.p.icon(*gl, rect(cell.x, cell.y + 8.0, cell.w, 24.0), 17.0, c.accent);
            ui.center(label, rect(cell.x + 6.0, cell.bottom() - 22.0, cell.w - 12.0, 16.0), 11.5, 500, c.text);
        }
    }

    // Recent phone activity (messages, calls, photos).
    a.cut_top(12.0);
    ui.text(tr("Recent activity"), a.cut_top(24.0).inset(4.0, 0.0), 12.5, 600, c.dim);
    if p.recent.is_empty() {
        ui.para(tr("Open Phone Link to see recent calls, messages and photos"), a.inset(4.0, 6.0), 11.5, c.faint);
        return;
    }
    for item in &p.recent {
        if a.h < 46.0 {
            break;
        }
        let row = a.cut_top(48.0).inset(0.0, 2.0);
        let sp = ui.spot(row, &item.title, 12.0, Act::Url(item.url.clone()));
        if !item.tip.is_empty() {
            sp.tip = Some(item.tip.clone());
        }
        let mut r = row.inset(6.0, 0.0);
        let thumb_r = r.cut_left(34.0).center(34.0, 34.0);
        if let Some(bmp) = &item.thumb {
            ui.p.image(bmp, thumb_r, if item.round { 17.0 } else { 8.0 }, 1.0);
        } else {
            ui.p.fill(thumb_r, if item.round { 17.0 } else { 8.0 }, c.track);
            let gl = match item.kind {
                smooth_core::phone::RecentKind::Message => g::MESSAGE,
                smooth_core::phone::RecentKind::Call => g::PHONE,
                smooth_core::phone::RecentKind::Photo => g::PICTURE,
                smooth_core::phone::RecentKind::Other => g::MOBILE,
            };
            ui.p.icon(gl, thumb_r, 15.0, c.dim);
        }
        r.cut_left(10.0);
        if item.sub.is_empty() {
            ui.text(&item.title, r, 12.5, 600, c.text);
        } else {
            ui.text(&item.title, rect(r.x, r.y + 5.0, r.w, 18.0), 12.5, 600, c.text);
            ui.text(&item.sub, rect(r.x, r.y + 23.0, r.w, 16.0), 11.5, 400, c.dim);
        }
    }
}
fn recent(st: &State) -> usize {
    if st.cfg.search.recent {
        st.recent.len().min(6)
    } else {
        0
    }
}
fn searching(st: &State) -> bool {
    !st.draft(Field::Search).trim().is_empty()
}

fn body_total(st: &State, body_w: f32) -> f32 {
    let m = metrics(st);
    let col_n = cols(st);
    match &st.start_tab {
        StartTab::Library if st.cfg.search.library_tab => {
            let cats = grouped_categories(st);
            let card_cols = (body_w / 160.0).floor().clamp(3.0, 4.0) as usize;
            let rows = cats.len().div_ceil(card_cols).max(1);
            rows as f32 * (LIB_POD_H + LIB_GAP) + 8.0
        }
        _ => {
            let pin_n = st.cfg.bar.start_folders.len() + pinned(st).len();
            let mu = most_used(st).len();
            let pin_head = if st.cfg.search.library_tab && !st.start_folder_adding { 4.0 } else { 32.0 };
            pin_head
                + pin_n.div_ceil(col_n).max(1) as f32 * m.tile_h
                + if mu > 0 { 12.0 + 30.0 + m.tile_h + 14.0 } else { 0.0 }
                + if recent(st) > 0 { 36.0 + recent(st).div_ceil(2) as f32 * 48.0 } else { 0.0 }
                + if listed(st).is_empty() { 0.0 } else { 36.0 + listed(st).len().div_ceil(col_n) as f32 * m.tile_h }
                + 8.0
        }
    }
}

pub fn size(st: &State, _sh: &Shared, ctx: Ctx) -> (f32, f32) {
    if searching(st) {
        let list = (st.results.len().min(ROWS) as f32 * ROW).max(CARD + 3.0 * LINE);
        let list = st.results.iter().take(ROWS).map(|h| CARD + h.more.len() as f32 * LINE).fold(list, f32::max);
        return (800.0f32.min(ctx.w - 24.0), PAD + 48.0 + 12.0 + list + 12.0 + 20.0 + PAD);
    }
    let main_w = panel_width(st, ctx);
    let inner_w = main_w - PAD * 2.0;
    let desired = body_total(st, inner_w).clamp(400.0, 580.0);
    let max_h = (ctx.h - 36.0).min(760.0);
    let phone = show_phone(st, ctx);
    let w = if phone { (main_w + PHONE_GAP + PHONE_W).min(ctx.w - 24.0) } else { main_w };
    let min_h = if phone { 490.0 } else { 0.0 };
    (w, (PAD + header_h(st) + 12.0 + desired + 8.0 + FOOTER_H + PAD).max(min_h).min(max_h))
}

pub fn draw(ui: &mut Ui) {
    let st = ui.st;
    if searching(st) {
        let mut a = ui.p.area().inset(PAD, PAD);
        let top = a.cut_top(48.0);
        ui.field(top, Field::Search, tr("Search apps, files and the web"), Some(g::SEARCH), 15.0);
        a.cut_top(12.0);
        return results(ui, a);
    }

    let mut a = ui.p.area().inset(PAD, 18.0);
    if show_phone(st, ui.ctx) {
        let phone = a.cut_right(PHONE_W);
        a.cut_right(PHONE_GAP);
        phone_pane(ui, phone);
    }
    draw_header(ui, a.cut_top(header_h(st)));
    a.cut_top(12.0);
    let foot = a.cut_bottom(FOOTER_H);
    a.cut_bottom(8.0);
    ui.out.body = Some((a, body_total(st, a.w)));
    draw_footer(ui, foot);
}

/// Minimal borderless header matching Smooth's native soft-pill aesthetic:
/// pure filled search bar + native `ui.segments` `Pinned | Library` switcher (zero strokes).
fn draw_header(ui: &mut Ui, mut r: Rect) {
    let st = ui.st;
    let search_r = r.cut_top(SEARCH_H);
    ui.field(search_r, Field::Search, tr("Search apps, files and the web"), Some(g::SEARCH), 14.5);
    if st.cfg.search.library_tab {
        r.cut_top(10.0);
        let nav = r.cut_top(NAV_H);
        let on_lib = st.start_tab == StartTab::Library;
        let items = [(tr("Pinned").to_string(), !on_lib, Act::StartTabSelect(StartTab::Pinned)), (tr("Library").to_string(), on_lib, Act::StartTabSelect(StartTab::Library))];
        ui.segments(nav.center(188.0, NAV_H), &items);
    }
}

fn draw_footer(ui: &mut Ui, mut foot: Rect) {
    let (st, c) = (ui.st, ui.c);
    let me = foot.cut_left(220.0);
    let pic = rect(me.x + 2.0, me.cy() - 14.0, 28.0, 28.0);
    ui.p.fill(pic, 14.0, c.accent);
    let name = if st.user.is_empty() { &st.cfg.general.name } else { &st.user };
    let initial: String = name.chars().next().unwrap_or('S').to_uppercase().collect();
    ui.center(&initial, pic, 12.5, 600, c.on_accent);
    ui.text(name, rect(pic.right() + 9.0, me.y, (me.w - 40.0).max(20.0), me.h), 12.5, 600, c.text);
    ui.spot(me, tr("Account settings"), 11.0, Act::Url("ms-settings:yourinfo".into()));

    for (gl, l, act) in [(g::POWER, tr("Power"), Act::Open(What::Menu(Menu::Power))), (g::LOCK, tr("Lock"), Act::Session(Session::Lock))] {
        let b = foot.cut_right(38.0);
        ui.icon_button(b.center(34.0, 34.0), gl, l, act).tip = Some(l.into());
    }
}

fn is_running(st: &State, id: &str) -> bool {
    st.tasks.iter().any(|t| t.id == id && !t.windows.is_empty())
}
fn is_active_app(st: &State, id: &str) -> bool {
    st.tasks.iter().any(|t| t.id == id && t.windows.contains(&st.active))
}

/// Tile used inside morphing FolderPop & CategoryPop windows.
pub fn draw_popup_tile(ui: &mut Ui, r: Rect, id: &str, draggable: bool) {
    let m = Metrics { tile_w: 96.0, tile_h: 104.0, icon: 42.0, folder_box: 50.0, mini: 18.0, font: 11.5 };
    tile(ui, r, id, &m, draggable, if draggable { Some("pop") } else { None });
}

fn tile(ui: &mut Ui, r: Rect, id: &str, m: &Metrics, draggable: bool, sprite_ns: Option<&str>) {
    let name = ui.st.app_name(id);
    let q = r.inset(3.0, 3.0);
    let s = ui.spot(q, &name, 16.0, Act::Launch(id.into()));
    s.alt = Act::Open(What::Menu(Menu::StartApp(id.into())));
    if draggable {
        s.drag = Some(id.into());
    }
    let lifted = draggable && ui.st.dragging_start.as_deref() == Some(id);
    let merging = draggable && ui.st.drag_merge_app.as_deref() == Some(id);
    let key = ui.st.cfg.bar.icons.get(id).map_or(id, |s| s.as_str());
    let running = is_running(ui.st, id);
    let active = running && is_active_app(ui.st, id);

    if let Some(ns) = sprite_ns {
        // Emit as an animated GPU Body sprite so reordering glides smoothly across the grid!
        let icon = ui.st.icon(key);
        ui.out.sprites.push(Sprite {
            key: format!("{ns}:{id}"),
            r,
            draw: Drawn::StartApp { icon, name, icon_sz: m.icon, folder_box: m.folder_box, mini: m.mini, font: m.font, running, active, lifted, merging },
            magnify: false,
        });
        return;
    }

    let icon_r = rect(q.cx() - m.icon / 2.0, q.y + 8.0, m.icon, m.icon);
    let rad = (m.icon * 0.24).round();
    if lifted {
        ui.p.fill(icon_r, rad, ui.c.well);
    } else if merging {
        let box_r = rect(q.cx() - m.folder_box / 2.0, q.y + 5.0, m.folder_box, m.folder_box).inset(-4.0, -4.0);
        ui.p.fill(box_r, 18.0, ui.c.accent.alpha(0.28));
        let gap = (m.folder_box - 2.0 * m.mini) / 3.0;
        let mini_rad = (m.mini * 0.24).round();
        let ir = rect(q.cx() - m.folder_box / 2.0 + gap, q.y + 5.0 + gap, m.mini, m.mini);
        ui.picture_rounded(&IconRef::App(key.into()), ir, mini_rad);
        let slot2 = rect(ir.right() + gap, ir.y, m.mini, m.mini);
        ui.p.fill(slot2, mini_rad, ui.c.accent.alpha(0.42));
    } else {
        ui.picture_rounded(&IconRef::App(key.into()), icon_r, rad);
        if running {
            let w = if active { 12.0 } else { 5.0 };
            let col = if active { ui.c.accent } else { ui.c.faint };
            ui.p.fill(rect(q.cx() - w / 2.0, icon_r.bottom() + 4.0, w, 2.5), 1.25, col);
        }
    }
    let label_y = icon_r.bottom() + 10.0;
    let label_h = (q.bottom() - label_y - 2.0).max(32.0);
    let label_txt = if merging { format!("+ {}", tr("Folder")) } else { name };
    let label_col = if merging {
        ui.c.accent
    } else if lifted {
        ui.c.faint
    } else {
        ui.c.text
    };
    ui.p.text(
        &label_txt,
        rect(q.x + 2.0, label_y, q.w - 4.0, label_h),
        smooth_compose::TextStyle { size: m.font, weight: if merging { 600 } else { 400 }, align: Align::Center, color: label_col, wrap: true },
    );
}

fn folder_tile(ui: &mut Ui, r: Rect, idx: usize, name: &str, apps: &[String], m: &Metrics) {
    let q = r.inset(3.0, 3.0);
    let drag_key = format!("folder:{idx}");
    let lifted = ui.st.dragging_start.as_deref() == Some(drag_key.as_str());
    let targeted = ui.st.drag_over_folder == Some(idx);
    // Click morphs this folder squircle into the centered glass popup; drag reorders folders live.
    let s = ui.spot(q, name, 16.0, Act::Open(What::Menu(Menu::FolderPop(idx))));
    s.alt = Act::Open(What::Menu(Menu::StartFolder(idx)));
    s.drag = Some(drag_key);

    // Stable sprite key based on folder identity so dragging a folder glides smoothly with GPU spring physics!
    let stable_key = match apps.first() {
        Some(first) => format!("fld:{name}:{first}"),
        None => format!("fld:{name}:empty:{idx}"),
    };
    let mut icons = Vec::with_capacity(4);
    let mut names = Vec::with_capacity(4);
    for id in apps.iter().take(4) {
        let key = ui.st.cfg.bar.icons.get(id).map_or(id.as_str(), |s| s.as_str());
        icons.push(ui.st.icon(key));
        names.push(ui.st.app_name(id));
    }
    ui.out.sprites.push(Sprite {
        key: stable_key,
        r,
        draw: Drawn::StartFolder { name: name.to_string(), icons, names, folder_box: m.folder_box, mini: m.mini, font: m.font, lifted, targeted },
        magnify: false,
    });
}

/// Clean iOS / VisionOS style App Library glass pod:
/// pure frosted squircle holding crisp rounded app icons directly (no nested boxy wells) + clean label underneath.
fn library_card(ui: &mut Ui, r: Rect, cat: &str, apps: &[String]) {
    let (st, c) = (ui.st, ui.c);
    let label = category_label(cat);
    let pod_sz = r.w.min(LIB_POD_SZ);
    let pod = rect(r.cx() - pod_sz / 2.0, r.y, pod_sz, pod_sz);

    // Pure borderless frosted glass squircle surface (matching Smooth's soft-fill design).
    ui.p.fill_gradient(pod, 26.0, &[(0.0, c.raised), (1.0, c.card)], false);

    // Clicking the pod background or label below morphs the pod smoothly into the centered CategoryPop!
    let bg_spot = ui.spot(pod, &label, 26.0, Act::Open(What::Menu(Menu::CategoryPop(cat.to_string()))));
    bg_spot.alt = Act::Open(What::Menu(Menu::StartCategory(cat.to_string())));

    let inner = pod.inset(12.0, 12.0);
    let gap = 10.0;
    let cell_sz = (inner.w - gap) / 2.0;
    let slots = [
        rect(inner.x, inner.y, cell_sz, cell_sz),
        rect(inner.x + cell_sz + gap, inner.y, cell_sz, cell_sz),
        rect(inner.x, inner.y + cell_sz + gap, cell_sz, cell_sz),
        rect(inner.x + cell_sz + gap, inner.y + cell_sz + gap, cell_sz, cell_sz),
    ];

    let direct = if apps.len() > 4 { 3 } else { apps.len() };
    for (i, id) in apps.iter().take(direct).enumerate() {
        let cell = slots[i];
        let icon_sz = (cell_sz - 4.0).clamp(36.0, 52.0);
        let icon_r = cell.center(icon_sz, icon_sz);
        let name = st.app_name(id);
        let sp = ui.spot(cell, &name, 14.0, Act::Launch(id.clone()));
        sp.alt = Act::Open(What::Menu(Menu::StartApp(id.clone())));
        sp.tip = Some(name);
        let key = st.cfg.bar.icons.get(id).map_or(id.as_str(), |s| s.as_str());
        ui.picture_rounded(&IconRef::App(key.into()), icon_r, (icon_sz * 0.24).round());
        if is_running(st, id) {
            ui.p.fill(rect(cell.cx() - 4.0, cell.bottom() - 1.5, 8.0, 2.2), 1.1, if is_active_app(st, id) { c.accent } else { c.faint });
        }
    }

    if apps.len() > 4 {
        let cell = slots[3];
        let mini_pod = cell.center(cell_sz - 2.0, cell_sz - 2.0);
        ui.p.fill(mini_pod, 14.0, c.well);
        let sp = ui.spot(mini_pod, &label, 14.0, Act::Open(What::Menu(Menu::CategoryPop(cat.to_string()))));
        sp.alt = Act::Open(What::Menu(Menu::StartCategory(cat.to_string())));
        sp.tip = Some(format!("{label} ({})", apps.len()));
        let pad = 5.0;
        let mg = 4.0;
        let mini = ((mini_pod.w - pad * 2.0 - mg) / 2.0).max(12.0);
        let mini_rad = (mini * 0.24).round();
        for (k, id) in apps.iter().skip(3).take(4).enumerate() {
            let (col, row) = ((k % 2) as f32, (k / 2) as f32);
            let ir = rect(mini_pod.x + pad + col * (mini + mg), mini_pod.y + pad + row * (mini + mg), mini, mini);
            let key = st.cfg.bar.icons.get(id).map_or(id.as_str(), |s| s.as_str());
            ui.picture_rounded(&IconRef::App(key.into()), ir, mini_rad);
        }
    }

    // Clean title below the pod (iOS App Library rhythm).
    let label_r = rect(r.x, pod.bottom() + 6.0, r.w, 22.0);
    let ls = ui.spot(label_r, &label, 8.0, Act::Open(What::Menu(Menu::CategoryPop(cat.to_string()))));
    ls.alt = Act::Open(What::Menu(Menu::StartCategory(cat.to_string())));
    ui.center(&label, label_r, 12.5, 500, c.text);
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let m = metrics(st);
    let col_n = cols(st);
    let mut a = ui.p.area();

    if st.start_tab == StartTab::Library && st.cfg.search.library_tab {
        let cats = grouped_categories(st);
        if cats.is_empty() {
            ui.empty(a, g::APPS, tr("Nothing found"), "");
            return;
        }
        let card_cols = (a.w / 160.0).floor().clamp(3.0, 4.0) as usize;
        for row in cats.chunks(card_cols) {
            let row_r = a.cut_top(LIB_POD_H);
            for ((cat, apps), cr) in row.iter().zip(row_r.columns(card_cols, LIB_GAP)) {
                library_card(ui, cr, cat, apps);
            }
            a.cut_top(LIB_GAP);
        }
        return;
    }

    // Tab 1: Pinned (folders + pinned apps) → Most used shelf → Recent → All apps.
    // Clean Windows 11 rhythm: drag an app onto another app to create a folder, drag last app out to dissolve.
    if st.start_folder_adding {
        let mut head = a.cut_top(32.0).inset(4.0, 0.0);
        ui.field(head.cut_right(190.0).inset(0.0, 2.0), Field::StartFolder, tr("New folder…"), Some(g::ADD), 12.0);
        ui.text(tr("Pinned"), head, 13.0, 600, c.dim);
    } else if !st.cfg.search.library_tab {
        let head = a.cut_top(32.0).inset(4.0, 0.0);
        ui.text(tr("Pinned"), head, 13.0, 600, c.dim);
    } else {
        a.cut_top(4.0);
    }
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
                PinItem::App(id) => tile(ui, r, id, &m, true, Some("pin")),
            }
        }
    }

    // Dedicated elevated Most Used shelf card (borderless soft fill).
    let mu = most_used(st);
    if !mu.is_empty() {
        a.cut_top(12.0);
        let shelf = a.cut_top(30.0 + m.tile_h + 10.0);
        ui.p.fill(shelf, 18.0, c.card);
        let mut inner = shelf.inset(8.0, 6.0);
        let mut sh = inner.cut_top(26.0);
        ui.p.icon(g::BOLT, sh.cut_left(16.0), 12.5, c.accent);
        sh.cut_left(6.0);
        ui.text(tr("Most used"), sh, 12.5, 600, c.dim);
        for (id, r) in mu.iter().zip(inner.cut_top(m.tile_h).columns(col_n, 0.0)) {
            tile(ui, r, id, &m, true, None);
        }
        a.cut_top(4.0);
    }

    if recent(st) > 0 {
        ui.text(tr("Recent"), a.cut_top(36.0).inset(4.0, 0.0), 13.0, 600, c.dim);
        for row in st.recent[..recent(st)].chunks(2) {
            for ((name, path), mut r) in row.iter().zip(a.cut_top(48.0).columns(2, 8.0)) {
                r = r.inset(0.0, 2.0);
                ui.p.fill(r, 11.0, c.card);
                ui.spot(r, name, 11.0, Act::Url(path.clone())).alt = Act::Open(What::Menu(Menu::File(path.clone())));
                r.cut_left(10.0);
                ui.picture(&IconRef::File(path.clone()), r.cut_left(26.0).center(24.0, 24.0));
                r.cut_left(10.0);
                ui.text(name, r, 12.5, 400, c.text);
            }
        }
    }
    if !listed(st).is_empty() {
        ui.text(tr("All apps"), a.cut_top(36.0).inset(4.0, 0.0), 13.0, 600, c.dim);
    }
    for row in listed(st).chunks(col_n) {
        for (app, r) in row.iter().zip(a.cut_top(m.tile_h).columns(col_n, 0.0)) {
            tile(ui, r, &app.id, &m, true, None);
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
