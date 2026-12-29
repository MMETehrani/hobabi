//! Quick settings: what the status island grows into.
use super::bar::{battery_glyph, net_glyph, percent, volume_glyph};
use crate::state::*;
use crate::ui::*;
use smooth_core::color::{rgb, Color};
use smooth_core::config::{LookPanel, PanelStyle};
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use smooth_platform::power::Mode;
use std::rc::Rc;

const W: f32 = 384.0;
const PAD: f32 = 16.0;
const TRAY_COLS: usize = 8;

fn tray(st: &State) -> Vec<usize> {
    st.tray.iter().enumerate().filter(|(_, i)| i.available()).map(|(i, _)| i).collect()
}

fn tray_label(st: &State, i: usize) -> String {
    let tip = &st.tray[i].tip;
    if tip.is_empty() {
        tr("App in the background").to_string()
    } else {
        tip.replace(['\r', '\n'], " ")
    }
}

pub(super) fn toggle_pin(key: String) -> Act {
    Act::Set(Rc::new(move |cfg| cfg.bar.toggle_tray_pin(&key)))
}

pub(super) fn tray_icon(ui: &mut Ui, i: usize, q: Rect) {
    let tip = tray_label(ui.st, i);
    let s = ui.spot(q, &tip, 11.0, Act::Tray(i));
    s.alt = Act::TrayMenu(i);
    s.tip = Some(tip);
    ui.picture(&IconRef::File(format!("tray:{i}")), q.center(16.0, 16.0));
}
fn brightness(st: &State, ctx: Ctx) -> Option<&smooth_platform::power::Screen> {
    st.screens.iter().find(|s| s.monitor == ctx.monitor)
}

#[test]
fn brightness_never_controls_a_different_screen() {
    let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
    let mut st = State::new(Default::default(), look);
    let ctx = Ctx { apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
    st.screens.push(smooth_platform::power::Screen { monitor: 2, level: 0.5 });
    assert!(brightness(&st, ctx).is_none());
    st.screens.push(smooth_platform::power::Screen { monitor: 1, level: 0.3 });
    assert_eq!(brightness(&st, ctx).unwrap().level, 0.3);
}

pub fn size(st: &State, ctx: Ctx, q: Quick) -> (f32, f32) {
    let style = st.cfg.look.style_for(LookPanel::Quick);
    let w = if q == Quick::Main && style == PanelStyle::Deck { 504.0 } else { W };
    let h = match q {
        Quick::Look => super::look::H,
        Quick::Main => {
            let sliders = 1.0 + brightness(st, ctx).is_some() as u8 as f32;
            let n = tray(st).len().div_ceil(TRAY_COLS) as f32;
            let tray_h = if n > 0.0 { 28.0 + n * 42.0 + 8.0 } else { 0.0 };
            let core = match style {
                PanelStyle::Onde => 28.0 + 2.0 * 58.0 + 8.0 + 10.0 + 216.0 + sliders * 48.0 + 12.0 + 40.0,
                PanelStyle::Pebbles => 92.0 + 10.0 + 128.0 + 10.0 + 54.0 + 12.0 + 40.0,
                PanelStyle::Graphite => 76.0 + 10.0 + sliders * 64.0 + 216.0 + 10.0 + 40.0,
                PanelStyle::Ink => 58.0 + 144.0 + sliders * 34.0 + 12.0 + 44.0,
                PanelStyle::Glow => 126.0 + 10.0 + 2.0 * 52.0 + 8.0 + 216.0 + 10.0 + 40.0,
                PanelStyle::Poster => sliders * 72.0 + 10.0 + 2.0 * 50.0 + 8.0 + 216.0 + 10.0 + 40.0,
                PanelStyle::Deck => 340.0,
                PanelStyle::Bento => 28.0 + 132.0 + 8.0 + 60.0 + 8.0 + 138.0 + sliders * 48.0 + 10.0 + 40.0,
            };
            PAD * 2.0 + core + tray_h
        }
        Quick::Wifi => 468.0,
        Quick::Bluetooth => 440.0,
        Quick::Tray => (PAD * 2.0 + 48.0 + tray(st).len().max(1) as f32 * 46.0).min(500.0),
        Quick::Sound => {
            let mics = if st.sound.mic_devices.is_empty() { 0.0 } else { 36.0 + st.sound.mic_devices.len().min(3) as f32 * 44.0 };
            (PAD * 2.0 + 48.0 + 106.0 + 28.0 + st.sound.devices.len() as f32 * 44.0 + mics + 44.0 + session_height(st) + 46.0).min(640.0)
        }
        Quick::Power => PAD * 2.0 + 48.0 + if st.battery.is_some() { 76.0 } else { 0.0 } + if st.mode.is_some() { 28.0 + 40.0 + 12.0 } else { 0.0 } + 28.0 + st.plans.len() as f32 * 42.0 + 44.0,
    };
    (w.min(ctx.w - 24.0), h.min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui, q: Quick) {
    let a = ui.p.area().inset(PAD, PAD);
    match q {
        Quick::Look => super::look::draw(ui, a),
        Quick::Main => main(ui, a),
        Quick::Tray => {
            let mut a = a;
            head(ui, &mut a, tr("Show on the bar"), None);
            let n = tray(ui.st).len();
            if n == 0 {
                ui.center(tr("No tray icons"), a, 13.0, 400, ui.c.dim);
            } else {
                ui.out.body = Some((a, n as f32 * 46.0));
            }
        }
        Quick::Wifi => wifi(ui, a),
        Quick::Bluetooth => bluetooth(ui, a),
        Quick::Sound => {
            let mut a = a;
            let (st, c) = (ui.st, ui.c);
            head(ui, &mut a, tr("Sound"), None);
            // Sky-Blue Poster Volume Hero Slider (matching Sound Look!)
            let hero = a.cut_top(94.0);
            a.cut_top(12.0);
            let sky = rgb(0x4cc3ff);
            let ink = rgb(0x0d1520);
            let v = if st.sound.muted { 0.0 } else { st.sound.volume.clamp(0.0, 1.0) };
            ui.p.fill(hero, 18.0, c.card);
            let fw = (hero.w * v).max(if v > 0.0 { 112.0 } else { 0.0 });
            if fw > 0.0 {
                ui.p.fill(rect(hero.x, hero.y, fw, hero.h), 18.0, sky);
            }
            let fg = if fw > 96.0 { ink } else { c.text };
            ui.text(tr("Volume"), rect(hero.x + 16.0, hero.y + 12.0, 120.0, 16.0), 12.5, 600, fg);
            ui.text(&format!("{}", (v * 100.0).round() as u32), rect(hero.x + 16.0, hero.y + 32.0, 120.0, 48.0), 40.0, 800, fg);
            let r_fg = if fw > hero.w - 44.0 { ink } else { c.text };
            ui.p.icon(volume_glyph(st), rect(hero.right() - 40.0, hero.y + 12.0, 26.0, 24.0), 18.0, r_fg);
            let active_dev = st.sound.devices.iter().find(|d| d.id == st.sound.device).map(|d| d.name.as_str()).unwrap_or("");
            if !active_dev.is_empty() {
                ui.right(active_dev, rect(hero.cx(), hero.bottom() - 28.0, hero.w * 0.5 - 16.0, 18.0), 12.0, 500, if fw > hero.w * 0.82 { ink.alpha(0.8) } else { c.dim });
            }
            let s = ui.spot(hero, tr("Volume"), 18.0, Act::Slide(Slide::Volume));
            s.role = Role::Slider;
            s.value = v;
            s.glow = None;

            let mics = if st.sound.mic_devices.is_empty() { 0.0 } else { 36.0 + st.sound.mic_devices.len().min(3) as f32 * 44.0 };
            ui.out.body = Some((a, 28.0 + st.sound.devices.len() as f32 * 44.0 + mics + 44.0 + session_height(st) + 46.0));
        }
        Quick::Power => power(ui, a),
    }
}

fn head(ui: &mut Ui, a: &mut Rect, title: &str, switch: Option<(bool, Act)>) {
    let mut h = a.cut_top(36.0);
    a.cut_top(12.0);
    ui.icon_button(h.cut_left(34.0).center(32.0, 32.0), g::BACK, tr("Back"), Act::Open(What::Quick(Quick::Main)));
    h.cut_left(8.0);
    if let Some((on, act)) = switch {
        ui.toggle(h.cut_right(46.0), 0.0, 12.0, on, title, act);
    }
    ui.text(title, h, 15.0, 600, ui.c.text);
}

/// A wide tile: sleek neutral card with glowing circular icon badge on the left and chevron on the right.
#[allow(clippy::too_many_arguments)]
fn wide(ui: &mut Ui, r: Rect, glyph: char, title: &str, sub: &str, on: bool, act: Act, more: Option<Act>) {
    let c = ui.c;
    ui.p.fill(r, 17.0, c.card);
    let s = ui.spot(r, &format!("{title}: {sub}"), 17.0, act);
    s.role = Role::Toggle(on);
    let mut a = r.inset(11.0, 0.0);
    let i = a.cut_left(36.0).center(36.0, 36.0);
    ui.p.circle(i.cx(), i.cy(), 18.0, if on { rgb(0x38bdf8) } else { c.track });
    ui.p.icon(glyph, i, 16.0, if on { rgb(0x0b1220) } else { c.text });
    a.cut_left(10.0);
    if let Some(m) = more {
        let b = a.cut_right(22.0);
        ui.p.icon(g::RIGHT, b, 11.0, c.dim);
        ui.spot(rect(b.x - 6.0, r.y, r.right() - b.x + 6.0, r.h), &format!("{title}: {}", tr("more")), 17.0, m);
    }
    ui.text(title, rect(a.x, a.cy() - 18.0, a.w, 18.0), 13.0, 600, c.text);
    ui.text(sub, rect(a.x, a.cy() + 1.0, a.w, 16.0), 11.5, 400, c.dim);
}

fn small(ui: &mut Ui, r: Rect, glyph: char, label: &str, on: Option<bool>, act: Act) {
    let c = ui.c;
    let lit = on == Some(true);
    ui.p.fill(r, 15.0, if lit { c.accent } else { c.card });
    ui.p.icon(glyph, rect(r.x, r.y + 9.0, r.w, 24.0), 17.0, if lit { c.on_accent } else { c.text });
    ui.center(label, rect(r.x + 3.0, r.bottom() - 25.0, r.w - 6.0, 16.0), 10.8, 400, if lit { c.on_accent } else { c.dim });
    let s = ui.spot(r, label, 15.0, act);
    if let Some(v) = on {
        s.role = Role::Toggle(v);
    }
}

pub fn mode_name(m: Mode) -> &'static str {
    match m {
        Mode::Efficiency => tr("Efficiency"),
        Mode::Balanced => tr("Balanced"),
        Mode::Performance => tr("Performance"),
    }
}

fn main(ui: &mut Ui, mut a: Rect) {
    let style = ui.st.cfg.look.style_for(LookPanel::Quick);
    match style {
        PanelStyle::Onde => main_onde(ui, &mut a),
        PanelStyle::Pebbles => main_pebbles(ui, &mut a),
        PanelStyle::Graphite => main_graphite(ui, &mut a),
        PanelStyle::Ink => main_ink(ui, &mut a),
        PanelStyle::Glow => main_glow(ui, &mut a),
        PanelStyle::Poster => main_poster(ui, &mut a),
        PanelStyle::Deck => {
            main_deck(ui, &mut a);
            draw_tray_section(ui, &mut a);
            return;
        }
        PanelStyle::Bento => main_bento(ui, &mut a),
    }
    draw_tray_section(ui, &mut a);
    draw_footer(ui, a.cut_top(40.0));
}

fn wifi_info(st: &State) -> (char, &'static str, String, bool, Act, Option<Act>) {
    let n = &st.net;
    let name = if n.name.is_empty() { tr("Not connected") } else { &n.name };
    match n.wifi {
        Some(on) if n.wireless || n.name.is_empty() => {
            (if on { net_glyph(st) } else { g::WIFI[0] }, "Wi-Fi", if on { name.to_string() } else { tr("Off").to_string() }, on, Act::Wifi(!on), Some(Act::Open(What::Quick(Quick::Wifi))))
        }
        w => (
            net_glyph(st),
            tr("Network"),
            name.to_string(),
            n.online,
            if w.is_some() { Act::Open(What::Quick(Quick::Wifi)) } else { Act::Url("ms-settings:network".into()) },
            w.map(|_| Act::Open(What::Quick(Quick::Wifi))),
        ),
    }
}

fn bt_info(st: &State) -> (String, bool, Act, Option<Act>) {
    let n = &st.net;
    let bt = n.bluetooth.unwrap_or(false);
    let sub = match n.devices.iter().find(|d| d.connected) {
        _ if n.bluetooth.is_none() => tr("Not available").to_string(),
        _ if !bt => tr("Off").to_string(),
        Some(d) => match d.battery {
            Some(p) => format!("{} · {p}%", d.name),
            None => d.name.clone(),
        },
        None => tr("On").to_string(),
    };
    (sub, bt, Act::Bluetooth(!bt), n.bluetooth.map(|_| Act::Open(What::Quick(Quick::Bluetooth))))
}

fn draw_tray_section(ui: &mut Ui, a: &mut Rect) {
    let (st, c) = (ui.st, ui.c);
    let icons = tray(st);
    if !icons.is_empty() {
        let start_y = a.y;
        let mut heading = a.cut_top(28.0).inset(4.0, 0.0);
        let label = tr("Pin icons");
        let width = ui.p.measure(label, 13.0, 600) + 40.0;
        ui.button(heading.cut_right(width), Some(g::PIN), label, Kind::Normal, Act::Open(What::Quick(Quick::Tray)));
        ui.text(tr("In the background"), heading, 12.5, 600, c.dim);
        for row in icons.chunks(TRAY_COLS) {
            for (i, r) in row.iter().zip(a.cut_top(42.0).columns(TRAY_COLS, 0.0)) {
                tray_icon(ui, *i, r.center(38.0, 38.0));
            }
        }
        if !ui.out.stagger.is_empty() {
            ui.stagger(rect(a.x, start_y, a.w, a.y - start_y), 5);
        }
        a.cut_top(8.0);
    }
}

fn draw_footer(ui: &mut Ui, mut foot: Rect) {
    let c = ui.c;
    let cols = foot.cut_top(38.0);
    if !ui.out.stagger.is_empty() {
        ui.stagger(cols, 6);
    }
    let mut left = cols;
    let right_icons = left.cut_right(112.0);
    let mut ri = right_icons;
    ui.icon_button(ri.cut_right(36.0), g::POWER, tr("Power"), Act::Open(What::Menu(Menu::Power)));
    ui.icon_button(ri.cut_right(36.0), g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::General)));
    ui.icon_button(ri.cut_right(36.0), g::LOCK, tr("Lock"), Act::Session(Session::Lock));
    left.cut_right(8.0);
    let btns = left.columns(2, 8.0);
    ui.p.fill(btns[0], 14.0, c.card);
    ui.center(tr("Look"), btns[0], 12.5, 600, c.text);
    ui.spot(btns[0], tr("Look"), 14.0, Act::Open(What::Quick(Quick::Look)));
    ui.p.fill(btns[1], 14.0, c.card);
    ui.center(tr("Settings"), btns[1], 12.5, 600, c.text);
    ui.spot(btns[1], tr("Settings"), 14.0, Act::Open(What::Settings(Page::General)));
}

fn numeric_pill_slider(ui: &mut Ui, r: Rect, v: f32, glyph: char, label: &str, slide: Slide) {
    let c = ui.c;
    let v = v.clamp(0.0, 1.0);
    let fill_col = if c.dark { rgb(0xf4f4f6) } else { rgb(0x181920) };
    let on_fill = if c.dark { rgb(0x111216) } else { rgb(0xffffff) };
    ui.p.fill(r, 15.0, c.card);
    let fw = (r.w * v).max(if v > 0.0 { 38.0 } else { 0.0 });
    if fw > 0.0 {
        ui.p.fill(rect(r.x, r.y, fw, r.h), 15.0, fill_col);
    }
    ui.p.icon(glyph, rect(r.x + 8.0, r.y, 26.0, r.h), 15.0, if fw >= 34.0 { on_fill } else { c.text });
    let num = format!("{}", (v * 100.0).round() as u32);
    let num_r = rect(r.right() - 44.0, r.y, 34.0, r.h);
    let covered = fw >= r.w - 42.0;
    ui.center(&num, num_r, 12.5, 700, if covered { on_fill } else { c.dim });
    let s = ui.spot(r, label, 15.0, Act::Slide(slide));
    s.role = Role::Slider;
    s.value = v;
    s.glow = None;
}

/// 1. Onde — The original Hobabi/Refract clean pill style.
fn main_onde(ui: &mut Ui, a: &mut Rect) {
    let (st, c) = (ui.st, ui.c);
    // Top battery bar (84% · On battery)
    let mut top = a.cut_top(22.0);
    ui.stagger(top, 0);
    if let Some(b) = &st.battery {
        ui.text(&smooth_core::i18n::percent(b.percent), top.cut_left(64.0), 15.0, 700, c.text);
        ui.p.icon(battery_glyph(b), top.cut_right(26.0), 17.0, c.text);
        let status = if b.charging { tr("Charging") } else { tr("On battery") };
        let sw = ui.p.measure(status, 11.5, 400) + 10.0;
        ui.text(status, top.cut_right(sw), 11.5, 400, c.dim);
    } else {
        ui.text(smooth_core::APP, top, 13.0, 600, c.dim);
    }
    a.cut_top(6.0);

    let (w_gl, w_title, w_sub, w_on, w_act, w_more) = wifi_info(st);
    let w_r = a.cut_top(58.0);
    ui.stagger(w_r, 1);
    wide(ui, w_r, w_gl, w_title, &w_sub, w_on, w_act, w_more);
    a.cut_top(8.0);
    let (b_sub, b_on, b_act, b_more) = bt_info(st);
    let b_r = a.cut_top(58.0);
    ui.stagger(b_r, 2);
    wide(ui, b_r, g::BLUETOOTH, "Bluetooth", &b_sub, b_on, b_act, b_more);
    a.cut_top(10.0);

    let mut tiles = a.cut_top(216.0);
    ui.stagger(tiles, 3);
    if st.mixer {
        let label = tr("Volume mixer");
        ui.text(label, tiles.cut_top(26.0).inset(4.0, 0.0), 12.5, 600, c.dim);
        tiles.cut_bottom(8.0);
        ui.out.body = Some((tiles, session_height(st)));
    } else {
        shortcuts(ui, tiles);
    }
    a.cut_top(6.0);

    let mut vol_row = a.cut_top(40.0);
    ui.stagger(vol_row, 4);
    let mix_btn = vol_row.cut_right(40.0);
    vol_row.cut_right(8.0);
    numeric_pill_slider(ui, vol_row, if st.sound.muted { 0.0 } else { st.sound.volume }, volume_glyph(st), tr("Volume"), Slide::Volume);
    ui.p.fill(mix_btn, 14.0, c.card);
    ui.p.icon(g::HEADPHONES, mix_btn, 15.0, c.text);
    ui.spot(mix_btn, tr("Sound"), 14.0, Act::Open(What::Quick(Quick::Sound)));
    a.cut_top(8.0);

    if let Some(s) = brightness(st, ui.ctx) {
        let mut br_row = a.cut_top(40.0);
        ui.stagger(br_row, 4);
        let pwr_btn = br_row.cut_right(40.0);
        br_row.cut_right(8.0);
        numeric_pill_slider(ui, br_row, s.level, g::SUN, tr("Brightness"), Slide::Brightness(s.monitor));
        ui.p.fill(pwr_btn, 14.0, c.card);
        ui.p.icon(g::SPEED, pwr_btn, 15.0, c.text);
        ui.spot(pwr_btn, tr("Power"), 14.0, Act::Open(What::Quick(Quick::Power)));
        a.cut_top(10.0);
    }
}

/// 2. Pebbles — Big solid colorful shapes, circular buttons, no spare words.
fn main_pebbles(ui: &mut Ui, a: &mut Rect) {
    let (st, c) = (ui.st, ui.c);
    let (w_gl, w_title, w_sub, w_on, w_act, w_more) = wifi_info(st);
    let (b_sub, b_on, b_act, b_more) = bt_info(st);
    let top = a.cut_top(92.0).columns(2, 10.0);
    for (r, gl, title, sub, on, col, act, more) in [(top[0], w_gl, w_title, w_sub, w_on, rgb(0x38bdf8), w_act, w_more), (top[1], g::BLUETOOTH, "Bluetooth", b_sub, b_on, rgb(0x818cf8), b_act, b_more)]
    {
        let bg = if on { col } else { c.card };
        let fg = if on { rgb(0x0b1220) } else { c.text };
        ui.p.fill(r, 22.0, bg);
        ui.p.icon(gl, rect(r.x + 12.0, r.y + 10.0, 24.0, 24.0), 18.0, fg);
        ui.text(title, rect(r.x + 14.0, r.bottom() - 38.0, r.w - 28.0, 18.0), 13.5, 700, fg);
        ui.text(&sub, rect(r.x + 14.0, r.bottom() - 21.0, r.w - 28.0, 15.0), 11.0, 400, fg.alpha(0.8));
        ui.spot(r, title, 22.0, more.unwrap_or(act)).role = Role::Toggle(on);
    }
    a.cut_top(10.0);

    // Middle row: horizontal compact sliders on left + 2x2 circular buttons on right
    let mid = a.cut_top(128.0).columns(2, 10.0);
    let mut left = mid[0];
    numeric_pill_slider(ui, left.cut_top(58.0), if st.sound.muted { 0.0 } else { st.sound.volume }, volume_glyph(st), tr("Volume"), Slide::Volume);
    left.cut_top(12.0);
    if let Some(s) = brightness(st, ui.ctx) {
        numeric_pill_slider(ui, left.cut_top(58.0), s.level, g::SUN, tr("Brightness"), Slide::Brightness(s.monitor));
    } else {
        let pwr = left.cut_top(58.0);
        ui.p.fill(pwr, 18.0, c.card);
        ui.center(tr("Power"), pwr, 13.0, 600, c.text);
        ui.spot(pwr, tr("Power"), 18.0, Act::Open(What::Quick(Quick::Power)));
    }

    let mut right = mid[1];
    let r1 = right.cut_top(58.0).columns(2, 10.0);
    right.cut_top(12.0);
    let r2 = right.cut_top(58.0).columns(2, 10.0);
    let circles = [
        (r1[0], g::BELL, tr("Quiet"), Some(st.cfg.alerts.do_not_disturb), Act::Set(Rc::new(|c| c.alerts.do_not_disturb ^= true))),
        (r1[1], g::NIGHT, tr("Night light"), None, Act::Url("ms-settings:nightlight".into())),
        (r2[0], g::PICTURE, tr("Screenshot"), None, Act::Url("ms-screenclip:".into())),
        (r2[1], g::PICKER, tr("Colour picker"), None, Act::ColorPicker),
    ];
    for (r, gl, lbl, on, act) in circles {
        let lit = on == Some(true);
        ui.p.circle(r.cx(), r.cy(), 27.0, if lit { c.accent } else { c.card });
        ui.p.icon(gl, r, 18.0, if lit { c.on_accent } else { c.text });
        let sp = ui.spot(r, lbl, 28.0, act);
        sp.tip = Some(lbl.into());
        if let Some(v) = on {
            sp.role = Role::Toggle(v);
        }
    }
    a.cut_top(10.0);

    // Bottom circle dock: Sound, Battery green badge, Power, Settings
    let bot = a.cut_top(54.0).columns(4, 10.0);
    ui.p.circle(bot[0].cx(), bot[0].cy(), 25.0, c.card);
    ui.p.icon(g::HEADPHONES, bot[0], 17.0, c.text);
    ui.spot(bot[0], tr("Sound"), 25.0, Act::Open(What::Quick(Quick::Sound)));

    let pct = st.battery.as_ref().map_or(100, |b| b.percent);
    ui.p.circle(bot[1].cx(), bot[1].cy(), 25.0, rgb(0x4ade80));
    ui.center(&format!("{pct}"), bot[1], 15.0, 800, rgb(0x0b1220));
    ui.spot(bot[1], tr("Power"), 25.0, Act::Open(What::Quick(Quick::Power)));

    ui.p.circle(bot[2].cx(), bot[2].cy(), 25.0, c.card);
    ui.p.icon(g::BRUSH, bot[2], 17.0, c.text);
    ui.spot(bot[2], tr("Look"), 25.0, Act::Open(What::Quick(Quick::Look)));

    ui.p.circle(bot[3].cx(), bot[3].cy(), 25.0, c.card);
    ui.p.icon(g::SETTINGS, bot[3], 17.0, c.text);
    ui.spot(bot[3], tr("Settings"), 25.0, Act::Open(What::Settings(Page::General)));
    a.cut_top(12.0);
}

/// 3. Graphite — Deep greys, lime highlights & segmented LED notch sliders.
fn main_graphite(ui: &mut Ui, a: &mut Rect) {
    let (st, c) = (ui.st, ui.c);
    let lime = rgb(0xd4f258);
    let on_lime = rgb(0x14170a);
    let (w_gl, w_title, w_sub, w_on, w_act, w_more) = wifi_info(st);
    let (b_sub, b_on, b_act, b_more) = bt_info(st);
    let top = a.cut_top(76.0).columns(2, 8.0);
    for (r, gl, title, sub, on, act, more) in [(top[0], w_gl, w_title, w_sub, w_on, w_act, w_more), (top[1], g::BLUETOOTH, "Bluetooth", b_sub, b_on, b_act, b_more)] {
        ui.p.fill(r, 16.0, if on { lime } else { c.card });
        let fg = if on { on_lime } else { c.text };
        ui.p.icon(gl, rect(r.x + 12.0, r.y + 10.0, 22.0, 22.0), 16.0, fg);
        ui.text(title, rect(r.x + 12.0, r.bottom() - 36.0, r.w - 24.0, 17.0), 13.0, 700, fg);
        ui.text(&sub, rect(r.x + 12.0, r.bottom() - 20.0, r.w - 24.0, 15.0), 11.0, 400, fg.alpha(0.78));
        ui.spot(r, title, 16.0, more.unwrap_or(act)).role = Role::Toggle(on);
    }
    a.cut_top(10.0);

    let notch_slider = |ui: &mut Ui, r: Rect, label: &str, v: f32, slide: Slide| {
        let v = v.clamp(0.0, 1.0);
        ui.p.fill(r, 14.0, c.card);
        let mut inner = r.inset(12.0, 8.0);
        let mut head = inner.cut_top(16.0);
        ui.text(label, head.cut_left(140.0), 11.5, 600, c.dim);
        ui.center(&format!("{}", (v * 100.0).round() as u32), head.cut_right(36.0), 12.0, 700, lime);
        inner.cut_top(6.0);
        let segs = 28usize;
        let lit = (v * segs as f32).round() as usize;
        for (i, bar) in inner.columns(segs, 3.0).into_iter().enumerate() {
            ui.p.fill(bar, 2.0, if i < lit { lime } else { c.track });
        }
        let s = ui.spot(r, label, 14.0, Act::Slide(slide));
        s.role = Role::Slider;
        s.value = v;
        s.glow = None;
    };

    notch_slider(ui, a.cut_top(56.0), tr("Sound"), if st.sound.muted { 0.0 } else { st.sound.volume }, Slide::Volume);
    a.cut_top(8.0);
    if let Some(s) = brightness(st, ui.ctx) {
        notch_slider(ui, a.cut_top(56.0), tr("Brightness"), s.level, Slide::Brightness(s.monitor));
        a.cut_top(8.0);
    }
    shortcuts(ui, a.cut_top(216.0));
    a.cut_top(10.0);
}

/// 4. Ink — Type, one big number, some air (Swiss editorial minimalism).
fn main_ink(ui: &mut Ui, a: &mut Rect) {
    let (st, c) = (ui.st, ui.c);
    let pct = st.battery.as_ref().map(|b| format!("{}%", b.percent)).unwrap_or_else(|| smooth_core::i18n::percent((st.sound.volume * 100.0).round() as u32));
    let mut head = a.cut_top(54.0);
    ui.text(&pct, head.cut_left(140.0), 36.0, 300, c.text);
    let sub = st.battery.as_ref().map(|b| if b.charging { tr("Charging") } else { tr("On battery") }).unwrap_or(tr("Sound"));
    ui.text(sub, rect(head.x, head.bottom() - 22.0, head.w, 18.0), 12.0, 400, c.dim);
    a.cut_top(4.0);

    let (w_gl, w_title, w_sub, w_on, w_act, w_more) = wifi_info(st);
    let (b_sub, b_on, b_act, b_more) = bt_info(st);
    let _ = w_gl;
    let focus = st.timer.as_ref().is_some_and(|t| t.focus);
    let rows: [(&str, String, bool, Act); 4] = [
        (w_title, w_sub, w_on, w_more.unwrap_or(w_act)),
        ("Bluetooth", b_sub, b_on, b_more.unwrap_or(b_act)),
        (tr("Quiet"), if st.cfg.alerts.do_not_disturb { tr("On").into() } else { tr("Off").into() }, st.cfg.alerts.do_not_disturb, Act::Set(Rc::new(|c| c.alerts.do_not_disturb ^= true))),
        (tr("Focus"), if focus { tr("On").into() } else { tr("Off").into() }, focus, if focus { Act::TimerStop } else { Act::Focus }),
    ];
    for (k, v, on, act) in rows {
        let mut r = a.cut_top(34.0);
        let vw = ui.p.measure(&v, 13.0, 500) + 12.0;
        ui.text(&v, r.cut_right(vw), 13.0, 500, if on { c.accent } else { c.dim });
        ui.text(k, r, 14.0, 500, c.text);
        ui.spot(rect(r.x, r.y, r.w + vw, r.h), k, 8.0, act);
        a.cut_top(2.0);
    }
    a.cut_top(8.0);

    let hairline = |ui: &mut Ui, r: Rect, glyph: char, v: f32, label: &str, slide: Slide| {
        let v = v.clamp(0.0, 1.0);
        let mut row = r;
        ui.p.icon(glyph, row.cut_left(26.0), 14.0, c.dim);
        let num = format!("{}", (v * 100.0).round() as u32);
        ui.center(&num, row.cut_right(34.0), 12.0, 600, c.text);
        let bar = row.inset(6.0, 0.0);
        let track = rect(bar.x, bar.cy() - 1.5, bar.w, 3.0);
        ui.p.fill(track, 1.5, c.track);
        ui.p.fill(rect(track.x, track.y, track.w * v, track.h), 1.5, c.text);
        let s = ui.spot(r, label, 8.0, Act::Slide(slide));
        s.role = Role::Slider;
        s.value = v;
        s.glow = None;
    };
    hairline(ui, a.cut_top(30.0), volume_glyph(st), if st.sound.muted { 0.0 } else { st.sound.volume }, tr("Volume"), Slide::Volume);
    a.cut_top(4.0);
    if let Some(s) = brightness(st, ui.ctx) {
        hairline(ui, a.cut_top(30.0), g::SUN, s.level, tr("Brightness"), Slide::Brightness(s.monitor));
        a.cut_top(4.0);
    }
    a.cut_top(12.0);
}

/// 5. Glow — Radial arc dials you read at a glance.
fn main_glow(ui: &mut Ui, a: &mut Rect) {
    let (st, c) = (ui.st, ui.c);
    let dials = a.cut_top(126.0).columns(2, 10.0);
    let dial = |ui: &mut Ui, r: Rect, v: f32, glyph: char, label: &str, slide: Slide| {
        let v = v.clamp(0.0, 1.0);
        ui.p.fill(r, 20.0, c.card);
        let cx = r.cx();
        let cy = r.y + 52.0;
        ui.p.ring(cx, cy, 38.0, 6.0, v, c.accent, c.track);
        ui.center(&format!("{}", (v * 100.0).round() as u32), rect(cx - 28.0, cy - 16.0, 56.0, 22.0), 20.0, 700, c.text);
        ui.p.icon(glyph, rect(cx - 10.0, cy + 8.0, 20.0, 16.0), 13.0, c.dim);
        ui.center(label, rect(r.x + 8.0, r.bottom() - 24.0, r.w - 16.0, 16.0), 11.5, 500, c.dim);
        let s = ui.spot(r, label, 20.0, Act::Slide(slide));
        s.role = Role::Slider;
        s.value = v;
        s.glow = None;
    };
    dial(ui, dials[0], if st.sound.muted { 0.0 } else { st.sound.volume }, volume_glyph(st), tr("Sound"), Slide::Volume);
    if let Some(s) = brightness(st, ui.ctx) {
        dial(ui, dials[1], s.level, g::SUN, tr("Brightness"), Slide::Brightness(s.monitor));
    } else {
        let pct = st.battery.as_ref().map_or(1.0, |b| b.percent as f32 / 100.0);
        dial(ui, dials[1], pct, g::SPEED, tr("Power"), Slide::Volume);
    }
    a.cut_top(10.0);

    let (w_gl, w_title, w_sub, w_on, w_act, w_more) = wifi_info(st);
    wide(ui, a.cut_top(52.0), w_gl, w_title, &w_sub, w_on, w_act, w_more);
    a.cut_top(8.0);
    let (b_sub, b_on, b_act, b_more) = bt_info(st);
    wide(ui, a.cut_top(52.0), g::BLUETOOTH, "Bluetooth", &b_sub, b_on, b_act, b_more);
    a.cut_top(10.0);

    shortcuts(ui, a.cut_top(216.0));
    a.cut_top(10.0);
}

/// 6. Poster — Big flat color, big numbers.
fn main_poster(ui: &mut Ui, a: &mut Rect) {
    let (st, c) = (ui.st, ui.c);
    let yellow = rgb(0xfacc15);
    let white = rgb(0xf8fafc);
    let ink = rgb(0x111216);
    let block = |ui: &mut Ui, r: Rect, title: &str, v: f32, col: Color, glyph: char, slide: Slide| {
        let v = v.clamp(0.0, 1.0);
        ui.p.fill(r, 18.0, c.card);
        let fw = (r.w * v).max(if v > 0.0 { 96.0 } else { 0.0 });
        if fw > 0.0 {
            ui.p.fill(rect(r.x, r.y, fw, r.h), 18.0, col);
        }
        let fg = if fw > 90.0 { ink } else { c.text };
        ui.text(title, rect(r.x + 14.0, r.y + 8.0, 120.0, 14.0), 11.0, 600, fg);
        ui.text(&format!("{}", (v * 100.0).round() as u32), rect(r.x + 14.0, r.y + 22.0, 120.0, 36.0), 30.0, 800, fg);
        ui.p.icon(glyph, rect(r.right() - 36.0, r.y + 10.0, 24.0, 24.0), 16.0, if fw > r.w - 40.0 { ink } else { c.dim });
        let s = ui.spot(r, title, 18.0, Act::Slide(slide));
        s.role = Role::Slider;
        s.value = v;
        s.glow = None;
    };
    block(ui, a.cut_top(64.0), tr("Volume"), if st.sound.muted { 0.0 } else { st.sound.volume }, yellow, volume_glyph(st), Slide::Volume);
    a.cut_top(8.0);
    if let Some(s) = brightness(st, ui.ctx) {
        block(ui, a.cut_top(64.0), tr("Brightness"), s.level, white, g::SUN, Slide::Brightness(s.monitor));
        a.cut_top(8.0);
    }
    a.cut_top(2.0);
    let (w_gl, w_title, w_sub, w_on, w_act, w_more) = wifi_info(st);
    wide(ui, a.cut_top(50.0), w_gl, w_title, &w_sub, w_on, w_act, w_more);
    a.cut_top(8.0);
    let (b_sub, b_on, b_act, b_more) = bt_info(st);
    wide(ui, a.cut_top(50.0), g::BLUETOOTH, "Bluetooth", &b_sub, b_on, b_act, b_more);
    a.cut_top(10.0);
    shortcuts(ui, a.cut_top(216.0));
    a.cut_top(10.0);
}

/// 7. Deck — Wide landscape layout: two tall vertical sliders on left + Wi-Fi/BT + 3×4 neon-active grid on right.
fn main_deck(ui: &mut Ui, a: &mut Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut area = a.cut_top(336.0);
    let mut left = area.cut_left(112.0);
    ui.stagger(left, 0);
    area.cut_left(12.0);
    let mut right = area;
    ui.stagger(right, 1);

    // Left: two tall vertical sliders (Volume + Brightness) + Sound/Power pills underneath
    let bot_btns = left.cut_bottom(42.0).columns(2, 8.0);
    left.cut_bottom(8.0);
    ui.p.fill(bot_btns[0], 14.0, c.card);
    ui.p.icon(g::HEADPHONES, bot_btns[0], 16.0, c.text);
    ui.spot(bot_btns[0], tr("Sound"), 14.0, Act::Open(What::Quick(Quick::Sound)));
    ui.p.fill(bot_btns[1], 14.0, c.card);
    ui.p.icon(g::SPEED, bot_btns[1], 16.0, c.text);
    ui.spot(bot_btns[1], tr("Power"), 14.0, Act::Open(What::Quick(Quick::Power)));

    let sl_cols = left.columns(2, 8.0);
    let fill_col = if c.dark { rgb(0xf4f4f6) } else { rgb(0x181920) };
    let on_fill = if c.dark { rgb(0x111216) } else { rgb(0xffffff) };
    let draw_v_slider = |ui: &mut Ui, r: Rect, v: f32, gl: char, lbl: &str, slide: Slide| {
        let v = v.clamp(0.0, 1.0);
        ui.p.fill(r, 18.0, c.card);
        let fh = (r.h * v).max(if v > 0.0 { 38.0 } else { 0.0 });
        if fh > 0.0 {
            ui.p.fill(rect(r.x, r.bottom() - fh, r.w, fh), 18.0, fill_col);
        }
        let num = format!("{}", (v * 100.0).round() as u32);
        let top_covered = fh >= r.h - 26.0;
        ui.center(&num, rect(r.x, r.y + 8.0, r.w, 18.0), 12.0, 700, if top_covered { on_fill } else { c.dim });
        ui.p.icon(gl, rect(r.x, r.bottom() - 34.0, r.w, 26.0), 16.0, if fh >= 34.0 { on_fill } else { c.text });
        let s = ui.spot(r, lbl, 18.0, Act::Slide(slide));
        s.role = Role::Slider;
        s.value = v;
        s.glow = None;
    };
    draw_v_slider(ui, sl_cols[0], if st.sound.muted { 0.0 } else { st.sound.volume }, volume_glyph(st), tr("Volume"), Slide::Volume);
    if let Some(s) = brightness(st, ui.ctx) {
        draw_v_slider(ui, sl_cols[1], s.level, g::SUN, tr("Brightness"), Slide::Brightness(s.monitor));
    } else {
        let pct = st.battery.as_ref().map_or(1.0, |b| b.percent as f32 / 100.0);
        draw_v_slider(ui, sl_cols[1], pct, g::SPEED, tr("Power"), Slide::Volume);
    }

    // Right: top battery bar + 2-col Wi-Fi & BT + 3x4 grid with vibrant neon active states + footer
    let mut top = right.cut_top(22.0);
    if let Some(b) = &st.battery {
        ui.text(&smooth_core::i18n::percent(b.percent), top.cut_left(58.0), 15.0, 700, c.text);
        ui.p.icon(battery_glyph(b), top.cut_right(26.0), 17.0, c.text);
        let status = if b.charging { tr("Charging") } else { tr("On battery") };
        let sw = ui.p.measure(status, 11.5, 400) + 10.0;
        ui.text(status, top.cut_right(sw), 11.5, 400, c.dim);
    } else {
        ui.text(smooth_core::APP, top, 13.0, 600, c.dim);
    }
    right.cut_top(6.0);

    let net_row = right.cut_top(52.0).columns(2, 8.0);
    let (w_gl, w_title, w_sub, w_on, w_act, w_more) = wifi_info(st);
    wide(ui, net_row[0], w_gl, w_title, &w_sub, w_on, w_act, w_more);
    let (b_sub, b_on, b_act, b_more) = bt_info(st);
    wide(ui, net_row[1], g::BLUETOOTH, "Bluetooth", &b_sub, b_on, b_act, b_more);
    right.cut_top(8.0);

    shortcuts(ui, right.cut_top(204.0));
    right.cut_top(6.0);
    draw_footer(ui, right.cut_top(38.0));
}

/// 8. Bento — Asymmetric bold lime blocks: 2x2 Wi-Fi hero, Bluetooth + wide Night/Focus lime pills, grid + sliders.
fn main_bento(ui: &mut Ui, a: &mut Rect) {
    let (st, c) = (ui.st, ui.c);
    let lime = rgb(0xd4f258);
    let ink = rgb(0x14170a);

    let mut top = a.cut_top(22.0);
    ui.stagger(top, 0);
    if let Some(b) = &st.battery {
        ui.text(&smooth_core::i18n::percent(b.percent), top.cut_left(64.0), 15.0, 700, c.text);
        ui.p.icon(battery_glyph(b), top.cut_right(26.0), 17.0, c.text);
        let status = if b.charging { tr("Charging") } else { tr("On battery") };
        let sw = ui.p.measure(status, 11.5, 400) + 10.0;
        ui.text(status, top.cut_right(sw), 11.5, 400, c.dim);
    } else {
        ui.text(smooth_core::APP, top, 13.0, 600, c.dim);
    }
    a.cut_top(6.0);

    // Asymmetric 2-col top: giant 2x2 lime Wi-Fi on left; Bluetooth + wide lime Focus on right
    let hero = a.cut_top(132.0).columns(2, 8.0);
    ui.stagger(hero[0], 1);
    ui.stagger(hero[1], 1);
    let (w_gl, w_title, w_sub, w_on, w_act, w_more) = wifi_info(st);
    let wbg = if w_on { lime } else { c.card };
    let wfg = if w_on { ink } else { c.text };
    ui.p.fill(hero[0], 20.0, wbg);
    ui.p.icon(w_gl, rect(hero[0].x + 14.0, hero[0].y + 14.0, 26.0, 26.0), 20.0, wfg);
    ui.text(&w_sub, rect(hero[0].x + 14.0, hero[0].bottom() - 42.0, hero[0].w - 28.0, 20.0), 15.0, 700, wfg);
    ui.text(w_title, rect(hero[0].x + 14.0, hero[0].bottom() - 22.0, hero[0].w - 28.0, 16.0), 11.5, 500, wfg.alpha(0.78));
    ui.spot(hero[0], w_title, 20.0, w_more.unwrap_or(w_act)).role = Role::Toggle(w_on);

    let mut rcol = hero[1];
    let bt_r = rcol.cut_top(62.0);
    let (b_sub, b_on, b_act, b_more) = bt_info(st);
    ui.p.fill(bt_r, 17.0, c.card);
    let mut bti = bt_r.inset(10.0, 0.0);
    let bi = bti.cut_left(34.0).center(34.0, 34.0);
    ui.p.circle(bi.cx(), bi.cy(), 17.0, if b_on { lime } else { c.track });
    ui.p.icon(g::BLUETOOTH, bi, 15.0, if b_on { ink } else { c.text });
    bti.cut_left(8.0);
    ui.text("Bluetooth", rect(bti.x, bti.cy() - 16.0, bti.w, 17.0), 12.5, 600, c.text);
    ui.text(&b_sub, rect(bti.x, bti.cy() + 1.0, bti.w, 15.0), 11.0, 400, c.dim);
    ui.spot(bt_r, "Bluetooth", 17.0, b_more.unwrap_or(b_act)).role = Role::Toggle(b_on);
    rcol.cut_top(8.0);

    let focus = st.timer.as_ref().is_some_and(|t| t.focus);
    let f_bg = if focus || c.dark { lime } else { c.card };
    let f_fg = if focus || c.dark { ink } else { c.text };
    ui.p.fill(rcol, 17.0, f_bg);
    ui.p.icon(g::NIGHT, rect(rcol.x + 12.0, rcol.y + 8.0, 20.0, 20.0), 16.0, f_fg);
    ui.text(tr("Night light"), rect(rcol.x + 12.0, rcol.bottom() - 24.0, rcol.w - 24.0, 16.0), 12.0, 700, f_fg);
    ui.spot(rcol, tr("Night light"), 17.0, Act::Url("ms-settings:nightlight".into()));
    a.cut_top(8.0);

    // Row 2: Wide lime Focus/VPN pill on left + 2 dark squares (Airplane, Saver) on right
    let row2 = a.cut_top(60.0).columns(2, 8.0);
    ui.stagger(row2[0], 2);
    ui.stagger(row2[1], 2);
    ui.p.fill(row2[0], 17.0, if focus { lime } else { c.card });
    let ffg2 = if focus { ink } else { c.text };
    ui.p.icon(g::FOCUS, rect(row2[0].x + 12.0, row2[0].y + 8.0, 20.0, 20.0), 16.0, ffg2);
    ui.text(tr("Focus"), rect(row2[0].x + 12.0, row2[0].bottom() - 24.0, row2[0].w - 24.0, 16.0), 12.0, 700, ffg2);
    ui.spot(row2[0], tr("Focus"), 17.0, if focus { Act::TimerStop } else { Act::Focus }).role = Role::Toggle(focus);

    let pair = row2[1].columns(2, 8.0);
    small(ui, pair[0], g::GLOBE, tr("Airplane"), None, Act::Url("ms-settings:network-airplanemode".into()));
    let saver = st.battery.is_some_and(|b| b.saver) || st.mode == Some(Mode::Efficiency);
    small(ui, pair[1], g::LEAF, tr("Saver"), Some(saver), Act::Open(What::Quick(Quick::Power)));
    a.cut_top(8.0);

    // 2x4 compact dark grid
    let grid = a.cut_top(134.0);
    ui.stagger(grid, 3);
    let mut g_area = grid;
    let g_rows: [[(char, &str, Option<bool>, Act); 4]; 2] = [
        [
            (g::WIFI[4], tr("Hotspot"), None, Act::Url("ms-settings:network-mobilehotspot".into())),
            (g::SHIELD, "VPN", None, Act::Url("ms-settings:network-vpn".into())),
            (g::SCREEN, tr("Displays"), None, Act::Url("ms-settings:display".into())),
            (g::CAST, tr("Cast"), None, Act::Url("ms-settings-connectabledevices:devicediscovery".into())),
        ],
        [
            (g::PICTURE, tr("Snip"), None, Act::Url("ms-screenclip:".into())),
            (g::CAMERA, tr("Record"), None, Act::Url("ms-screenclip:".into())),
            (g::BRUSH, if c.dark { tr("Dark") } else { tr("Light") }, Some(c.dark), {
                let dark = c.dark;
                Act::Set(Rc::new(move |c| c.look.theme = if dark { smooth_core::config::Theme::Light } else { smooth_core::config::Theme::Dark }))
            }),
            (g::ACCESS, tr("Access"), None, Act::Url("ms-settings:easeofaccess".into())),
        ],
    ];
    for r_items in g_rows {
        let cols = g_area.cut_top(62.0).columns(4, 8.0);
        for (r, (gl, lbl, on, act)) in cols.into_iter().zip(r_items) {
            small(ui, r, gl, lbl, on, act);
        }
        g_area.cut_top(8.0);
    }
    a.cut_top(4.0);

    let mut vol_row = a.cut_top(40.0);
    ui.stagger(vol_row, 4);
    let mix_btn = vol_row.cut_right(40.0);
    vol_row.cut_right(8.0);
    numeric_pill_slider(ui, vol_row, if st.sound.muted { 0.0 } else { st.sound.volume }, volume_glyph(st), tr("Volume"), Slide::Volume);
    ui.p.fill(mix_btn, 14.0, c.card);
    ui.p.icon(g::HEADPHONES, mix_btn, 15.0, c.text);
    ui.spot(mix_btn, tr("Sound"), 14.0, Act::Open(What::Quick(Quick::Sound)));
    a.cut_top(8.0);

    if let Some(s) = brightness(st, ui.ctx) {
        let mut br_row = a.cut_top(40.0);
        ui.stagger(br_row, 4);
        let pwr_btn = br_row.cut_right(40.0);
        br_row.cut_right(8.0);
        numeric_pill_slider(ui, br_row, s.level, g::SUN, tr("Brightness"), Slide::Brightness(s.monitor));
        ui.p.fill(pwr_btn, 14.0, c.card);
        ui.p.icon(g::SPEED, pwr_btn, 15.0, c.text);
        ui.spot(pwr_btn, tr("Power"), 14.0, Act::Open(What::Quick(Quick::Power)));
        a.cut_top(10.0);
    }
}

fn shortcuts(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let focus = st.timer.as_ref().is_some_and(|t| t.focus);
    let saver = st.battery.is_some_and(|b| b.saver) || st.mode == Some(Mode::Efficiency);
    let page0: [(char, &str, Option<bool>, Act); 12] = [
        (g::GLOBE, tr("Airplane"), None, Act::Url("ms-settings:network-airplanemode".into())),
        (g::LEAF, tr("Saver"), Some(saver), Act::Open(What::Quick(Quick::Power))),
        (g::NIGHT, tr("Night light"), None, Act::Url("ms-settings:nightlight".into())),
        (g::FOCUS, tr("Focus"), Some(focus), if focus { Act::TimerStop } else { Act::Focus }),
        (g::WIFI[4], tr("Hotspot"), None, Act::Url("ms-settings:network-mobilehotspot".into())),
        (g::SHIELD, "VPN", None, Act::Url("ms-settings:network-vpn".into())),
        (g::SCREEN, tr("Displays"), None, Act::Url("ms-settings:display".into())),
        (g::CAST, tr("Cast"), None, Act::Url("ms-settings-connectabledevices:devicediscovery".into())),
        (g::PICTURE, tr("Snip"), None, Act::Url("ms-screenclip:".into())),
        (g::CAMERA, tr("Record"), None, Act::Url("ms-screenclip:".into())),
        (g::BRUSH, if c.dark { tr("Dark") } else { tr("Light") }, Some(c.dark), {
            let dark = c.dark;
            Act::Set(Rc::new(move |c| c.look.theme = if dark { smooth_core::config::Theme::Light } else { smooth_core::config::Theme::Dark }))
        }),
        (g::ACCESS, tr("Access"), None, Act::Url("ms-settings:easeofaccess".into())),
    ];
    let page1: [(char, &str, Option<bool>, Act); 8] = [
        (g::BELL, tr("Quiet"), Some(st.cfg.alerts.do_not_disturb), Act::Set(Rc::new(|c| c.alerts.do_not_disturb ^= true))),
        (g::HEADPHONES, tr("Volume mixer"), Some(st.mixer), Act::Mixer),
        (g::PICKER, tr("Colour picker"), None, Act::ColorPicker),
        (g::CPU, tr("Task Manager"), None, Act::Url("taskmgr.exe".into())),
        (g::STASH, tr("Clipboard"), None, Act::Open(What::Clips)),
        (g::SPEED, tr("Power"), None, Act::Open(What::Quick(Quick::Power))),
        (g::BLUETOOTH, "Bluetooth", None, Act::Open(What::Quick(Quick::Bluetooth))),
        (g::SETTINGS, tr("Settings"), None, Act::Open(What::Settings(Page::General))),
    ];
    let list: Vec<(char, &str, Option<bool>, Act)> = if st.quick_page == 0 { page0.into() } else { page1.into() };
    let mut it = list.into_iter();
    for _ in 0..3 {
        for r in a.cut_top(60.0).columns(4, 7.0) {
            if let Some((gl, l, on, act)) = it.next() {
                small(ui, r, gl, l, on, act);
            }
        }
        a.cut_top(6.0);
    }
    // Page indicator pills (• •) — click to switch pages
    let dots = a.cut_top(14.0);
    let mut dx = dots.cx() - 16.0;
    for p in 0..2u8 {
        let on = st.quick_page == p;
        let w = if on { 18.0 } else { 7.0 };
        let r = rect(dx, dots.cy() - 2.5, w, 5.0);
        ui.p.fill(r, 2.5, if on { c.text } else { c.faint.alpha(0.55) });
        ui.spot(r.inset(-4.0, -5.0), tr("Next"), 6.0, Act::QuickPage(p));
        dx += w + 6.0;
    }
}

fn wifi(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let on = st.net.wifi.unwrap_or(false);
    let style = st.cfg.look.style_for(smooth_core::config::LookPanel::Quick);
    let mut h = a.cut_top(36.0);
    a.cut_top(12.0);
    ui.icon_button(h.cut_left(36.0).center(32.0, 32.0), g::BACK, tr("Back"), Act::Open(What::Quick(Quick::Main)));
    h.cut_left(6.0);
    if let Some(w_on) = st.net.wifi {
        ui.toggle(h.cut_right(46.0), 0.0, 12.0, w_on, "Wi-Fi", Act::Wifi(!w_on));
        h.cut_right(6.0);
    }
    if on {
        let rb = h.cut_right(32.0).center(28.0, 28.0);
        ui.icon_button(rb, g::REFRESH, tr("Refresh"), if st.net.scanning { Act::None } else { Act::RefreshWifi });
        h.cut_right(4.0);
    }
    ui.text("Wi-Fi", h, 16.0, 600, c.text);

    // Bottom 4 quick-action tiles (Hotspot / VPN / Airplane / Settings)
    let foot = a.cut_bottom(62.0).columns(4, 8.0);
    a.cut_bottom(10.0);
    for (r, (gl, lbl, url)) in foot.into_iter().zip([
        (g::WIFI[4], tr("Hotspot"), "ms-settings:network-mobilehotspot"),
        (g::SHIELD, "VPN", "ms-settings:network-vpn"),
        (g::GLOBE, tr("Airplane"), "ms-settings:network-airplanemode"),
        (g::SETTINGS, tr("Settings"), "ms-settings:network-wifi"),
    ]) {
        ui.p.fill(r, 14.0, c.card);
        ui.p.icon(gl, rect(r.x, r.y + 8.0, r.w, 24.0), 16.0, c.text);
        ui.center(lbl, rect(r.x + 2.0, r.bottom() - 22.0, r.w - 4.0, 16.0), 11.0, 500, c.dim);
        ui.spot(r, lbl, 14.0, Act::Url(url.into()));
    }

    if !on {
        ui.empty(a, g::WIFI[0], tr("Wi-Fi is off"), "");
        return;
    }
    if st.net.blocked {
        ui.empty(rect(a.x, a.y, a.w, a.h - 40.0), g::PLACE, tr("Windows hides the network list"), tr("Allow location access for desktop apps"));
        ui.button(rect(a.cx() - 90.0, a.bottom() - 44.0, 180.0, 34.0), None, tr("Open settings"), Kind::Normal, Act::Url("ms-settings:privacy-location".into()));
        return;
    }

    // Connected network hero card (Ink giant editorial type vs tinted accent card)
    if let Some(conn) = st.net.networks.iter().find(|w| w.connected) {
        if style == PanelStyle::Ink {
            let mut hero = a.cut_top(92.0);
            a.cut_top(6.0);
            ui.text(&conn.ssid, hero.cut_top(38.0), 30.0, 700, c.text);
            ui.text(tr("Connected"), hero.cut_top(20.0), 13.0, 400, c.dim);
            let disc = hero.cut_top(24.0).cut_left(100.0);
            ui.text(tr("Disconnect"), disc, 13.0, 600, rgb(0xef4444));
            ui.spot(disc, tr("Disconnect"), 8.0, Act::Disconnect);
        } else {
            let hero = a.cut_top(96.0);
            a.cut_top(10.0);
            let tint = c.accent;
            ui.p.fill_gradient(hero, 18.0, &[(0.0, tint.alpha(0.22)), (1.0, c.card)], true);
            let mut hi = hero.inset(14.0, 12.0);
            let badge = hi.cut_left(52.0).center(48.0, 48.0);
            ui.p.circle(badge.cx(), badge.cy(), 24.0, tint);
            ui.p.icon(g::WIFI[(conn.signal as usize / 25).clamp(1, 4)], badge, 20.0, c.on_accent);
            hi.cut_left(12.0);
            ui.text(&conn.ssid, hi.cut_top(22.0), 16.0, 700, c.text);
            ui.text(tr("Connected"), hi.cut_top(18.0), 12.0, 400, c.dim);
            hi.cut_top(6.0);
            let dw = (ui.p.measure(tr("Disconnect"), 11.5, 600) + 22.0).clamp(84.0, 128.0);
            let db = hi.cut_top(24.0).cut_left(dw);
            ui.p.fill(db, 12.0, c.raised);
            ui.center(tr("Disconnect"), db, 11.5, 600, c.text);
            ui.spot(db, tr("Disconnect"), 12.0, Act::Disconnect);
        }
    }

    let others = st.net.networks.iter().filter(|w| !w.connected).count();
    if st.net.networks.is_empty() {
        ui.empty(a, g::WIFI[4], tr("Looking for networks…"), "");
    } else if others > 0 {
        let ask = st.wifi_ask.is_some() as u8 as f32 * 46.0;
        ui.out.body = Some((a, others as f32 * 48.0 + ask));
    }
}

fn bluetooth(ui: &mut Ui, mut a: Rect) {
    let st = ui.st;
    let on = st.net.bluetooth.unwrap_or(false);
    head(ui, &mut a, "Bluetooth", st.net.bluetooth.map(|on| (on, Act::Bluetooth(!on))));
    let foot = a.cut_bottom(36.0);
    ui.button(foot, Some(g::ADD), tr("Devices"), Kind::Normal, Act::Url("ms-settings:bluetooth".into()));
    a.cut_bottom(10.0);
    if !on {
        ui.empty(a, g::BLUETOOTH, tr("Bluetooth is off"), "");
    } else if st.net.devices.is_empty() {
        ui.empty(a, g::BLUETOOTH, tr("No paired devices"), "");
    } else {
        ui.out.body = Some((a, st.net.devices.len() as f32 * 48.0));
    }
}

fn power(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    head(ui, &mut a, tr("Power"), None);
    if let Some(b) = &st.battery {
        let mut r = a.cut_top(64.0);
        a.cut_top(12.0);
        ui.card(r);
        r = r.inset(16.0, 0.0);
        let ring = r.cut_left(44.0);
        let col = if b.percent <= 15 && !b.plugged { c.bad } else { c.good };
        ui.p.ring(ring.cx(), ring.cy(), 18.0, 4.5, b.percent as f32 / 100.0, col, c.track);
        r.cut_left(12.0);
        ui.text(&smooth_core::i18n::percent(b.percent), rect(r.x, r.cy() - 21.0, r.w, 22.0), 17.0, 600, c.text);
        let sub = if b.charging {
            tr("Charging").to_string()
        } else if b.plugged {
            tr("Plugged in").to_string()
        } else {
            b.minutes.map_or(tr("On battery").to_string(), |m| tr("{} left").replace("{}", &smooth_core::i18n::span(m as i64 * 60)))
        };
        ui.text(&sub, rect(r.x, r.cy() + 2.0, r.w, 18.0), 12.5, 400, c.dim);
    }
    if let Some(m) = st.mode {
        ui.text(tr("Mode"), a.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
        let items: Vec<_> = [Mode::Efficiency, Mode::Balanced, Mode::Performance].into_iter().map(|x| (mode_name(x).to_string(), x == m, Act::Mode(x))).collect();
        ui.segments(a.cut_top(40.0), &items);
        a.cut_top(12.0);
    }
    ui.text(tr("Plan"), a.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
    for p in &st.plans {
        let r = a.cut_top(42.0).inset(0.0, 2.0);
        choice(ui, r, &p.name, p.active, Act::Plan(p.id));
    }
    a.cut_top(8.0);
    ui.button(a.cut_top(36.0), None, tr("Power settings"), Kind::Normal, Act::Url("ms-settings:powersleep".into()));
}

fn choice(ui: &mut Ui, r: Rect, label: &str, on: bool, act: Act) {
    let c = ui.c;
    ui.p.fill(r, 12.0, if on { c.accent.alpha(0.22) } else { c.card });
    let mut a = r.inset(14.0, 0.0);
    if on {
        ui.p.icon(g::CHECK, a.cut_right(20.0), 13.0, c.accent);
    }
    ui.text(label, a, 13.0, if on { 600 } else { 400 }, c.text);
    ui.spot(r, label, 12.0, act).role = Role::Radio(on);
}

pub fn body(ui: &mut Ui, q: Quick) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    match q {
        Quick::Tray => {
            for i in tray(st) {
                let r = a.cut_top(46.0).inset(0.0, 2.0);
                let key = st.tray[i].pin_key.clone();
                let label = tray_label(st, i);
                let on = st.cfg.bar.tray_pins.contains(&key);
                ui.p.fill(r, 13.0, c.card);
                ui.toggle(r, 12.0, 13.0, on, &label, toggle_pin(key));
                let mut row = r.inset(12.0, 0.0);
                ui.picture(&IconRef::File(format!("tray:{i}")), row.cut_left(22.0).center(16.0, 16.0));
                row.cut_left(10.0);
                row.cut_right(54.0);
                ui.text(&label, row, 13.0, 500, c.text);
            }
        }
        Quick::Wifi => {
            for w in st.net.networks.iter().filter(|w| !w.connected) {
                let r = a.cut_top(48.0).inset(0.0, 2.0);
                let ask = w.secure && !w.known;
                ui.spot(r, &w.ssid, 12.0, Act::Connect(w.ssid.clone(), ask)).role = Role::Radio(false);
                let mut r = r.inset(12.0, 0.0);
                ui.p.icon(g::WIFI[(w.signal as usize / 25).clamp(1, 4)], r.cut_left(20.0), 16.0, c.text);
                r.cut_left(12.0);
                if w.secure {
                    ui.p.icon(g::LOCK, r.cut_right(18.0), 11.0, c.faint);
                }
                if st.net.failed.as_deref() == Some(&w.ssid) {
                    ui.text(&w.ssid, rect(r.x, r.y + 4.0, r.w, 20.0), 13.0, 400, c.text);
                    ui.text(tr("Could not connect"), rect(r.x, r.y + 22.0, r.w, 16.0), 11.5, 400, c.warn);
                } else {
                    ui.text(&w.ssid, r, 13.0, 400, c.text);
                }
                if st.wifi_ask.as_deref() == Some(&w.ssid) {
                    let mut f = a.cut_top(46.0).inset(0.0, 4.0);
                    ui.button(f.cut_right(90.0), None, tr("Connect"), Kind::Primary, Act::Submit(Field::WifiPassword));
                    f.cut_right(8.0);
                    ui.field(f, Field::WifiPassword, tr("Password"), Some(g::KEY), 13.0);
                }
            }
        }
        Quick::Bluetooth => {
            for d in &st.net.devices {
                let mut r = a.cut_top(48.0).inset(12.0, 2.0);
                ui.p.icon(g::BLUETOOTH, r.cut_left(20.0), 15.0, if d.connected { c.accent } else { c.dim });
                r.cut_left(12.0);
                if let Some(b) = d.battery {
                    ui.right(&smooth_core::i18n::percent(b), r.cut_right(44.0), 12.5, 600, c.dim);
                }
                ui.text(&d.name, rect(r.x, r.y + 4.0, r.w, 20.0), 13.0, 600, c.text);
                ui.text(if d.connected { tr("Connected") } else { tr("Paired") }, rect(r.x, r.y + 22.0, r.w, 16.0), 11.5, 400, c.dim);
            }
        }
        Quick::Sound => {
            ui.text(tr("Listen on"), a.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
            for d in &st.sound.devices {
                let r = a.cut_top(44.0).inset(0.0, 2.0);
                choice(ui, r, &d.name, d.id == st.sound.device, Act::Output(d.id.clone()));
            }
            if !st.sound.mic_devices.is_empty() {
                a.cut_top(8.0);
                ui.text(tr("Speak into"), a.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
                for d in st.sound.mic_devices.iter().take(3) {
                    let r = a.cut_top(44.0).inset(0.0, 2.0);
                    choice(ui, r, &d.name, d.id == st.sound.mic_device, Act::MicDevice(d.id.clone()));
                }
            }
            a.cut_top(12.0);
            ui.text(tr("Apps"), a.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
            a.cut_top(4.0);
            sessions(ui, a.cut_top(session_height(st)));
            a.cut_top(6.0);
            ui.button(a.cut_top(38.0), Some(g::SETTINGS), tr("Sound settings"), Kind::Normal, Act::Url("ms-settings:sound".into()));
        }
        Quick::Main if st.mixer => sessions(ui, a),
        _ => {}
    }
}

fn session_height(st: &State) -> f32 {
    st.sound.sessions.len().max(1) as f32 * 56.0
}

fn sessions(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    if st.sound.sessions.is_empty() {
        ui.text(tr("Nothing is playing"), a.cut_top(40.0).inset(4.0, 0.0), 13.0, 400, c.faint);
    }
    for s in &st.sound.sessions {
        let mut r = a.cut_top(56.0).inset(4.0, 2.0);
        let name = if s.exe.is_empty() { tr("System sounds").to_string() } else { st.app_name(&s.exe) };
        let i = r.cut_left(32.0).center(30.0, 30.0);
        if s.exe.is_empty() {
            ui.p.icon(g::SPEAKER, i, 18.0, c.dim);
        } else {
            ui.picture(&IconRef::App(s.exe.clone()), i);
        }
        ui.spot(i, &format!("{} {name}", if s.muted { tr("Unmute") } else { tr("Mute") }), 9.0, Act::MuteApp(s.exe.clone(), !s.muted)).role = Role::Toggle(s.muted);
        r.cut_left(12.0);
        let mut top = r.cut_top(24.0);
        ui.right(&if s.muted { tr("Muted").to_string() } else { percent(s.volume) }, top.cut_right(64.0), 11.5, 400, c.dim);
        ui.text(&name, top, 12.5, 600, c.text);
        let line = r.cut_top(18.0);
        let v = if s.muted { 0.0 } else { s.volume };
        let b = rect(line.x, line.cy() - 3.0, line.w, 6.0);
        ui.p.fill(b, 3.0, c.track);
        ui.p.fill(rect(b.x, b.y, (b.w * v).max(6.0), 6.0), 3.0, c.accent);
        ui.p.circle(b.x + 6.0 + (b.w - 12.0) * v, b.cy(), 7.0, c.accent.mix(c.text, 0.35));
        let s = ui.spot(line, &name, 0.0, Act::Slide(Slide::App(s.exe.clone())));
        s.role = Role::Slider;
        s.glow = None;
        s.value = v;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixer_keeps_volume_and_tray_in_place() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        let ctx = Ctx { apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
        let closed = size(&st, ctx, Quick::Main);
        st.mixer = true;
        assert_eq!(size(&st, ctx, Quick::Main), closed);
        assert_eq!(session_height(&st), 56.0);
        st.sound.sessions = vec![smooth_platform::audio::Session { exe: String::new(), volume: 0.5, muted: false, playing: true }; 10];
        assert_eq!(size(&st, ctx, Quick::Main), closed);
        assert_eq!(session_height(&st), 560.0);
    }
}
