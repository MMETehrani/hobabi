//! Hobabi Look studio & unified ThemeTokens for all panels.
use crate::state::*;
use crate::ui::*;
use smooth_core::color::{rgb, Color, Palette};
use smooth_core::config::{LookPanel, PanelStyle, Theme};
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use std::rc::Rc;

pub const H: f32 = 640.0;

/// Unified visual tokens derived from a `PanelStyle`, shared across Quick Settings, Home, Tools, and other panels.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub struct ThemeTokens {
    pub style: PanelStyle,
    pub card: Color,
    pub radius: f32,
    pub accent: Color,
    pub secondary: Color,
    pub on_accent: Color,
    pub segmented: bool,
    pub hairline: bool,
}

pub fn tokens(c: &Palette, style: PanelStyle) -> ThemeTokens {
    match style {
        PanelStyle::Onde => ThemeTokens { style, card: c.card, radius: 18.0, accent: rgb(0x38bdf8), secondary: rgb(0x4ade80), on_accent: rgb(0x0b1220), segmented: false, hairline: false },
        PanelStyle::Pebbles => ThemeTokens { style, card: c.card, radius: 22.0, accent: rgb(0x38bdf8), secondary: rgb(0x818cf8), on_accent: rgb(0x0b1220), segmented: false, hairline: false },
        PanelStyle::Graphite => ThemeTokens { style, card: c.card, radius: 14.0, accent: rgb(0xd4f258), secondary: rgb(0xd4f258), on_accent: rgb(0x14170a), segmented: true, hairline: false },
        PanelStyle::Ink => {
            ThemeTokens { style, card: if c.dark { rgb(0x131418) } else { c.card }, radius: 12.0, accent: c.accent, secondary: c.text, on_accent: c.on_accent, segmented: false, hairline: true }
        }
        PanelStyle::Glow => ThemeTokens { style, card: c.card, radius: 20.0, accent: rgb(0xa78bfa), secondary: rgb(0x38bdf8), on_accent: rgb(0x0b1220), segmented: false, hairline: false },
        PanelStyle::Poster => ThemeTokens { style, card: c.card, radius: 16.0, accent: rgb(0xfacc15), secondary: rgb(0xf8fafc), on_accent: rgb(0x111216), segmented: false, hairline: false },
        PanelStyle::Deck => ThemeTokens { style, card: c.card, radius: 18.0, accent: rgb(0xc084fc), secondary: rgb(0x4ade80), on_accent: rgb(0x0b1220), segmented: false, hairline: false },
        PanelStyle::Bento => ThemeTokens { style, card: c.card, radius: 18.0, accent: rgb(0xd4f258), secondary: rgb(0x38bdf8), on_accent: rgb(0x14170a), segmented: false, hairline: false },
    }
}

fn panel_meta(p: LookPanel) -> (char, &'static str) {
    match p {
        LookPanel::Quick => (g::SETTINGS, tr("Settings")),
        LookPanel::Home => (g::HOME, tr("Your day")),
        LookPanel::Music => (g::HEADPHONES, tr("Music")),
        LookPanel::Calendar => (g::CALENDAR, tr("Calendar")),
        LookPanel::Start => (g::APPS, tr("Start")),
        LookPanel::Notifications => (g::BELL, tr("Notifications")),
        LookPanel::Ai => (g::BOLT, tr("AI limits")),
        LookPanel::Notes => (g::EDIT, tr("Notes")),
    }
}

pub fn draw(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let panel = st.look_panel;
    let style = st.cfg.look.style_for(panel);

    // Header: < Look
    let mut head = a.cut_top(34.0);
    ui.stagger(head, 0);
    a.cut_top(10.0);
    ui.icon_button(head.cut_left(32.0).center(30.0, 30.0), g::LEFT, tr("Back"), Act::Open(What::Quick(Quick::Main)));
    head.cut_left(6.0);
    ui.text(tr("Look"), head, 17.0, 700, c.text);

    // Panel picker grid (2 rows x 4 cols)
    let grid_card = a.cut_top(118.0);
    ui.stagger(grid_card, 1);
    ui.p.fill(grid_card, 18.0, c.card);
    let mut g_in = grid_card.inset(8.0, 8.0);
    for row_panels in LookPanel::ALL.chunks(4) {
        let cols = g_in.cut_top(48.0).columns(4, 6.0);
        for (&p, r) in row_panels.iter().zip(cols) {
            let active = p == panel;
            let (glyph, label) = panel_meta(p);
            if active {
                ui.p.fill(r, 13.0, c.raised);
            }
            ui.p.icon(glyph, rect(r.x, r.y + 6.0, r.w, 19.0), 15.0, if active { c.text } else { c.dim });
            ui.center(label, rect(r.x + 2.0, r.bottom() - 18.0, r.w - 4.0, 14.0), 10.2, if active { 600 } else { 400 }, if active { c.text } else { c.dim });
            ui.spot(r, label, 13.0, Act::LookSelectPanel(p)).role = Role::Radio(active);
        }
        g_in.cut_top(6.0);
    }

    a.cut_top(10.0);

    // Carousel showcase card with peeking prev/next neighbor cards
    let card = a.cut_top(292.0);
    ui.stagger(card, 2);
    ui.p.fill(card, 20.0, c.card);
    let mut inner = card.inset(10.0, 12.0);

    let stage = inner.cut_top(200.0);
    // Subtle peeking side previews (clipped to stage width)
    let peek_l = rect(stage.x - 102.0, stage.y + 18.0, 130.0, 162.0);
    let peek_r = rect(stage.right() - 28.0, stage.y + 18.0, 130.0, 162.0);
    ui.p.clip(stage);
    let bg = if c.dark { rgb(0x121318).alpha(0.55) } else { rgb(0xe5e7ee).alpha(0.6) };
    ui.p.fill(peek_l, 14.0, bg);
    ui.p.fill(peek_r, 14.0, bg);
    ui.p.unclip();

    let preview = stage.center(172.0, 196.0);
    draw_mini_preview(ui, preview, style);

    let left_btn = rect(stage.x + 4.0, stage.cy() - 17.0, 34.0, 34.0);
    let right_btn = rect(stage.right() - 38.0, stage.cy() - 17.0, 34.0, 34.0);
    ui.p.circle(left_btn.cx(), left_btn.cy(), 17.0, c.raised);
    ui.p.icon(g::LEFT, left_btn, 13.0, c.text);
    ui.spot(left_btn, tr("Previous"), 17.0, Act::LookApplyStyle(style.prev(), false));

    ui.p.circle(right_btn.cx(), right_btn.cy(), 17.0, c.raised);
    ui.p.icon(g::RIGHT, right_btn, 13.0, c.text);
    ui.spot(right_btn, tr("Next"), 17.0, Act::LookApplyStyle(style.next(), false));

    inner.cut_top(8.0);
    ui.center(style.name(), inner.cut_top(22.0), 16.0, 700, c.text);
    ui.center(tr(style.tagline()), inner.cut_top(17.0), 11.5, 400, c.dim);
    inner.cut_top(8.0);

    // Indicator dots
    let dots_row = inner.cut_top(12.0);
    let total_w = PanelStyle::ALL.len() as f32 * 13.0 + 13.0;
    let mut dx = dots_row.cx() - total_w * 0.5;
    for s in PanelStyle::ALL {
        let on = s == style;
        let w = if on { 20.0 } else { 7.0 };
        let r = rect(dx, dots_row.cy() - 3.0, w, 6.0);
        ui.p.fill(r, 3.0, if on { c.text } else { c.faint.alpha(0.55) });
        ui.spot(r.inset(-3.0, -4.0), s.name(), 6.0, Act::LookApplyStyle(s, false)).role = Role::Radio(on);
        dx += w + 6.0;
    }

    a.cut_top(10.0);

    // Use "<Style>" everywhere button
    let cta = a.cut_top(52.0);
    ui.stagger(cta, 3);
    ui.p.fill(cta, 16.0, c.card);
    let mut ca = cta.inset(14.0, 0.0);
    ui.p.icon(g::COPY, ca.cut_left(24.0), 15.0, c.dim);
    ca.cut_left(8.0);
    ui.p.icon(g::RIGHT, ca.cut_right(16.0), 11.0, c.dim);
    let use_title = format!("Use \"{}\" everywhere", style.name());
    ui.text(&use_title, rect(ca.x, ca.cy() - 16.0, ca.w, 18.0), 13.0, 600, c.text);
    ui.text(tr("Every panel at once"), rect(ca.x, ca.cy() + 2.0, ca.w, 15.0), 11.0, 400, c.dim);
    ui.spot(cta, &use_title, 16.0, Act::LookApplyStyle(style, true));

    a.cut_top(10.0);

    // Color & Theme section right inside Look (matching Refract!)
    let color_card = a.cut_top(92.0);
    ui.stagger(color_card, 4);
    ui.p.fill(color_card, 16.0, c.card);
    let mut ci = color_card.inset(12.0, 10.0);
    let mut ch = ci.cut_top(22.0);
    ui.text(tr("Color"), ch.cut_left(80.0), 12.5, 600, c.text);
    let mode_items = [
        (tr("Dark").to_string(), st.cfg.look.theme == Theme::Dark, Act::Set(Rc::new(|c| c.look.theme = Theme::Dark))),
        (tr("Light").to_string(), st.cfg.look.theme == Theme::Light, Act::Set(Rc::new(|c| c.look.theme = Theme::Light))),
        (tr("Auto").to_string(), st.cfg.look.theme == Theme::Auto, Act::Set(Rc::new(|c| c.look.theme = Theme::Auto))),
    ];
    ui.segments(ch.cut_right(168.0), &mode_items);
    ci.cut_top(10.0);

    let cur = st.cfg.look.accent.clone();
    let choices = ["", "windows", "#38bdf8", "#a78bfa", "#f472b6", "#fb7185", "#fb923c", "#facc15", "#4ade80", "#d4f258"];
    let slots = ci.cut_top(30.0).columns(choices.len(), 4.0);
    for (hex, slot) in choices.into_iter().zip(slots) {
        let r = slot.center(24.0, 24.0);
        let col = match hex {
            "" => st.accent,
            "windows" => st.look.accent.map(|a| smooth_core::color::readable(rgb(a))).unwrap_or(st.accent),
            h => Color::parse(h).unwrap_or(st.accent),
        };
        ui.p.circle(r.cx(), r.cy(), 9.5, col);
        if hex == "" {
            ui.center("A", r, 9.5, 700, rgb(0x101014));
        } else if hex == "windows" {
            ui.center("W", r, 9.5, 700, rgb(0x101014));
        }
        if hex == cur {
            ui.p.ring(r.cx(), r.cy(), 12.0, 1.8, 1.0, c.text, c.text);
        }
        let v = hex.to_string();
        ui.spot(r.inset(-2.0, -2.0), if hex.is_empty() { tr("Automatic") } else { hex }, 12.0, Act::Set(Rc::new(move |c| c.look.accent = v.clone()))).role = Role::Radio(hex == cur);
    }
}

/// Rich miniature preview with real icons, labels, and signature elements for each of the 6 styles.
fn draw_mini_preview(ui: &mut Ui, r: Rect, style: PanelStyle) {
    let c = ui.c;
    let bg = if c.dark { rgb(0x0f1014) } else { rgb(0xf4f5f8) };
    let tile = if c.dark { rgb(0x1c1e26) } else { rgb(0xe5e7ee) };
    let text = if c.dark { rgb(0xf4f4f6) } else { rgb(0x14151a) };
    let dim = if c.dark { rgb(0x8e929f) } else { rgb(0x636775) };
    ui.p.fill(r, 16.0, bg);
    ui.p.stroke(r, 16.0, 1.0, c.track);
    let mut a = r.inset(9.0, 8.0);

    match style {
        PanelStyle::Onde => {
            let mut h = a.cut_top(13.0);
            ui.text("84%", h.cut_left(34.0), 9.5, 700, text);
            ui.p.fill(h.cut_right(14.0).center(13.0, 6.5), 2.0, text);
            a.cut_top(4.0);
            for (gl, lbl, sub) in [(g::WIFI[4], "Wi-Fi", "Studio"), (g::BLUETOOTH, "Bluetooth", "78%")] {
                let p = a.cut_top(24.0);
                ui.p.fill(p, 9.0, tile);
                ui.p.circle(p.x + 12.0, p.cy(), 7.5, rgb(0x38bdf8));
                ui.p.icon(gl, rect(p.x + 5.0, p.y, 14.0, p.h), 8.0, rgb(0x0b1220));
                ui.text(lbl, rect(p.x + 24.0, p.y + 2.0, p.w - 30.0, 10.0), 7.8, 600, text);
                ui.text(sub, rect(p.x + 24.0, p.y + 12.0, p.w - 30.0, 9.0), 6.8, 400, dim);
                a.cut_top(4.0);
            }
            let mini_icons = [[g::NIGHT, g::FOCUS, g::BRUSH, g::PICTURE], [g::CAST, g::PICKER, g::HEADPHONES, g::ACCESS]];
            for row_ic in mini_icons {
                let row = a.cut_top(23.0).columns(4, 4.0);
                for (b, gl) in row.into_iter().zip(row_ic) {
                    ui.p.fill(b, 7.0, tile);
                    ui.p.icon(gl, b, 9.0, dim);
                }
                a.cut_top(4.0);
            }
            a.cut_top(2.0);
            for (gl, frac, val) in [(g::VOLUME[3], 0.62, "62"), (g::SUN, 0.70, "70")] {
                let s = a.cut_top(18.0);
                ui.p.fill(s, 7.0, tile);
                ui.p.fill(rect(s.x, s.y, s.w * frac, s.h), 7.0, text);
                ui.p.icon(gl, rect(s.x + 3.0, s.y, 12.0, s.h), 8.0, bg);
                ui.text(val, rect(s.right() - 20.0, s.y, 16.0, s.h), 7.5, 700, dim);
                a.cut_top(4.0);
            }
        }
        PanelStyle::Pebbles => {
            let top = a.cut_top(46.0).columns(2, 6.0);
            ui.p.fill(top[0], 13.0, rgb(0x38bdf8));
            ui.p.icon(g::WIFI[4], rect(top[0].x + 7.0, top[0].y + 6.0, 14.0, 14.0), 10.0, rgb(0x0b1220));
            ui.text("Studio", rect(top[0].x + 7.0, top[0].bottom() - 16.0, top[0].w - 14.0, 12.0), 8.0, 700, rgb(0x0b1220));
            ui.p.fill(top[1], 13.0, rgb(0x818cf8));
            ui.p.icon(g::BLUETOOTH, rect(top[1].x + 7.0, top[1].y + 6.0, 14.0, 14.0), 10.0, rgb(0x0b1220));
            ui.text("78%", rect(top[1].x + 7.0, top[1].bottom() - 16.0, top[1].w - 14.0, 12.0), 8.0, 700, rgb(0x0b1220));
            a.cut_top(6.0);
            let mid = a.cut_top(74.0).columns(2, 6.0);
            let sl = mid[0].columns(2, 5.0);
            for (b, gl, frac) in [(sl[0], g::VOLUME[3], 0.62), (sl[1], g::SUN, 0.70)] {
                ui.p.fill(b, 12.0, tile);
                let fh = b.h * frac;
                ui.p.fill(rect(b.x, b.bottom() - fh, b.w, fh), 12.0, text);
                ui.p.icon(gl, rect(b.x, b.bottom() - 18.0, b.w, 14.0), 9.0, bg);
            }
            let mut right = mid[1];
            let ic = [[g::NIGHT, g::BELL], [g::PICTURE, g::LOCK]];
            for row_ic in ic {
                let cs = right.cut_top(34.0).columns(2, 5.0);
                for (b, gl) in cs.into_iter().zip(row_ic) {
                    ui.p.circle(b.cx(), b.cy(), 15.0, tile);
                    ui.p.icon(gl, b, 10.0, text);
                }
                right.cut_top(6.0);
            }
            a.cut_top(6.0);
            let bot = a.cut_top(34.0).columns(4, 5.0);
            let bot_ic = [g::HEADPHONES, g::SPEED, g::BRUSH, g::SETTINGS];
            for (idx, (b, gl)) in bot.into_iter().zip(bot_ic).enumerate() {
                ui.p.circle(b.cx(), b.cy(), 15.0, if idx == 1 { rgb(0x4ade80) } else { tile });
                if idx == 1 {
                    ui.center("84", b, 9.5, 700, rgb(0x0b1220));
                } else {
                    ui.p.icon(gl, b, 10.0, text);
                }
            }
        }
        PanelStyle::Graphite => {
            let lime = rgb(0xd4f258);
            let top = a.cut_top(36.0).columns(2, 5.0);
            for (b, gl, lbl) in [(top[0], g::WIFI[4], "Studio"), (top[1], g::BLUETOOTH, "78%")] {
                ui.p.fill(b, 10.0, lime);
                ui.p.icon(gl, rect(b.x + 6.0, b.y + 4.0, 12.0, 12.0), 9.0, rgb(0x14170a));
                ui.text(lbl, rect(b.x + 6.0, b.bottom() - 14.0, b.w - 12.0, 11.0), 8.0, 700, rgb(0x14170a));
            }
            a.cut_top(7.0);
            for (lbl, fill_n, val) in [("Sound", 11, "62"), ("Display", 13, "70")] {
                let box_r = a.cut_top(34.0);
                ui.p.fill(box_r, 9.0, tile);
                let mut bi = box_r.inset(6.0, 5.0);
                let mut bh = bi.cut_top(10.0);
                ui.text(lbl, bh.cut_left(60.0), 7.5, 600, dim);
                ui.text(val, bh.cut_right(18.0), 7.5, 700, lime);
                bi.cut_top(3.0);
                for (i, bar) in bi.columns(18, 2.0).into_iter().enumerate() {
                    ui.p.fill(bar, 1.5, if i < fill_n { lime } else { dim.alpha(0.28) });
                }
                a.cut_top(5.0);
            }
            let mini_icons = [[g::NIGHT, g::FOCUS, g::PICTURE, g::LOCK], [g::HEADPHONES, g::SPEED, g::BRUSH, g::SETTINGS]];
            for row_ic in mini_icons {
                let row = a.cut_top(22.0).columns(4, 4.0);
                for (b, gl) in row.into_iter().zip(row_ic) {
                    ui.p.fill(b, 6.0, tile);
                    ui.p.icon(gl, b, 9.0, dim);
                }
                a.cut_top(4.0);
            }
        }
        PanelStyle::Ink => {
            ui.text("84%", a.cut_top(32.0), 22.0, 300, text);
            a.cut_top(4.0);
            for (k, v, col) in [("Wi-Fi", "Studio", rgb(0x38bdf8)), ("Bluetooth", "78%", rgb(0x38bdf8)), ("Night", "Off", dim), ("Focus", "Off", dim)] {
                let mut row = a.cut_top(16.0);
                ui.text(k, row.cut_left(68.0), 8.2, 500, text);
                ui.text(v, row, 8.2, 400, col);
                a.cut_top(2.0);
            }
            a.cut_top(10.0);
            for (gl, frac, val) in [(g::VOLUME[3], 0.62, "62"), (g::SUN, 0.70, "70")] {
                let mut s = a.cut_top(15.0);
                ui.p.icon(gl, s.cut_left(14.0), 8.5, dim);
                ui.text(val, s.cut_right(16.0), 7.5, 600, text);
                let line = rect(s.x + 2.0, s.cy() - 1.5, s.w - 4.0, 3.0);
                ui.p.fill(line, 1.5, tile);
                ui.p.fill(rect(line.x, line.y, line.w * frac, line.h), 1.5, text);
                a.cut_top(5.0);
            }
        }
        PanelStyle::Glow => {
            let accent = rgb(0xa78bfa);
            let dials = a.cut_top(64.0).columns(2, 6.0);
            for (b, frac, val, gl) in [(dials[0], 0.62, "62", g::VOLUME[3]), (dials[1], 0.70, "70", g::SUN)] {
                ui.p.fill(b, 12.0, tile);
                ui.p.ring(b.cx(), b.cy() - 3.0, 20.0, 3.5, frac, accent, dim.alpha(0.25));
                ui.center(val, rect(b.x, b.cy() - 12.0, b.w, 14.0), 10.5, 700, text);
                ui.p.icon(gl, rect(b.x, b.cy() + 1.0, b.w, 12.0), 8.0, dim);
            }
            a.cut_top(6.0);
            for (gl, lbl) in [(g::WIFI[4], "Studio"), (g::BLUETOOTH, "Headphones")] {
                let p = a.cut_top(22.0);
                ui.p.fill(p, 8.0, tile);
                ui.p.circle(p.x + 11.0, p.cy(), 6.5, accent);
                ui.p.icon(gl, rect(p.x + 5.0, p.y, 12.0, p.h), 7.5, rgb(0x0b1220));
                ui.text(lbl, rect(p.x + 22.0, p.y, p.w - 26.0, p.h), 8.2, 600, text);
                a.cut_top(4.0);
            }
            let mini_icons = [[g::NIGHT, g::FOCUS, g::PICTURE, g::LOCK], [g::HEADPHONES, g::SPEED, g::BRUSH, g::SETTINGS]];
            for row_ic in mini_icons {
                let row = a.cut_top(22.0).columns(4, 4.0);
                for (b, gl) in row.into_iter().zip(row_ic) {
                    ui.p.fill(b, 7.0, tile);
                    ui.p.icon(gl, b, 9.0, dim);
                }
                a.cut_top(4.0);
            }
        }
        PanelStyle::Deck => {
            let mut left = a.cut_left(44.0);
            a.cut_left(6.0);
            let sl = left.cut_top(142.0).columns(2, 4.0);
            for (b, gl, frac) in [(sl[0], g::VOLUME[3], 0.62), (sl[1], g::SUN, 0.80)] {
                ui.p.fill(b, 9.0, tile);
                let fh = b.h * frac;
                ui.p.fill(rect(b.x, b.bottom() - fh, b.w, fh), 9.0, text);
                ui.p.icon(gl, rect(b.x, b.bottom() - 16.0, b.w, 12.0), 8.0, bg);
            }
            let mut h = a.cut_top(13.0);
            ui.text("82%", h.cut_left(30.0), 9.0, 700, text);
            a.cut_top(4.0);
            let top = a.cut_top(26.0).columns(2, 4.0);
            for (b, gl) in [(top[0], g::WIFI[4]), (top[1], g::BLUETOOTH)] {
                ui.p.fill(b, 8.0, tile);
                ui.p.circle(b.x + 11.0, b.cy(), 6.5, rgb(0x38bdf8));
                ui.p.icon(gl, rect(b.x + 5.0, b.y, 12.0, b.h), 7.5, rgb(0x0b1220));
            }
            a.cut_top(5.0);
            let grid_ic = [[g::GLOBE, g::LEAF, g::NIGHT, g::FOCUS], [g::WIFI[4], g::SHIELD, g::SCREEN, g::CAST], [g::PICTURE, g::CAMERA, g::BRUSH, g::ACCESS]];
            for (ri, row_ic) in grid_ic.into_iter().enumerate() {
                let row = a.cut_top(28.0).columns(4, 3.0);
                for (ci, (b, gl)) in row.into_iter().zip(row_ic).enumerate() {
                    let fill_c = match (ri, ci) {
                        (0, 2) => rgb(0xc084fc),
                        (1, 1) => rgb(0x4ade80),
                        _ => tile,
                    };
                    let fg = if fill_c == tile { dim } else { rgb(0x0b1220) };
                    ui.p.fill(b, 7.0, fill_c);
                    ui.p.icon(gl, b, 9.0, fg);
                }
                a.cut_top(4.0);
            }
        }
        PanelStyle::Bento => {
            let lime = rgb(0xd4f258);
            let ink = rgb(0x14170a);
            let mut h = a.cut_top(13.0);
            ui.text("82%", h.cut_left(30.0), 9.0, 700, text);
            a.cut_top(4.0);
            let top = a.cut_top(62.0).columns(2, 5.0);
            ui.p.fill(top[0], 12.0, lime);
            ui.p.icon(g::WIFI[4], rect(top[0].x + 6.0, top[0].y + 6.0, 14.0, 14.0), 10.0, ink);
            ui.text("Studio", rect(top[0].x + 7.0, top[0].bottom() - 16.0, top[0].w - 14.0, 12.0), 8.5, 700, ink);
            let mut rcol = top[1];
            let bt_r = rcol.cut_top(28.0);
            ui.p.fill(bt_r, 9.0, tile);
            ui.p.circle(bt_r.x + 12.0, bt_r.cy(), 7.0, lime);
            ui.p.icon(g::BLUETOOTH, rect(bt_r.x + 5.0, bt_r.y, 14.0, bt_r.h), 8.0, ink);
            rcol.cut_top(5.0);
            ui.p.fill(rcol, 9.0, lime);
            ui.text("Night", rect(rcol.x + 7.0, rcol.cy() - 5.0, rcol.w - 14.0, 12.0), 8.0, 700, ink);
            a.cut_top(5.0);
            let mid = a.cut_top(26.0).columns(2, 5.0);
            ui.p.fill(mid[0], 9.0, lime);
            ui.text("VPN", rect(mid[0].x + 7.0, mid[0].cy() - 5.0, mid[0].w - 14.0, 12.0), 8.0, 700, ink);
            let pair = mid[1].columns(2, 4.0);
            ui.p.fill(pair[0], 7.0, tile);
            ui.p.fill(pair[1], 7.0, tile);
            a.cut_top(5.0);
            let row = a.cut_top(22.0).columns(4, 4.0);
            for (b, gl) in row.into_iter().zip([g::FOCUS, g::SCREEN, g::PICTURE, g::ACCESS]) {
                ui.p.fill(b, 7.0, tile);
                ui.p.icon(gl, b, 9.0, dim);
            }
            a.cut_top(6.0);
            let s = a.cut_top(16.0);
            ui.p.fill(s, 7.0, tile);
            ui.p.fill(rect(s.x, s.y, s.w * 0.65, s.h), 7.0, text);
        }
        PanelStyle::Poster => {
            let yellow = rgb(0xfacc15);
            for (lbl, val, bg_col, frac, gl) in [("Volume", "62", yellow, 0.62, g::VOLUME[3]), ("Brightness", "70", text, 0.70, g::SUN)] {
                let b = a.cut_top(38.0);
                ui.p.fill(b, 10.0, tile);
                ui.p.fill(rect(b.x, b.y, b.w * frac, b.h), 10.0, bg_col);
                ui.text(lbl, rect(b.x + 7.0, b.y + 4.0, b.w - 14.0, 10.0), 7.2, 600, rgb(0x111216));
                ui.text(val, rect(b.x + 7.0, b.y + 13.0, b.w - 14.0, 20.0), 14.0, 800, rgb(0x111216));
                ui.p.icon(gl, rect(b.right() - 18.0, b.y + 5.0, 12.0, 12.0), 8.5, dim);
                a.cut_top(5.0);
            }
            let p = a.cut_top(22.0);
            ui.p.fill(p, 8.0, tile);
            ui.p.circle(p.x + 11.0, p.cy(), 6.5, yellow);
            ui.p.icon(g::WIFI[4], rect(p.x + 5.0, p.y, 12.0, p.h), 7.5, rgb(0x111216));
            ui.text("Studio", rect(p.x + 22.0, p.y, p.w - 26.0, p.h), 8.2, 600, text);
            a.cut_top(5.0);
            let mini_icons = [[g::NIGHT, g::FOCUS, g::PICTURE, g::LOCK], [g::HEADPHONES, g::SPEED, g::BRUSH, g::SETTINGS]];
            for row_ic in mini_icons {
                let row = a.cut_top(22.0).columns(4, 4.0);
                for (b, gl) in row.into_iter().zip(row_ic) {
                    ui.p.fill(b, 7.0, tile);
                    ui.p.icon(gl, b, 9.0, dim);
                }
                a.cut_top(4.0);
            }
        }
    }
}
