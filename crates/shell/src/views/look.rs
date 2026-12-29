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

    let preview = stage.center(176.0, 196.0);
    draw_mini_preview(ui, preview, panel, style);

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

/// Rich miniature preview tailored to BOTH the selected panel (`LookPanel`) and style (`PanelStyle`).
fn draw_mini_preview(ui: &mut Ui, r: Rect, panel: LookPanel, style: PanelStyle) {
    let c = ui.c;
    let tok = tokens(&c, style);
    let bg = if c.dark { rgb(0x0f1014) } else { rgb(0xf4f5f8) };
    let tile = if c.dark { rgb(0x1c1e26) } else { rgb(0xe5e7ee) };
    let text = if c.dark { rgb(0xf4f4f6) } else { rgb(0x14151a) };
    let dim = if c.dark { rgb(0x8e929f) } else { rgb(0x636775) };
    ui.p.fill(r, 16.0, bg);
    ui.p.stroke(r, 16.0, 1.0, c.track);

    match panel {
        LookPanel::Quick => draw_mini_quick(ui, r.inset(9.0, 8.0), style, bg, tile, text, dim),
        LookPanel::Music => draw_mini_music(ui, r, style, tile, text, dim),
        LookPanel::Calendar => draw_mini_calendar(ui, r.inset(9.0, 8.0), style, tile, text, dim, tok.accent),
        LookPanel::Start => draw_mini_start(ui, r.inset(9.0, 8.0), style, tile, text, dim, tok.accent),
        LookPanel::Ai => draw_mini_ai(ui, r.inset(9.0, 9.0), style, tile, text, dim, tok.accent),
        LookPanel::Home => draw_mini_home(ui, r.inset(9.0, 8.0), style, tile, text, dim, tok),
        LookPanel::Notifications => draw_mini_notifs(ui, r.inset(9.0, 8.0), tile, text, dim, tok),
        LookPanel::Notes => draw_mini_notes(ui, r.inset(9.0, 8.0), tile, text, dim, tok),
    }
}

fn draw_mini_music(ui: &mut Ui, r: Rect, style: PanelStyle, tile: Color, text: Color, dim: Color) {
    let coral = rgb(0xff7a3c);
    let lime = rgb(0xd4f258);
    let ink = rgb(0x111216);
    match style {
        PanelStyle::Poster => {
            ui.p.fill(r, 16.0, coral);
            let mut a = r.inset(11.0, 10.0);
            ui.text("Night Drive", a.cut_top(22.0), 14.5, 800, ink);
            ui.text("Nadia Sol", a.cut_top(13.0), 8.5, 500, ink.alpha(0.75));
            a.cut_top(18.0);
            let mut mid = a.cut_top(76.0);
            let mut left = mid.cut_left(68.0);
            let play = left.cut_top(44.0).center(42.0, 42.0);
            ui.p.circle(play.cx(), play.cy(), 21.0, ink);
            ui.p.icon(g::PAUSE, play, 15.0, rgb(0xffffff));
            left.cut_top(6.0);
            let sm = left.cut_top(22.0).columns(2, 6.0);
            for (b, gl) in [(sm[0], g::PREV), (sm[1], g::NEXT)] {
                ui.p.circle(b.cx(), b.cy(), 10.5, ink.alpha(0.16));
                ui.p.icon(gl, b, 8.5, ink);
            }
            mid.cut_left(8.0);
            let cov = rect(mid.x, mid.y + 4.0, mid.w + 11.0, 68.0);
            ui.p.fill_gradient(cov, 12.0, &[(0.0, rgb(0x3a243b)), (1.0, rgb(0x9a4c2a))], false);
            a.cut_top(12.0);
            let bar = a.cut_top(4.0);
            ui.p.fill(bar, 2.0, ink.alpha(0.25));
            ui.p.fill(rect(bar.x, bar.y, bar.w * 0.48, bar.h), 2.0, ink);
        }
        PanelStyle::Ink => {
            let mut a = r.inset(11.0, 12.0);
            ui.text("Night Drive", a.cut_top(22.0), 15.0, 800, text);
            ui.text("Nadia Sol", a.cut_top(14.0), 8.5, 400, dim);
            a.cut_top(18.0);
            let wave = a.cut_top(46.0);
            let heights = [0.3, 0.55, 0.85, 0.6, 0.95, 0.7, 0.45, 0.8, 0.9, 0.5, 0.65, 0.4, 0.75, 0.9, 0.6, 0.35, 0.7, 0.85, 0.5, 0.4];
            let step = wave.w / heights.len() as f32;
            for (i, h) in heights.into_iter().enumerate() {
                let bh = (wave.h * h).max(4.0);
                let col = if i < 9 { coral } else { dim.alpha(0.45) };
                ui.p.fill(rect(wave.x + i as f32 * step + 1.5, wave.cy() - bh * 0.5, (step - 3.0).max(2.0), bh), 1.5, col);
            }
            a.cut_top(14.0);
            let ctrl = a.cut_top(28.0).columns(3, 6.0);
            ui.p.icon(g::PREV, ctrl[0], 12.0, text);
            ui.p.icon(g::PAUSE, ctrl[1], 16.0, text);
            ui.p.icon(g::NEXT, ctrl[2], 12.0, text);
        }
        PanelStyle::Pebbles => {
            let mut a = r.inset(10.0, 10.0);
            let mut top = a.cut_top(52.0);
            let cov = top.cut_left(50.0).center(48.0, 48.0);
            ui.p.fill_gradient(cov, 12.0, &[(0.0, rgb(0x4a2545)), (1.0, coral)], false);
            top.cut_left(8.0);
            ui.text("Night Drive", top.cut_top(18.0), 11.5, 700, text);
            ui.text("Nadia Sol", top.cut_top(13.0), 8.5, 400, dim);
            a.cut_top(12.0);
            let mut mid = a.cut_top(42.0);
            let p_l = mid.cut_left(36.0).center(34.0, 34.0);
            let p_r = mid.cut_right(36.0).center(34.0, 34.0);
            ui.p.circle(p_l.cx(), p_l.cy(), 17.0, tile);
            ui.p.icon(g::PREV, p_l, 11.0, text);
            ui.p.circle(p_r.cx(), p_r.cy(), 17.0, tile);
            ui.p.icon(g::NEXT, p_r, 11.0, text);
            let pill = mid.inset(6.0, 2.0);
            ui.p.fill(pill, 19.0, coral);
            ui.p.icon(g::PAUSE, pill, 14.0, ink);
            a.cut_top(14.0);
            let bar = a.cut_top(5.0);
            ui.p.fill(bar, 2.5, tile);
            ui.p.fill(rect(bar.x, bar.y, bar.w * 0.45, bar.h), 2.5, coral);
        }
        PanelStyle::Deck | PanelStyle::Bento | PanelStyle::Graphite => {
            ui.p.fill(r, 16.0, rgb(0x281b15));
            let mut a = r.inset(10.0, 16.0);
            let disc_area = a.cut_top(86.0);
            let lp_cx = disc_area.cx() + 18.0;
            let lp_cy = disc_area.cy();
            ui.p.circle(lp_cx, lp_cy, 38.0, rgb(0x0b0c10));
            ui.p.ring(lp_cx, lp_cy, 30.0, 0.8, 1.0, rgb(0xffffff).alpha(0.10), rgb(0xffffff).alpha(0.10));
            ui.p.circle(lp_cx, lp_cy, 13.0, coral);
            let sleeve = rect(disc_area.x + 6.0, disc_area.y + 4.0, 74.0, 74.0);
            ui.p.fill_gradient(sleeve, 10.0, &[(0.0, rgb(0x9a623c)), (1.0, rgb(0x524833))], false);
            a.cut_top(12.0);
            ui.center("Golden Hour", a.cut_top(16.0), 11.0, 700, text);
            a.cut_top(8.0);
            let play = a.cut_top(30.0).center(28.0, 28.0);
            ui.p.circle(play.cx(), play.cy(), 14.0, lime);
            ui.p.icon(g::PAUSE, play, 11.0, ink);
        }
        PanelStyle::Onde | PanelStyle::Glow => {
            let mut a = r.inset(10.0, 10.0);
            let cov = a.cut_top(92.0);
            ui.p.fill_gradient(cov, 12.0, &[(0.0, rgb(0x2d4b73)), (1.0, rgb(0x6d3b63))], false);
            ui.text("Night Drive", rect(cov.x + 8.0, cov.bottom() - 26.0, cov.w - 16.0, 14.0), 10.5, 700, rgb(0xffffff));
            ui.text("The Quiet Hours", rect(cov.x + 8.0, cov.bottom() - 13.0, cov.w - 16.0, 10.0), 7.5, 400, rgb(0xffffff).alpha(0.75));
            a.cut_top(10.0);
            let bar = a.cut_top(4.0);
            ui.p.fill(bar, 2.0, tile);
            ui.p.fill(rect(bar.x, bar.y, bar.w * 0.55, bar.h), 2.0, rgb(0x38bdf8));
            a.cut_top(12.0);
            let ctrl = a.cut_top(30.0).columns(3, 6.0);
            ui.p.icon(g::PREV, ctrl[0], 11.0, text);
            let pc = ctrl[1].center(28.0, 28.0);
            ui.p.circle(pc.cx(), pc.cy(), 14.0, text);
            ui.p.icon(g::PAUSE, pc, 11.0, ink);
            ui.p.icon(g::NEXT, ctrl[2], 11.0, text);
        }
    }
}

fn draw_mini_calendar(ui: &mut Ui, mut a: Rect, style: PanelStyle, tile: Color, text: Color, dim: Color, accent: Color) {
    let red = rgb(0xef4444);
    match style {
        PanelStyle::Pebbles | PanelStyle::Poster | PanelStyle::Bento => {
            ui.text("Wed 23", a.cut_top(14.0), 9.5, 700, text);
            a.cut_top(6.0);
            let cards = [(rgb(0x4c2838), rgb(0xf472b6), "Films"), (rgb(0x193c2d), rgb(0x4ade80), "Review"), (rgb(0x433519), rgb(0xfacc15), "Call"), (rgb(0x1b3346), rgb(0x38bdf8), "Dentist")];
            for row in cards.chunks(2) {
                let cols = a.cut_top(44.0).columns(2, 5.0);
                for (r, &(bg, bar, lbl)) in cols.into_iter().zip(row) {
                    ui.p.fill(r, 9.0, bg);
                    ui.p.fill(rect(r.x + 7.0, r.y + 7.0, 14.0, 2.8), 1.4, bar);
                    ui.text(lbl, rect(r.x + 7.0, r.bottom() - 18.0, r.w - 14.0, 12.0), 8.2, 700, text);
                }
                a.cut_top(5.0);
            }
            a.cut_top(6.0);
            let td = a.cut_top(38.0);
            ui.p.fill(td, 9.0, tile);
            ui.text("To do", rect(td.x + 8.0, td.y + 6.0, td.w - 16.0, 10.0), 7.5, 600, dim);
            ui.text("Send invoice", rect(td.x + 8.0, td.y + 18.0, td.w - 16.0, 12.0), 8.2, 500, text);
        }
        PanelStyle::Graphite | PanelStyle::Deck | PanelStyle::Glow => {
            ui.text("Dec 21 – 27", a.cut_top(14.0), 9.5, 700, text);
            a.cut_top(5.0);
            let cols = a.cut_top(134.0).columns(5, 3.0);
            for (i, col) in cols.into_iter().enumerate() {
                if i == 2 {
                    ui.p.fill(col, 8.0, tile);
                }
                ui.center(&format!("{}", 21 + i), rect(col.x, col.y + 4.0, col.w, 12.0), 8.5, 700, if i == 2 { red } else { dim });
                if i == 2 {
                    ui.p.fill(rect(col.x + 2.0, col.y + 26.0, col.w - 4.0, 16.0), 4.0, rgb(0x38bdf8).alpha(0.35));
                    ui.p.fill(rect(col.x + 2.0, col.y + 64.0, col.w - 4.0, 1.5), 0.7, red);
                    ui.p.fill(rect(col.x + 2.0, col.y + 82.0, col.w - 4.0, 16.0), 4.0, rgb(0xfacc15).alpha(0.35));
                } else if i == 0 {
                    ui.p.fill(rect(col.x + 2.0, col.y + 44.0, col.w - 4.0, 14.0), 4.0, rgb(0x4ade80).alpha(0.35));
                } else if i == 3 {
                    ui.p.fill(rect(col.x + 2.0, col.y + 96.0, col.w - 4.0, 14.0), 4.0, rgb(0xa78bfa).alpha(0.35));
                }
            }
        }
        PanelStyle::Onde | PanelStyle::Ink => {
            ui.text("Wed 23", a.cut_top(14.0), 9.5, 700, text);
            a.cut_top(6.0);
            let mut body = a.cut_top(126.0);
            let left = body.cut_left(64.0);
            ui.p.fill(left, 9.0, tile);
            for r in 0..4 {
                for cc in 0..4 {
                    let dot = rect(left.x + 9.0 + cc as f32 * 13.0, left.y + 14.0 + r as f32 * 22.0, 8.0, 8.0);
                    let on = r == 2 && cc == 1;
                    ui.p.fill(dot, 4.0, if on { text } else { dim.alpha(0.3) });
                }
            }
            body.cut_left(6.0);
            ui.p.fill(body, 9.0, tile);
            let bi = body.inset(6.0, 8.0);
            ui.p.fill(rect(bi.x, bi.y + 8.0, bi.w, 22.0), 5.0, accent.alpha(0.32));
            ui.p.fill(rect(bi.x, bi.y + 52.0, bi.w, 1.5), 0.7, red);
            ui.p.fill(rect(bi.x, bi.y + 72.0, bi.w, 22.0), 5.0, rgb(0xfacc15).alpha(0.30));
        }
    }
}

fn draw_mini_start(ui: &mut Ui, mut a: Rect, style: PanelStyle, tile: Color, text: Color, dim: Color, accent: Color) {
    match style {
        PanelStyle::Poster | PanelStyle::Pebbles | PanelStyle::Bento => {
            let hero = a.cut_top(44.0);
            ui.p.fill(hero, 10.0, rgb(0x4cc3ff));
            ui.text("21:41", rect(hero.x + 8.0, hero.y + 6.0, hero.w - 16.0, 22.0), 16.0, 800, rgb(0x0d1520));
            ui.text("Wed, Dec 23", rect(hero.x + 8.0, hero.y + 28.0, hero.w - 16.0, 10.0), 7.0, 600, rgb(0x0d1520).alpha(0.75));
            a.cut_top(6.0);
            ui.p.fill(a.cut_top(16.0), 8.0, tile);
            a.cut_top(8.0);
            for _ in 0..2 {
                let row = a.cut_top(26.0).columns(4, 6.0);
                for (i, b) in row.into_iter().enumerate() {
                    let cols = [rgb(0xfacc15), rgb(0x38bdf8), rgb(0x4ade80), rgb(0xa78bfa)];
                    ui.p.fill(b.center(20.0, 20.0), 6.0, cols[i]);
                }
                a.cut_top(6.0);
            }
        }
        PanelStyle::Ink => {
            ui.text("21:41", a.cut_top(24.0), 19.0, 300, text);
            ui.text("Wed, Dec 23", a.cut_top(12.0), 7.5, 400, dim);
            a.cut_top(8.0);
            for row in [["Files", "Clock"], ["Edge", "Mail"], ["Notes", "Music"], ["Store", "Maps"]] {
                let cols = a.cut_top(18.0).columns(2, 6.0);
                for (r, name) in cols.into_iter().zip(row) {
                    ui.p.circle(r.x + 6.0, r.cy(), 4.5, accent);
                    ui.text(name, rect(r.x + 15.0, r.y, r.w - 15.0, r.h), 8.0, 500, text);
                }
                a.cut_top(4.0);
            }
            a.cut_top(14.0);
            ui.p.fill(a.cut_top(16.0), 8.0, tile);
        }
        PanelStyle::Glow | PanelStyle::Deck => {
            let hero = a.cut_top(44.0);
            ui.p.fill_gradient(hero, 10.0, &[(0.0, rgb(0x0a1020)), (1.0, rgb(0x1e3a5f))], false);
            ui.text("21:41", rect(hero.x + 8.0, hero.y + 8.0, 62.0, 24.0), 17.0, 800, rgb(0xffffff));
            ui.text("Good evening", rect(hero.x + 70.0, hero.y + 14.0, hero.w - 76.0, 14.0), 7.5, 600, rgb(0xffffff).alpha(0.85));
            a.cut_top(6.0);
            ui.p.fill(a.cut_top(16.0), 8.0, tile);
            a.cut_top(8.0);
            for _ in 0..2 {
                let row = a.cut_top(24.0).columns(4, 6.0);
                for (i, b) in row.into_iter().enumerate() {
                    let cols = [rgb(0x38bdf8), rgb(0xf472b6), rgb(0x4ade80), rgb(0xf59e0b)];
                    ui.p.fill(b.center(18.0, 18.0), 5.0, cols[i]);
                }
                a.cut_top(6.0);
            }
            a.cut_top(4.0);
            ui.p.fill(a.cut_top(24.0), 8.0, tile);
        }
        PanelStyle::Onde | PanelStyle::Graphite => {
            ui.p.fill(a.cut_top(18.0), 9.0, tile);
            a.cut_top(6.0);
            let seg = a.cut_top(14.0).center(74.0, 14.0);
            ui.p.fill(seg, 7.0, tile);
            ui.p.fill(rect(seg.x + 1.0, seg.y + 1.0, seg.w * 0.5, seg.h - 2.0), 6.0, accent.alpha(0.35));
            a.cut_top(10.0);
            for _ in 0..3 {
                let row = a.cut_top(26.0).columns(4, 6.0);
                for (i, b) in row.into_iter().enumerate() {
                    let cols = [rgb(0xfacc15), rgb(0x38bdf8), rgb(0xa78bfa), rgb(0x4ade80)];
                    ui.p.fill(b.center(20.0, 20.0), 6.0, cols[i]);
                }
                a.cut_top(6.0);
            }
        }
    }
}

fn draw_mini_ai(ui: &mut Ui, mut a: Rect, style: PanelStyle, tile: Color, text: Color, dim: Color, accent: Color) {
    let coral = rgb(0xee8561);
    let sky = rgb(0x4cc3ff);
    let ink = rgb(0x111216);
    match style {
        PanelStyle::Pebbles | PanelStyle::Bento | PanelStyle::Deck => {
            ui.text("Claude", a.cut_top(16.0), 10.0, 700, text);
            a.cut_top(8.0);
            let cols = a.cut_top(92.0).columns(2, 8.0);
            for (r, (col, frac, pct, lbl)) in cols.into_iter().zip([(coral, 0.36, "36%", "Session"), (sky, 0.22, "20%", "Week")]) {
                let mut ri = r;
                let bat = ri.cut_left(28.0);
                ui.p.fill(rect(bat.cx() - 5.0, bat.y, 10.0, 3.0), 1.5, dim.alpha(0.4));
                let body = rect(bat.x, bat.y + 4.0, bat.w, bat.h - 4.0);
                ui.p.fill(body, 7.0, tile);
                let fh = (body.h * frac).max(14.0);
                ui.p.fill(rect(body.x, body.bottom() - fh, body.w, fh), 7.0, col);
                ri.cut_left(4.0);
                ui.text(pct, rect(ri.x, ri.y + 18.0, ri.w, 16.0), 11.5, 700, text);
                ui.text(lbl, rect(ri.x, ri.y + 36.0, ri.w, 12.0), 7.5, 500, dim);
            }
            a.cut_top(10.0);
            ui.p.fill(a.cut_top(38.0), 9.0, tile);
        }
        PanelStyle::Poster => {
            ui.text("Usage", a.cut_top(14.0), 10.0, 700, text);
            a.cut_top(6.0);
            let hero = a.cut_top(104.0);
            ui.p.fill(hero, 12.0, tile);
            ui.text("Claude", rect(hero.x + 9.0, hero.y + 8.0, hero.w - 18.0, 14.0), 9.0, 700, text);
            let fill = rect(hero.x, hero.y + 32.0, hero.w, hero.h - 32.0);
            ui.p.fill(fill, 12.0, coral);
            ui.text("62%", rect(fill.x + 10.0, fill.y + 12.0, fill.w - 20.0, 32.0), 26.0, 800, ink);
            ui.text("left until 2h 10", rect(fill.x + 10.0, fill.y + 48.0, fill.w - 20.0, 12.0), 7.5, 500, ink.alpha(0.8));
            a.cut_top(8.0);
            let wk = a.cut_top(34.0);
            ui.p.fill(wk, 10.0, tile);
            ui.p.fill(rect(wk.x, wk.y, wk.w * 0.39, wk.h), 10.0, coral.alpha(0.28));
            ui.text("Week", rect(wk.x + 8.0, wk.y + 6.0, 50.0, 12.0), 8.5, 700, text);
            ui.right("39%", rect(wk.right() - 40.0, wk.y + 9.0, 32.0, 14.0), 9.0, 700, text);
        }
        PanelStyle::Onde | PanelStyle::Graphite | PanelStyle::Ink | PanelStyle::Glow => {
            ui.text("AI limits", a.cut_top(15.0), 10.0, 700, text);
            a.cut_top(6.0);
            for (name, v1, v2) in [("Claude", 0.42, 0.66), ("Codex", 0.19, 0.39)] {
                let card = a.cut_top(66.0);
                ui.p.fill(card, 10.0, tile);
                let mut ci = card.inset(9.0, 7.0);
                ui.text(name, ci.cut_top(14.0), 9.0, 700, text);
                ci.cut_top(5.0);
                for v in [v1, v2] {
                    let b = ci.cut_top(6.0);
                    ui.p.fill(b, 3.0, dim.alpha(0.25));
                    ui.p.fill(rect(b.x, b.y, b.w * v, b.h), 3.0, accent);
                    ci.cut_top(10.0);
                }
                a.cut_top(8.0);
            }
        }
    }
}

fn draw_mini_home(ui: &mut Ui, mut a: Rect, _style: PanelStyle, tile: Color, text: Color, dim: Color, tok: ThemeTokens) {
    let nav = a.cut_top(18.0);
    ui.p.fill(nav, 9.0, tile);
    ui.p.fill(rect(nav.x + 2.0, nav.y + 2.0, 44.0, nav.h - 4.0), 7.0, tok.accent);
    ui.center("Today", rect(nav.x + 2.0, nav.y + 2.0, 44.0, nav.h - 4.0), 7.5, 700, tok.on_accent);
    a.cut_top(7.0);
    let ag = a.cut_top(58.0);
    ui.p.fill(ag, tok.radius.min(12.0), tile);
    ui.p.fill(rect(ag.x + 8.0, ag.y + 10.0, 3.0, 16.0), 1.5, tok.accent);
    ui.text("Standup", rect(ag.x + 16.0, ag.y + 10.0, ag.w - 24.0, 14.0), 8.5, 600, text);
    ui.p.fill(rect(ag.x + 8.0, ag.y + 34.0, 3.0, 16.0), 1.5, tok.secondary);
    ui.text("Design review", rect(ag.x + 16.0, ag.y + 34.0, ag.w - 24.0, 14.0), 8.5, 600, text);
    a.cut_top(6.0);
    let med = a.cut_top(34.0);
    ui.p.fill(med, tok.radius.min(11.0), tile);
    ui.p.fill(rect(med.x + 6.0, med.y + 6.0, 22.0, 22.0), 6.0, tok.accent);
    ui.text("Now playing", rect(med.x + 34.0, med.y + 9.0, med.w - 42.0, 14.0), 8.0, 600, text);
    a.cut_top(6.0);
    let td = a.cut_top(44.0);
    ui.p.fill(td, tok.radius.min(11.0), tile);
    for (i, lbl) in ["Send invoice", "Buy coffee"].into_iter().enumerate() {
        let y = td.y + 8.0 + i as f32 * 18.0;
        ui.p.ring(td.x + 13.0, y + 6.0, 4.5, 1.2, 1.0, dim, dim);
        ui.text(lbl, rect(td.x + 24.0, y, td.w - 30.0, 12.0), 8.0, 500, text);
    }
}

fn draw_mini_notifs(ui: &mut Ui, mut a: Rect, tile: Color, text: Color, dim: Color, tok: ThemeTokens) {
    let mut h = a.cut_top(16.0);
    ui.text("Notifications", h.cut_left(86.0), 9.5, 700, text);
    let pill = h.cut_left(18.0).center(16.0, 13.0);
    ui.p.fill(pill, 6.5, tok.accent.alpha(0.25));
    ui.center("3", pill, 7.5, 700, tok.accent);
    a.cut_top(6.0);
    for (col, app, body) in [(rgb(0x25d366), "WhatsApp", "See you at 6!"), (rgb(0x38bdf8), "Mail", "Design review notes"), (rgb(0xa78bfa), "Discord", "Joined voice")] {
        let card = a.cut_top(44.0);
        ui.p.fill(card, tok.radius.min(12.0), tile);
        ui.p.circle(card.x + 15.0, card.cy(), 9.0, col);
        ui.text(app, rect(card.x + 30.0, card.y + 8.0, card.w - 38.0, 12.0), 8.2, 700, text);
        ui.text(body, rect(card.x + 30.0, card.y + 22.0, card.w - 38.0, 12.0), 7.5, 400, dim);
        a.cut_top(6.0);
    }
}

fn draw_mini_notes(ui: &mut Ui, mut a: Rect, tile: Color, text: Color, dim: Color, tok: ThemeTokens) {
    let side = a.cut_left(52.0);
    ui.p.fill(side, 9.0, tile);
    for i in 0..4 {
        let r = rect(side.x + 5.0, side.y + 8.0 + i as f32 * 24.0, side.w - 10.0, 18.0);
        ui.p.fill(r, 5.0, if i == 0 { tok.accent.alpha(0.32) } else { dim.alpha(0.12) });
    }
    a.cut_left(6.0);
    ui.p.fill(a, 10.0, tile);
    let mut ei = a.inset(8.0, 8.0);
    ui.text("Sprint plan", ei.cut_top(16.0), 9.5, 700, text);
    ei.cut_top(6.0);
    for (done, line) in [(true, "Ship Looks"), (true, "Add Mail"), (false, "Polish UI")] {
        let row = ei.cut_top(18.0);
        ui.p.fill(rect(row.x, row.y + 3.0, 9.0, 9.0), 3.0, if done { tok.accent } else { dim.alpha(0.35) });
        ui.text(line, rect(row.x + 14.0, row.y, row.w - 14.0, row.h), 8.0, 500, if done { dim } else { text });
    }
}

fn draw_mini_quick(ui: &mut Ui, mut a: Rect, style: PanelStyle, bg: Color, tile: Color, text: Color, dim: Color) {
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
