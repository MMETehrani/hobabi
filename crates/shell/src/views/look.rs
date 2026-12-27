//! Hobabi Look studio: choose a visual personality per panel or everywhere at once.
use crate::state::*;
use crate::ui::*;
use smooth_core::color::rgb;
use smooth_core::config::{LookPanel, PanelStyle};
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

pub const H: f32 = 548.0;

fn panel_meta(p: LookPanel) -> (char, &'static str) {
    match p {
        LookPanel::Quick => (g::SETTINGS, tr("Settings")),
        LookPanel::Home => (g::SUN, tr("Home")),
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
    let mut head = a.cut_top(36.0);
    a.cut_top(10.0);
    ui.icon_button(head.cut_left(34.0).center(32.0, 32.0), g::BACK, tr("Back"), Act::Open(What::Quick(Quick::Main)));
    head.cut_left(8.0);
    ui.text(tr("Look"), head, 16.0, 700, c.text);

    // Panel picker grid (2 rows x 4 cols inside a soft glass card)
    let grid_card = a.cut_top(122.0);
    ui.p.fill(grid_card, 18.0, c.card);
    let mut g_in = grid_card.inset(8.0, 8.0);
    for row_panels in LookPanel::ALL.chunks(4) {
        let cols = g_in.cut_top(50.0).columns(4, 6.0);
        for (&p, r) in row_panels.iter().zip(cols) {
            let active = p == panel;
            let (glyph, label) = panel_meta(p);
            if active {
                ui.p.fill(r, 13.0, c.raised);
            }
            ui.p.icon(glyph, rect(r.x, r.y + 6.0, r.w, 20.0), 15.0, if active { c.text } else { c.dim });
            ui.center(label, rect(r.x + 2.0, r.bottom() - 19.0, r.w - 4.0, 14.0), 10.2, if active { 600 } else { 400 }, if active { c.text } else { c.dim });
            ui.spot(r, label, 13.0, Act::LookSelectPanel(p)).role = Role::Radio(active);
        }
        g_in.cut_top(6.0);
    }

    a.cut_top(12.0);

    // Carousel showcase card
    let card = a.cut_top(298.0);
    ui.p.fill(card, 20.0, c.card);
    let mut inner = card.inset(12.0, 14.0);

    // Middle row: < [ miniature live preview ] >
    let mut stage = inner.cut_top(200.0);
    let left_btn = stage.cut_left(38.0).center(34.0, 34.0);
    let right_btn = stage.cut_right(38.0).center(34.0, 34.0);
    ui.p.circle(left_btn.cx(), left_btn.cy(), 17.0, c.raised);
    ui.p.icon(g::LEFT, left_btn, 13.0, c.text);
    ui.spot(left_btn, tr("Previous"), 17.0, Act::LookApplyStyle(style.prev(), false));

    ui.p.circle(right_btn.cx(), right_btn.cy(), 17.0, c.raised);
    ui.p.icon(g::RIGHT, right_btn, 13.0, c.text);
    ui.spot(right_btn, tr("Next"), 17.0, Act::LookApplyStyle(style.next(), false));

    let preview = stage.center(166.0, 196.0);
    draw_mini_preview(ui, preview, style);

    inner.cut_top(10.0);
    ui.center(style.name(), inner.cut_top(22.0), 16.0, 700, c.text);
    ui.center(tr(style.tagline()), inner.cut_top(18.0), 11.5, 400, c.dim);
    inner.cut_top(8.0);

    // Indicator pills/dots (clickable)
    let dots_row = inner.cut_top(14.0);
    let total_w = 6.0 * 14.0 + 14.0;
    let mut dx = dots_row.cx() - total_w * 0.5;
    for s in PanelStyle::ALL {
        let on = s == style;
        let w = if on { 20.0 } else { 7.0 };
        let r = rect(dx, dots_row.cy() - 3.0, w, 6.0);
        ui.p.fill(r, 3.0, if on { c.text } else { c.faint.alpha(0.55) });
        ui.spot(r.inset(-3.0, -4.0), s.name(), 6.0, Act::LookApplyStyle(s, false)).role = Role::Radio(on);
        dx += w + 6.0;
    }

    a.cut_top(12.0);

    // Bottom CTA: Use "<Style>" everywhere
    let cta = a.cut_top(54.0);
    ui.p.fill(cta, 16.0, c.card);
    let mut ca = cta.inset(14.0, 0.0);
    ui.p.icon(g::WINDOW, ca.cut_left(26.0), 15.0, c.dim);
    ca.cut_left(8.0);
    ui.p.icon(g::RIGHT, ca.cut_right(16.0), 11.0, c.dim);
    let use_title = format!("Use \"{}\" everywhere", style.name());
    ui.text(&use_title, rect(ca.x, ca.cy() - 16.0, ca.w, 18.0), 13.0, 600, c.text);
    ui.text(tr("Every panel at once"), rect(ca.x, ca.cy() + 2.0, ca.w, 15.0), 11.0, 400, c.dim);
    ui.spot(cta, &use_title, 16.0, Act::LookApplyStyle(style, true));
}

/// Crisp miniature preview of each of the 6 Hobabi visual styles.
fn draw_mini_preview(ui: &mut Ui, r: Rect, style: PanelStyle) {
    let c = ui.c;
    let bg = if c.dark { rgb(0x111216) } else { rgb(0xf4f5f8) };
    let tile = if c.dark { rgb(0x1e2028) } else { rgb(0xe5e7ee) };
    let text = if c.dark { rgb(0xf4f4f6) } else { rgb(0x14151a) };
    let dim = if c.dark { rgb(0x8e929f) } else { rgb(0x636775) };
    ui.p.fill(r, 16.0, bg);
    ui.p.stroke(r, 16.0, 1.0, c.track);
    let mut a = r.inset(9.0, 9.0);

    match style {
        PanelStyle::Onde => {
            let mut h = a.cut_top(14.0);
            ui.text("84%", h.cut_left(36.0), 10.0, 700, text);
            ui.p.fill(h.cut_right(16.0).center(14.0, 7.0), 2.5, text);
            a.cut_top(4.0);
            for (lbl, col) in [("Wi-Fi", rgb(0x38bdf8)), ("Bluetooth", rgb(0x38bdf8))] {
                let p = a.cut_top(24.0);
                ui.p.fill(p, 9.0, tile);
                ui.p.circle(p.x + 12.0, p.cy(), 7.5, col);
                ui.text(lbl, rect(p.x + 24.0, p.y, p.w - 28.0, p.h), 8.5, 600, text);
                a.cut_top(4.0);
            }
            for _ in 0..2 {
                let row = a.cut_top(22.0).columns(4, 4.0);
                for b in row {
                    ui.p.fill(b, 7.0, tile);
                }
                a.cut_top(4.0);
            }
            a.cut_top(2.0);
            for (frac, val) in [(0.62, "62"), (0.70, "70")] {
                let s = a.cut_top(18.0);
                ui.p.fill(s, 7.0, tile);
                ui.p.fill(rect(s.x, s.y, s.w * frac, s.h), 7.0, text);
                ui.text(val, rect(s.right() - 22.0, s.y, 18.0, s.h), 8.0, 600, dim);
                a.cut_top(4.0);
            }
        }
        PanelStyle::Pebbles => {
            let top = a.cut_top(46.0).columns(2, 6.0);
            ui.p.fill(top[0], 13.0, rgb(0x38bdf8));
            ui.text("Wi-Fi", top[0].inset(8.0, 8.0), 9.0, 700, rgb(0x0b1220));
            ui.p.fill(top[1], 13.0, rgb(0x818cf8));
            ui.text("BT", top[1].inset(8.0, 8.0), 9.0, 700, rgb(0x0b1220));
            a.cut_top(6.0);
            let mid = a.cut_top(74.0).columns(2, 6.0);
            let sl = mid[0].columns(2, 5.0);
            for (b, frac) in [(sl[0], 0.62), (sl[1], 0.70)] {
                ui.p.fill(b, 12.0, tile);
                let fh = b.h * frac;
                ui.p.fill(rect(b.x, b.bottom() - fh, b.w, fh), 12.0, text);
            }
            let mut right = mid[1];
            for _ in 0..2 {
                let cs = right.cut_top(34.0).columns(2, 5.0);
                for b in cs {
                    ui.p.circle(b.cx(), b.cy(), 15.0, tile);
                }
                right.cut_top(6.0);
            }
            a.cut_top(6.0);
            let bot = a.cut_top(34.0).columns(4, 5.0);
            for (idx, b) in bot.into_iter().enumerate() {
                ui.p.circle(b.cx(), b.cy(), 15.0, if idx == 1 { rgb(0x4ade80) } else { tile });
                if idx == 1 {
                    ui.center("84", b, 9.5, 700, rgb(0x0b1220));
                }
            }
        }
        PanelStyle::Graphite => {
            let lime = rgb(0xd4f258);
            let top = a.cut_top(36.0).columns(2, 5.0);
            for (b, lbl) in [(top[0], "Studio"), (top[1], "78%")] {
                ui.p.fill(b, 10.0, lime);
                ui.center(lbl, b, 9.0, 700, rgb(0x14170a));
            }
            a.cut_top(8.0);
            for (lbl, fill_n) in [("Sound", 11), ("Display", 13)] {
                let box_r = a.cut_top(34.0);
                ui.p.fill(box_r, 9.0, tile);
                let mut bi = box_r.inset(6.0, 5.0);
                ui.text(lbl, bi.cut_top(10.0), 8.0, 600, dim);
                bi.cut_top(3.0);
                let bars = bi.columns(18, 2.0);
                for (i, bar) in bars.into_iter().enumerate() {
                    ui.p.fill(bar, 1.5, if i < fill_n { lime } else { dim.alpha(0.28) });
                }
                a.cut_top(5.0);
            }
            for _ in 0..2 {
                let row = a.cut_top(22.0).columns(4, 4.0);
                for b in row {
                    ui.p.fill(b, 6.0, tile);
                }
                a.cut_top(4.0);
            }
        }
        PanelStyle::Ink => {
            ui.text("84%", a.cut_top(32.0), 22.0, 300, text);
            a.cut_top(4.0);
            for (k, v, col) in [("Wi-Fi", "Studio", rgb(0x38bdf8)), ("Bluetooth", "78%", rgb(0x38bdf8)), ("Night", "Off", dim), ("Saver", "Off", dim)] {
                let mut row = a.cut_top(16.0);
                ui.text(k, row.cut_left(68.0), 8.5, 500, text);
                ui.text(v, row, 8.5, 400, col);
                a.cut_top(2.0);
            }
            a.cut_top(10.0);
            for frac in [0.62, 0.70] {
                let s = a.cut_top(14.0);
                let line = rect(s.x, s.cy() - 1.5, s.w, 3.0);
                ui.p.fill(line, 1.5, tile);
                ui.p.fill(rect(line.x, line.y, line.w * frac, line.h), 1.5, text);
                a.cut_top(6.0);
            }
        }
        PanelStyle::Glow => {
            let accent = rgb(0xa78bfa);
            let dials = a.cut_top(64.0).columns(2, 6.0);
            for (b, frac, val) in [(dials[0], 0.62, "62"), (dials[1], 0.70, "70")] {
                ui.p.fill(b, 12.0, tile);
                ui.p.ring(b.cx(), b.cy() - 2.0, 21.0, 3.5, frac, accent, dim.alpha(0.25));
                ui.center(val, b, 11.0, 700, text);
            }
            a.cut_top(6.0);
            for lbl in ["Studio", "Headphones"] {
                let p = a.cut_top(22.0);
                ui.p.fill(p, 8.0, tile);
                ui.p.circle(p.x + 11.0, p.cy(), 6.5, accent);
                ui.text(lbl, rect(p.x + 22.0, p.y, p.w - 26.0, p.h), 8.5, 600, text);
                a.cut_top(4.0);
            }
            for _ in 0..2 {
                let row = a.cut_top(22.0).columns(4, 4.0);
                for b in row {
                    ui.p.fill(b, 7.0, tile);
                }
                a.cut_top(4.0);
            }
        }
        PanelStyle::Poster => {
            let yellow = rgb(0xfacc15);
            for (lbl, val, bg_col, frac) in [("Volume", "62", yellow, 0.62), ("Brightness", "70", text, 0.70)] {
                let b = a.cut_top(38.0);
                ui.p.fill(b, 10.0, tile);
                let fill = rect(b.x, b.y, b.w * frac, b.h);
                ui.p.fill(fill, 10.0, bg_col);
                ui.text(lbl, rect(b.x + 7.0, b.y + 4.0, b.w - 14.0, 10.0), 7.5, 600, rgb(0x111216));
                ui.text(val, rect(b.x + 7.0, b.y + 13.0, b.w - 14.0, 20.0), 14.0, 800, rgb(0x111216));
                a.cut_top(5.0);
            }
            let p = a.cut_top(22.0);
            ui.p.fill(p, 8.0, tile);
            ui.p.circle(p.x + 11.0, p.cy(), 6.5, yellow);
            ui.text("Studio", rect(p.x + 22.0, p.y, p.w - 26.0, p.h), 8.5, 600, text);
            a.cut_top(6.0);
            for _ in 0..2 {
                let row = a.cut_top(22.0).columns(4, 4.0);
                for b in row {
                    ui.p.fill(b, 7.0, tile);
                }
                a.cut_top(4.0);
            }
        }
    }
}
