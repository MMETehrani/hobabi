//! Start and search are one panel: typing turns the first into the second.
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_compose::Align;
use smooth_core::categories::{self, AppMeta};
use smooth_core::config::{StartIconSize, StartLayout};
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use std::collections::HashMap;

const PAD: f32 = 18.0;
const SIDEBAR_W: f32 = 192.0;
const HEADER_H: f32 = 42.0;
const FOOTER_H: f32 = 40.0;
pub const ROWS: usize = 7;
const ROW: f32 = 50.0;
/// The card next to the results: its picture, names and button, and a line for everything else that can be done.
const CARD: f32 = 198.0;
const LINE: f32 = 34.0;
const TAB_H: f32 = 28.0;
const TAB_GAP: f32 = 5.0;
const LIB_CARD_H: f32 = 190.0;
const LIB_GAP: f32 = 10.0;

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
        StartIconSize::Compact => Metrics { tile_w: 78.0, tile_h: 92.0, icon: 32.0, folder_box: 42.0, mini: 15.0, font: 11.0 },
        StartIconSize::Normal => Metrics { tile_w: 88.0, tile_h: 102.0, icon: 40.0, folder_box: 48.0, mini: 18.0, font: 11.5 },
        StartIconSize::Large => Metrics { tile_w: 104.0, tile_h: 116.0, icon: 48.0, folder_box: 56.0, mini: 22.0, font: 12.0 },
    }
}
fn cols(st: &State) -> usize {
    st.cfg.search.start_cols.clamp(6, 10) as usize
}
fn use_sidebar(st: &State) -> bool {
    st.cfg.search.start_tabs && st.cfg.search.start_layout == StartLayout::Sidebar && (st.cfg.search.auto_categories || !st.cfg.bar.start_folders.is_empty())
}
fn panel_width(st: &State, ctx: Ctx) -> f32 {
    let m = metrics(st);
    let side = if use_sidebar(st) { SIDEBAR_W + 4.0 } else { 0.0 };
    (side + cols(st) as f32 * m.tile_w + PAD * 2.0 + 12.0).clamp(640.0, ctx.w - 32.0)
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

/// Ordered list of Start tabs (shared between rendering and `Tab` / `Ctrl+1..9` keyboard switching).
pub fn tabs(st: &State) -> Vec<(String, char, StartTab)> {
    let mut out = vec![(tr("Pinned").into(), g::PIN, StartTab::Pinned)];
    if st.cfg.search.auto_categories {
        if st.cfg.search.library_tab {
            out.push((tr("Library").into(), g::APPS, StartTab::Library));
        }
        for (cat, _) in grouped_categories(st) {
            out.push((category_label(&cat), category_glyph(&cat), StartTab::Category(cat)));
        }
    } else {
        for (i, f) in st.cfg.bar.start_folders.iter().enumerate() {
            out.push((f.name.clone(), g::FOLDER, StartTab::Folder(i)));
        }
    }
    out
}

#[derive(Clone)]
struct TabChip {
    label: String,
    glyph: char,
    tab: StartTab,
    add: bool,
    w: f32,
}
fn show_top_tabs(st: &State) -> bool {
    st.cfg.search.start_tabs && st.cfg.search.start_layout == StartLayout::TopTabs && (st.cfg.search.auto_categories || !st.cfg.bar.start_folders.is_empty() || st.start_folder_adding)
}
fn tab_rows(st: &State, sh: &Shared, avail_w: f32) -> Vec<Vec<TabChip>> {
    if !show_top_tabs(st) {
        return vec![];
    }
    let mut chips: Vec<TabChip> = tabs(st)
        .into_iter()
        .map(|(label, glyph, tab)| {
            let w = (sh.measure(&label, 11.5, 600, None).0 + 44.0).clamp(58.0, 168.0).ceil();
            TabChip { label, glyph, tab, add: false, w }
        })
        .collect();
    if !st.cfg.search.auto_categories {
        chips.push(TabChip { label: "+".into(), glyph: g::ADD, tab: StartTab::Pinned, add: true, w: 30.0 });
    }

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

fn quick_actions(st: &State) -> Vec<(char, &'static str, Act)> {
    let mut v = vec![(g::CAMERA, tr("Screenshot"), Act::Url("ms-screenclip:".into())), (g::STASH, tr("Clipboard"), Act::Open(What::Clips)), (g::PICKER, tr("Color"), Act::ColorPicker)];
    if let Some(dl) = &st.downloads_dir {
        v.push((g::DOWNLOAD, tr("Downloads"), Act::Url(dl.clone())));
    }
    if let Some(term) = st.apps.iter().find(|a| a.id.eq_ignore_ascii_case("Microsoft.WindowsTerminal_8wekyb3d8bbwe!App") || a.name.eq_ignore_ascii_case("Terminal")) {
        v.push((g::CODE, tr("Terminal"), Act::Launch(term.id.clone())));
    }
    v.push((g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::Search))));
    v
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
        StartTab::Pinned => {
            let pin_n = st.cfg.bar.start_folders.len() + pinned(st).len();
            let mu = most_used(st).len();
            34.0 + pin_n.div_ceil(col_n).max(1) as f32 * m.tile_h
                + if mu > 0 { 12.0 + 30.0 + m.tile_h + 14.0 } else { 0.0 }
                + if recent(st) > 0 { 36.0 + recent(st).div_ceil(2) as f32 * 48.0 } else { 0.0 }
                + if listed(st).is_empty() { 0.0 } else { 36.0 + listed(st).len().div_ceil(col_n) as f32 * m.tile_h }
                + 8.0
        }
        StartTab::Library => {
            let cats = grouped_categories(st);
            let card_cols = (body_w / 176.0).floor().clamp(3.0, 4.0) as usize;
            let rows = cats.len().div_ceil(card_cols).max(1);
            rows as f32 * (LIB_CARD_H + LIB_GAP) + 8.0
        }
        StartTab::Folder(idx) => {
            let n = st.cfg.bar.start_folders.get(*idx).map_or(0, |f| f.apps.len());
            36.0 + n.div_ceil(col_n).max(1) as f32 * m.tile_h + 8.0
        }
        StartTab::Category(cat) => {
            let n = grouped_categories(st).into_iter().find(|(c, _)| c.eq_ignore_ascii_case(cat)).map_or(0, |(_, v)| v.len());
            36.0 + n.div_ceil(col_n).max(1) as f32 * m.tile_h + 28.0
        }
    }
}

pub fn size(st: &State, sh: &Shared, ctx: Ctx) -> (f32, f32) {
    if searching(st) {
        let list = (st.results.len().min(ROWS) as f32 * ROW).max(CARD + 3.0 * LINE);
        let list = st.results.iter().take(ROWS).map(|h| CARD + h.more.len() as f32 * LINE).fold(list, f32::max);
        return (800.0f32.min(ctx.w - 24.0), PAD + 48.0 + 12.0 + list + 12.0 + 20.0 + PAD);
    }
    let w = panel_width(st, ctx);
    let max_h = (ctx.h - 36.0).min(760.0);
    if use_sidebar(st) {
        let body_w = w - SIDEBAR_W - 44.0;
        let desired = body_total(st, body_w).clamp(430.0, 580.0);
        let sidebar_min = (tabs(st).len() as f32 * 33.0 + 110.0).min(max_h);
        let h = (PAD + HEADER_H + 12.0 + desired + 12.0 + FOOTER_H + PAD).max(sidebar_min);
        return (w, h.min(max_h));
    }
    let inner_w = w - PAD * 2.0;
    let th = tabs_height(st, sh, inner_w);
    let desired = body_total(st, inner_w).clamp(360.0, 540.0);
    (w, (PAD + HEADER_H + 10.0 + th + desired + 12.0 + FOOTER_H + PAD).min(max_h))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    if searching(st) {
        let mut a = ui.p.area().inset(PAD, PAD);
        let top = a.cut_top(48.0);
        ui.field(top, Field::Search, tr("Search apps, files and the web"), Some(g::SEARCH), 15.0);
        a.cut_top(12.0);
        return results(ui, a);
    }

    if use_sidebar(st) {
        let mut root = ui.p.area();
        let nav_area = root.cut_left(SIDEBAR_W);
        draw_sidebar(ui, nav_area);
        ui.p.fill(rect(root.x, root.y + 16.0, 1.0, root.h - 32.0), 0.0, c.line);
        let mut main = root.inset(20.0, 16.0);
        draw_header(ui, main.cut_top(HEADER_H));
        main.cut_top(12.0);
        let foot = main.cut_bottom(FOOTER_H);
        main.cut_bottom(8.0);
        ui.p.fill(rect(main.x, main.bottom() + 2.0, main.w, 1.0), 0.0, c.line);
        ui.out.body = Some((main, body_total(st, main.w)));
        draw_footer(ui, foot, false);
        return;
    }

    let mut a = ui.p.area().inset(PAD, 16.0);
    draw_header(ui, a.cut_top(HEADER_H));
    a.cut_top(10.0);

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
                    let on = st.start_tab == ch.tab;
                    ui.p.fill(r, 11.0, if on { c.accent } else { c.card });
                    let fg = if on { c.on_accent } else { c.text };
                    let mut q = r.inset(9.0, 0.0);
                    ui.p.icon(ch.glyph, q.cut_left(13.0), 11.5, if on { c.on_accent } else { c.dim });
                    q.cut_left(5.0);
                    ui.text(&ch.label, q, 11.5, 600, fg);
                    let s = ui.spot(r, &ch.label, 11.0, Act::StartTabSelect(ch.tab.clone()));
                    s.role = Role::Radio(on);
                    match &ch.tab {
                        StartTab::Folder(idx) => s.alt = Act::Open(What::Menu(Menu::StartFolder(*idx))),
                        StartTab::Category(cat) => s.alt = Act::Open(What::Menu(Menu::StartCategory(cat.clone()))),
                        _ => {}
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

    let foot = a.cut_bottom(FOOTER_H);
    a.cut_bottom(8.0);
    ui.p.fill(rect(a.x, a.bottom() + 2.0, a.w, 1.0), 0.0, c.line);
    ui.out.body = Some((a, body_total(st, a.w)));
    draw_footer(ui, foot, true);
}

/// Unified single-row header: sleek search bar + compact grouped Quick Actions capsule.
fn draw_header(ui: &mut Ui, mut r: Rect) {
    let (st, c) = (ui.st, ui.c);
    if st.cfg.search.quick_actions {
        let acts = quick_actions(st);
        let btn_sz = 34.0;
        let bar_w = acts.len() as f32 * btn_sz + 8.0;
        if r.w > bar_w + 220.0 {
            let capsule = r.cut_right(bar_w);
            r.cut_right(10.0);
            ui.p.fill(capsule, 13.0, c.card);
            ui.p.stroke(capsule, 13.0, 1.0, c.line);
            let mut inner = capsule.inset(4.0, 4.0);
            for (gl, lbl, act) in acts {
                let b = inner.cut_left(btn_sz);
                ui.icon_button(b.center(32.0, 32.0), gl, lbl, act).tip = Some(lbl.into());
            }
        }
    }
    ui.field(r, Field::Search, tr("Search apps, files and the web"), Some(g::SEARCH), 14.0);
}

/// Clean vertical navigation rail (matching Smooth's Settings sidebar aesthetic).
fn draw_sidebar(ui: &mut Ui, area: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut nav = area.inset(12.0, 14.0);

    // Anchor user profile cleanly at the bottom of the rail.
    let profile = nav.cut_bottom(40.0);
    nav.cut_bottom(8.0);
    ui.p.fill(rect(nav.x + 6.0, nav.bottom() + 2.0, nav.w - 12.0, 1.0), 0.0, c.line);
    draw_profile(ui, profile);

    let grouped = grouped_categories(st);
    let counts: HashMap<&str, usize> = grouped.iter().map(|(k, v)| (k.as_str(), v.len())).collect();
    let list = tabs(st);

    // Primary items (`Pinned`, `Library`) at top; categories/folders below a hairline divider.
    let primary_n = if st.cfg.search.auto_categories && st.cfg.search.library_tab { 2 } else { 1 };
    let primary = &list[..primary_n.min(list.len())];
    let secondary = &list[primary_n.min(list.len())..];

    for (label, glyph, tab) in primary {
        let r = nav.cut_top(36.0).inset(0.0, 1.5);
        let on = st.start_tab == *tab;
        if on {
            ui.p.fill(r, 10.0, c.accent.alpha(0.14));
            ui.out.ring = Some((r, 10.0));
        }
        let s = ui.spot(r, label, 10.0, Act::StartTabSelect(tab.clone()));
        s.role = Role::Radio(on);
        let mut q = r.inset(10.0, 0.0);
        ui.p.icon(*glyph, q.cut_left(16.0), 14.0, if on { c.accent } else { c.dim });
        q.cut_left(10.0);
        ui.text(label, q, 13.0, if on { 600 } else { 500 }, c.text);
    }

    if !secondary.is_empty() {
        nav.cut_top(8.0);
        ui.p.fill(rect(nav.x + 6.0, nav.y, nav.w - 12.0, 1.0), 0.0, c.line);
        nav.cut_top(8.0);
        let sec_title = if st.cfg.search.auto_categories { tr("Categories") } else { tr("Pinned") };
        ui.text(sec_title, nav.cut_top(20.0).inset(10.0, 0.0), 11.0, 600, c.faint);
        nav.cut_top(3.0);

        let row_h = (nav.h / secondary.len().max(1) as f32).clamp(24.0, 32.0);
        for (label, glyph, tab) in secondary {
            if nav.h < 22.0 {
                break;
            }
            let r = nav.cut_top(row_h).inset(0.0, 1.0);
            let on = st.start_tab == *tab;
            if on {
                ui.p.fill(r, 9.0, c.accent.alpha(0.14));
                ui.out.ring = Some((r, 9.0));
            }
            let s = ui.spot(r, label, 9.0, Act::StartTabSelect(tab.clone()));
            s.role = Role::Radio(on);
            match tab {
                StartTab::Folder(idx) => s.alt = Act::Open(What::Menu(Menu::StartFolder(*idx))),
                StartTab::Category(cat) => s.alt = Act::Open(What::Menu(Menu::StartCategory(cat.clone()))),
                _ => {}
            }
            let mut q = r.inset(10.0, 0.0);
            ui.p.icon(*glyph, q.cut_left(15.0), 13.0, if on { c.accent } else { c.dim });
            q.cut_left(9.0);
            let n = match tab {
                StartTab::Category(cat) => counts.get(cat.as_str()).copied(),
                StartTab::Folder(idx) => st.cfg.bar.start_folders.get(*idx).map(|f| f.apps.len()),
                _ => None,
            };
            if let Some(n) = n {
                let ns = n.to_string();
                let nw = ui.p.measure(&ns, 11.0, 600) + 6.0;
                ui.right(&ns, q.cut_right(nw), 11.0, 600, if on { c.accent } else { c.faint });
                q.cut_right(4.0);
            }
            ui.text(label, q, 12.5, if on { 600 } else { 400 }, if on { c.text } else { c.dim });
        }
    }
}

fn draw_profile(ui: &mut Ui, me: Rect) {
    let (st, c) = (ui.st, ui.c);
    let pic = rect(me.x + 2.0, me.cy() - 14.0, 28.0, 28.0);
    ui.p.fill(pic, 14.0, c.accent);
    let name = if st.user.is_empty() { &st.cfg.general.name } else { &st.user };
    let initial: String = name.chars().next().unwrap_or('S').to_uppercase().collect();
    ui.center(&initial, pic, 12.5, 600, c.on_accent);
    ui.text(name, rect(pic.right() + 9.0, me.y, (me.w - 40.0).max(20.0), me.h), 12.5, 600, c.text);
    ui.spot(me, tr("Account settings"), 11.0, Act::Url("ms-settings:yourinfo".into()));
}

fn draw_footer(ui: &mut Ui, mut foot: Rect, show_profile: bool) {
    let (st, c) = (ui.st, ui.c);
    if show_profile {
        draw_profile(ui, foot.cut_left(220.0));
    } else if st.cfg.search.start_tabs {
        // Subtle discoverability hints on the left of the main stage footer.
        let mut hints = foot.cut_left(260.0);
        for (key, what) in [("Tab", tr("Switch tabs")), ("Ctrl+1–9", "")] {
            let kw = ui.p.measure(key, 10.5, 600) + 12.0;
            if hints.w < kw {
                break;
            }
            let k = hints.cut_left(kw).center(kw, 20.0);
            ui.p.fill(k, 6.0, c.track);
            ui.center(key, k, 10.5, 600, c.dim);
            hints.cut_left(6.0);
            if !what.is_empty() {
                let ww = ui.p.measure(what, 11.0, 400) + 12.0;
                if hints.w >= ww {
                    ui.text(what, hints.cut_left(ww), 11.0, 400, c.faint);
                }
            }
        }
    }
    let mut foot_btns: Vec<(char, &'static str, Act)> = vec![
        (g::POWER, tr("Power"), Act::Open(What::Menu(Menu::Power))),
        (g::LOCK, tr("Lock"), Act::Session(Session::Lock)),
        (g::SETTINGS, tr("Windows settings"), Act::Url("ms-settings:".into())),
        (g::FOLDER, tr("File Explorer"), Act::Launch(smooth_core::tasks::EXPLORER.into())),
    ];
    if let Some(dl) = &st.downloads_dir {
        foot_btns.push((g::DOWNLOAD, tr("Downloads"), Act::Url(dl.clone())));
    }
    for (gl, l, act) in foot_btns {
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

fn tile(ui: &mut Ui, r: Rect, id: &str, m: &Metrics, draggable: bool) {
    let name = ui.st.app_name(id);
    let q = r.inset(3.0, 3.0);
    let s = ui.spot(q, &name, 14.0, Act::Launch(id.into()));
    s.alt = Act::Open(What::Menu(Menu::StartApp(id.into())));
    if draggable {
        s.drag = Some(id.into());
    }
    let key = ui.st.cfg.bar.icons.get(id).map_or(id, |s| s.as_str());
    let icon_r = rect(q.cx() - m.icon / 2.0, q.y + 8.0, m.icon, m.icon);
    ui.picture(&IconRef::App(key.into()), icon_r);
    // Attach running indicator right beneath the icon (above the label), so it never floats over the next row.
    if is_running(ui.st, id) {
        let active = is_active_app(ui.st, id);
        let w = if active { 12.0 } else { 5.0 };
        let col = if active { ui.c.accent } else { ui.c.faint };
        ui.p.fill(rect(q.cx() - w / 2.0, icon_r.bottom() + 3.5, w, 2.5), 1.25, col);
    }
    let label_y = icon_r.bottom() + 9.0;
    let label_h = (q.bottom() - label_y - 2.0).max(32.0);
    ui.p.text(&name, rect(q.x + 2.0, label_y, q.w - 4.0, label_h), smooth_compose::TextStyle { size: m.font, weight: 400, align: Align::Center, color: ui.c.text, wrap: true });
}

fn folder_tile(ui: &mut Ui, r: Rect, idx: usize, name: &str, apps: &[String], m: &Metrics) {
    let c = ui.c;
    let q = r.inset(3.0, 3.0);
    ui.spot(q, name, 14.0, Act::StartTabSelect(StartTab::Folder(idx))).alt = Act::Open(What::Menu(Menu::StartFolder(idx)));
    let box_r = rect(q.cx() - m.folder_box / 2.0, q.y + 5.0, m.folder_box, m.folder_box);
    ui.p.fill(box_r, 14.0, c.card);
    ui.p.stroke(box_r, 14.0, 1.0, c.line);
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
    let label_y = box_r.bottom() + 6.0;
    let label_h = (q.bottom() - label_y - 2.0).max(32.0);
    ui.p.text(name, rect(q.x + 2.0, label_y, q.w - 4.0, label_h), smooth_compose::TextStyle { size: m.font, weight: 500, align: Align::Center, color: c.text, wrap: true });
}

fn library_card(ui: &mut Ui, r: Rect, cat: &str, apps: &[String]) {
    let (st, c) = (ui.st, ui.c);
    ui.p.fill_gradient(r, 18.0, &[(0.0, c.accent.alpha(0.07)), (1.0, c.card)], false);
    ui.p.stroke(r, 18.0, 1.0, c.line);
    let mut a = r.inset(12.0, 10.0);

    // Header: category icon + title + subtle count pill.
    let mut head = a.cut_top(24.0);
    let label = category_label(cat);
    let s = ui.spot(head.inset(-4.0, -2.0), &label, 8.0, Act::StartTabSelect(StartTab::Category(cat.to_string())));
    s.alt = Act::Open(What::Menu(Menu::StartCategory(cat.to_string())));
    ui.p.icon(category_glyph(cat), head.cut_left(16.0), 12.5, c.accent);
    head.cut_left(6.0);
    let cnt = apps.len().to_string();
    let cw = (ui.p.measure(&cnt, 10.5, 600) + 12.0).max(22.0);
    let cr = head.cut_right(cw).center(cw, 18.0);
    ui.p.fill(cr, 9.0, c.track);
    ui.center(&cnt, cr, 10.5, 600, c.dim);
    head.cut_right(4.0);
    ui.text(&label, head, 12.5, 600, c.text);

    a.cut_top(8.0);
    // 2x2 tactile squircle slots: slots 0..3 launch top apps immediately; slot 3 clusters remaining apps when > 4.
    let row_h = (a.h - 8.0) / 2.0;
    let rows_r = [a.cut_top(row_h), {
        a.cut_top(8.0);
        a.cut_top(row_h)
    }];
    let slots = [rows_r[0].columns(2, 8.0)[0], rows_r[0].columns(2, 8.0)[1], rows_r[1].columns(2, 8.0)[0], rows_r[1].columns(2, 8.0)[1]];
    let direct = if apps.len() > 4 { 3 } else { apps.len() };
    for (i, id) in apps.iter().take(direct).enumerate() {
        let cell = slots[i];
        let well = cell.center(cell.w.min(cell.h).min(60.0), cell.w.min(cell.h).min(60.0));
        ui.p.fill(well, 14.0, c.track);
        let name = st.app_name(id);
        let sp = ui.spot(well, &name, 14.0, Act::Launch(id.clone()));
        sp.alt = Act::Open(What::Menu(Menu::StartApp(id.clone())));
        sp.tip = Some(name);
        sp.drag = Some(id.clone());
        let key = st.cfg.bar.icons.get(id).map_or(id.as_str(), |s| s.as_str());
        let sz = (well.w - 16.0).clamp(32.0, 42.0);
        ui.picture(&IconRef::App(key.into()), well.center(sz, sz));
        if is_running(st, id) {
            ui.p.fill(rect(well.cx() - 5.0, well.bottom() - 4.0, 10.0, 2.2), 1.1, if is_active_app(st, id) { c.accent } else { c.faint });
        }
    }
    if apps.len() > 4 {
        let cell = slots[3];
        let box_sz = cell.w.min(cell.h).min(60.0);
        let box_r = cell.center(box_sz, box_sz);
        ui.p.fill(box_r, 14.0, c.track);
        ui.p.stroke(box_r, 14.0, 1.0, c.line);
        let sp = ui.spot(box_r, &label, 14.0, Act::StartTabSelect(StartTab::Category(cat.to_string())));
        sp.tip = Some(format!("+{} {label}", apps.len() - 3));
        let mini = ((box_sz - 14.0) / 2.0).max(16.0);
        let gap = (box_sz - 2.0 * mini) / 3.0;
        for (k, id) in apps.iter().skip(3).take(4).enumerate() {
            let (col, row) = ((k % 2) as f32, (k / 2) as f32);
            let ir = rect(box_r.x + gap + col * (mini + gap), box_r.y + gap + row * (mini + gap), mini, mini);
            let key = st.cfg.bar.icons.get(id).map_or(id.as_str(), |s| s.as_str());
            ui.picture(&IconRef::App(key.into()), ir);
        }
    }
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let m = metrics(st);
    let col_n = cols(st);
    let mut a = ui.p.area();

    match &st.start_tab {
        StartTab::Library => {
            let cats = grouped_categories(st);
            if cats.is_empty() {
                ui.empty(a, g::APPS, tr("Nothing found"), "");
                return;
            }
            let card_cols = (a.w / 176.0).floor().clamp(3.0, 4.0) as usize;
            for row in cats.chunks(card_cols) {
                let row_r = a.cut_top(LIB_CARD_H);
                for ((cat, apps), cr) in row.iter().zip(row_r.columns(card_cols, LIB_GAP)) {
                    library_card(ui, cr, cat, apps);
                }
                a.cut_top(LIB_GAP);
            }
            return;
        }
        StartTab::Category(cat) => {
            let mut head = a.cut_top(36.0).inset(4.0, 0.0);
            if !use_sidebar(st) {
                ui.icon_button(head.cut_left(30.0).center(28.0, 28.0), g::BACK, tr("Back"), Act::StartTabSelect(StartTab::Pinned));
                head.cut_left(6.0);
            }
            ui.icon_button(head.cut_right(30.0).center(28.0, 28.0), g::HIDE, tr("Hide category"), Act::StartCategoryToggle(cat.clone())).tip = Some(tr("Hide category").into());
            ui.p.icon(category_glyph(cat), head.cut_left(18.0), 15.0, c.accent);
            head.cut_left(8.0);
            let apps = grouped_categories(st).into_iter().find(|(k, _)| k.eq_ignore_ascii_case(cat)).map(|(_, v)| v).unwrap_or_default();
            ui.text(&format!("{}  ·  {}", category_label(cat), apps.len()), head, 14.5, 600, c.text);
            for row in apps.chunks(col_n) {
                for (id, r) in row.iter().zip(a.cut_top(m.tile_h).columns(col_n, 0.0)) {
                    tile(ui, r, id, &m, true);
                }
            }
            ui.text(tr("Drag an app onto any category tab or right-click to change its category"), a.cut_top(26.0).inset(8.0, 0.0), 11.5, 400, c.faint);
            return;
        }
        StartTab::Folder(idx) => {
            if let Some(folder) = st.cfg.bar.start_folders.get(*idx) {
                let mut head = a.cut_top(36.0).inset(4.0, 0.0);
                ui.icon_button(head.cut_left(30.0).center(28.0, 28.0), g::BACK, tr("Back"), Act::StartTabSelect(StartTab::Pinned));
                head.cut_left(6.0);
                if st.start_folder_adding {
                    ui.field(head.cut_right(190.0).inset(0.0, 2.0), Field::StartFolder, tr("New folder…"), Some(g::ADD), 12.0);
                    head.cut_right(6.0);
                }
                ui.icon_button(head.cut_right(30.0).center(28.0, 28.0), g::DELETE, tr("Delete folder"), Act::StartFolderDelete(*idx));
                ui.text(&folder.name, head, 14.5, 600, c.text);
                if folder.apps.is_empty() {
                    ui.text(tr("Right-click an app to add it to this folder"), a.cut_top(m.tile_h).inset(6.0, 0.0), 13.0, 400, c.faint);
                }
                for row in folder.apps.chunks(col_n) {
                    for (id, r) in row.iter().zip(a.cut_top(m.tile_h).columns(col_n, 0.0)) {
                        tile(ui, r, id, &m, true);
                    }
                }
            }
            return;
        }
        StartTab::Pinned => {}
    }

    // Tab 1: Pinned (folders + pinned apps) → Most used shelf → Recent → All apps.
    let mut head = a.cut_top(34.0).inset(4.0, 0.0);
    if st.start_folder_adding {
        ui.field(head.cut_right(190.0).inset(0.0, 2.0), Field::StartFolder, tr("New folder…"), Some(g::ADD), 12.0);
    } else {
        let lbl = tr("New folder");
        let w = ui.p.measure(lbl, 12.0, 600) + 42.0;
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

    // Dedicated elevated Most Used shelf card so it stands out cleanly from Pinned.
    let mu = most_used(st);
    if !mu.is_empty() {
        a.cut_top(12.0);
        let shelf = a.cut_top(30.0 + m.tile_h + 10.0);
        ui.p.fill(shelf, 16.0, c.card);
        ui.p.stroke(shelf, 16.0, 1.0, c.line);
        let mut inner = shelf.inset(8.0, 6.0);
        let mut sh = inner.cut_top(26.0);
        ui.p.icon(g::BOLT, sh.cut_left(16.0), 12.5, c.accent);
        sh.cut_left(6.0);
        ui.text(tr("Most used"), sh, 12.5, 600, c.dim);
        for (id, r) in mu.iter().zip(inner.cut_top(m.tile_h).columns(col_n, 0.0)) {
            tile(ui, r, id, &m, true);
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
