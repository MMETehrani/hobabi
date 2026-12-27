//! 3-column local Markdown Notes panel with inline Obsidian-style multi-line editing.
use crate::state::*;
use crate::ui::*;
use smooth_core::color::rgb;
use smooth_core::i18n::tr;
use smooth_core::rect;
use std::collections::BTreeSet;

pub const SIZE: (f32, f32) = (740.0, 500.0);
const PAD: f32 = 16.0;

pub fn size(ctx: Ctx) -> (f32, f32) {
    (SIZE.0.min(ctx.w - 24.0), SIZE.1.min(ctx.h - 24.0))
}

fn filtered_notes(st: &State) -> Vec<usize> {
    let q = st.draft(Field::NoteSearch).trim().to_lowercase();
    st.md_notes
        .iter()
        .enumerate()
        .filter(|(_, n)| {
            let folder_ok = st.note_folder.is_empty() || n.folder == st.note_folder;
            let q_ok = q.is_empty() || n.title.to_lowercase().contains(&q) || n.body.to_lowercase().contains(&q);
            folder_ok && q_ok
        })
        .map(|(i, _)| i)
        .collect()
}

fn strip_md_inline(s: &str) -> String {
    s.replace("**", "").replace("__", "").replace('`', "")
}

fn checklist_counts(body: &str) -> (usize, usize) {
    let (mut done, mut total) = (0, 0);
    for raw in body.lines() {
        let t = raw.trim_start();
        if t.starts_with("- [x] ") || t.starts_with("- [X] ") {
            done += 1;
            total += 1;
        } else if t.starts_with("- [ ] ") {
            total += 1;
        }
    }
    (done, total)
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);

    // First-time folder setup
    if st.cfg.home.notes_dir.is_empty() {
        let mut head = a.cut_top(34.0);
        ui.stagger(head, 0);
        ui.icon_button(head.cut_left(32.0), g::LEFT, tr("Back"), Act::Open(What::Home));
        head.cut_left(6.0);
        ui.text(tr("Notes"), head, 17.0, 700, c.text);
        a.cut_top(12.0);

        let card = a.center(420.0_f32.min(a.w), 240.0);
        ui.stagger(card, 1);
        ui.p.fill(card, 20.0, c.card);
        let mut inner = card.inset(24.0, 22.0);
        ui.p.icon(g::FOLDER, inner.cut_top(42.0), 34.0, c.accent);
        inner.cut_top(8.0);
        ui.center(tr("Choose your Notes folder"), inner.cut_top(24.0), 16.0, 700, c.text);
        inner.cut_top(6.0);
        ui.center(tr("Plain Markdown (.md) files — works with Obsidian, Drive & OneDrive"), inner.cut_top(36.0), 12.0, 400, c.dim);
        inner.cut_top(18.0);
        let btns = inner.cut_top(38.0).columns(2, 10.0);
        ui.button(btns[0], Some(g::FOLDER), tr("Choose folder"), Kind::Primary, Act::NotesPickFolder);
        ui.button(btns[1], Some(g::CHECK), tr("Use Documents"), Kind::Normal, Act::NotesUseDefault);
        return;
    }

    // 3-Column Layout: Left Folders (154) | Middle Search + List (224) | Right Inline Editor (rest)
    let mut col_folders = a.cut_left(154.0);
    ui.stagger(col_folders, 0);
    a.cut_left(10.0);
    let mut col_list = a.cut_left(224.0);
    ui.stagger(col_list, 1);
    a.cut_left(10.0);
    let col_editor = a;
    ui.stagger(col_editor, 2);

    // Column 1: < Notes + Folders + Change folder
    let mut lh = col_folders.cut_top(34.0);
    ui.icon_button(lh.cut_left(30.0), g::LEFT, tr("Back"), Act::Open(What::Home));
    lh.cut_left(4.0);
    ui.text(tr("Notes"), lh, 16.5, 700, c.text);
    col_folders.cut_top(8.0);

    let folder_btn = col_folders.cut_bottom(32.0);
    col_folders.cut_bottom(6.0);
    let mut fbi = folder_btn.inset(6.0, 0.0);
    ui.p.icon(g::FOLDER, fbi.cut_left(18.0), 13.0, c.dim);
    fbi.cut_left(6.0);
    ui.text(tr("Choose folder"), fbi, 12.0, 500, c.dim);
    ui.spot(folder_btn, tr("Choose folder"), 10.0, Act::NotesPickFolder);

    let folders: BTreeSet<&str> = st.md_notes.iter().filter(|n| !n.folder.is_empty()).map(|n| n.folder.as_str()).collect();
    let all_on = st.note_folder.is_empty();
    let all_r = col_folders.cut_top(34.0);
    if all_on {
        ui.p.fill(all_r, 11.0, c.card);
    }
    let mut ai = all_r.inset(8.0, 0.0);
    ui.p.icon(g::EDIT, ai.cut_left(18.0), 13.0, if all_on { rgb(0xfacc15) } else { c.dim });
    ai.cut_left(6.0);
    ui.right(&st.md_notes.len().to_string(), ai.cut_right(26.0), 11.5, 600, c.dim);
    ui.text(tr("All notes"), ai, 12.5, if all_on { 600 } else { 400 }, if all_on { c.text } else { c.dim });
    ui.spot(all_r, tr("All notes"), 11.0, Act::NotesSelectFolder(String::new())).role = Role::Radio(all_on);
    col_folders.cut_top(4.0);

    let palette = [rgb(0x38bdf8), rgb(0xf472b6), rgb(0x4ade80), rgb(0xa78bfa), rgb(0xfb923c)];
    for (idx, f) in folders.into_iter().enumerate() {
        if col_folders.h < 34.0 {
            break;
        }
        let on = st.note_folder == f;
        let r = col_folders.cut_top(32.0);
        if on {
            ui.p.fill(r, 11.0, c.card);
        }
        let mut ri = r.inset(8.0, 0.0);
        ui.p.icon(g::FOLDER, ri.cut_left(18.0), 13.0, palette[idx % palette.len()]);
        ri.cut_left(6.0);
        let count = st.md_notes.iter().filter(|n| n.folder == f).count();
        ui.right(&count.to_string(), ri.cut_right(24.0), 11.0, 500, c.dim);
        ui.text(f, ri, 12.0, if on { 600 } else { 400 }, if on { c.text } else { c.dim });
        ui.spot(r, f, 11.0, Act::NotesSelectFolder(f.to_string())).role = Role::Radio(on);
        col_folders.cut_top(3.0);
    }

    // Column 2: Search bar + round yellow (+) button + Notes list
    let mut top_mid = col_list.cut_top(34.0);
    let plus_btn = top_mid.cut_right(34.0).center(32.0, 32.0);
    ui.p.circle(plus_btn.cx(), plus_btn.cy(), 16.0, rgb(0xfacc15));
    ui.p.icon(g::ADD, plus_btn, 14.0, rgb(0x111216));
    ui.spot(plus_btn, tr("New note"), 16.0, Act::NotesNew).tip = Some(tr("New note").into());
    top_mid.cut_right(6.0);
    ui.field(top_mid, Field::NoteSearch, tr("Search notes"), Some(g::SEARCH), 12.0);
    col_list.cut_top(10.0);

    let matches = filtered_notes(st);
    if matches.is_empty() {
        ui.center(tr("No notes yet"), col_list, 12.5, 400, c.dim);
    } else {
        let sel_path = st.note_selected.as_deref().or_else(|| st.md_notes.get(matches[0]).map(|n| n.path.as_str()));
        for idx in matches {
            if col_list.h < 56.0 {
                break;
            }
            let n = &st.md_notes[idx];
            let on = sel_path == Some(n.path.as_str());
            let r = col_list.cut_top(54.0);
            if on {
                ui.p.fill(r, 13.0, c.card);
            }
            let inner = r.inset(10.0, 7.0);
            let (done, total) = checklist_counts(&n.body);
            let mut title_r = rect(inner.x, inner.y, inner.w, 18.0);
            if total > 0 {
                let badge = format!("{done}/{total}");
                let bw = ui.p.measure(&badge, 10.5, 600) + 12.0;
                ui.right(&badge, title_r.cut_right(bw), 10.5, 600, rgb(0x4ade80));
            }
            ui.text(&strip_md_inline(&n.title), title_r, 12.5, 600, c.text);
            let sub = if n.snippet.is_empty() { tr("Empty note").to_string() } else { strip_md_inline(&n.snippet) };
            ui.text(&sub, rect(inner.x, inner.y + 21.0, inner.w, 16.0), 11.0, 400, c.dim);
            ui.spot(r, &n.title, 13.0, Act::NotesOpen(n.path.clone())).role = Role::Radio(on);
            col_list.cut_top(4.0);
        }
    }

    // Column 3: Full Inline Editable Markdown Canvas (click ANY line to edit directly, Enter for new line, Up/Down to move!)
    ui.p.fill(col_editor, 18.0, c.card);
    let mut ei = col_editor.inset(16.0, 14.0);
    let active_note = st.note_selected.as_deref().and_then(|p| st.md_notes.iter().find(|n| n.path == p)).or_else(|| st.md_notes.first());
    let Some(note) = active_note else {
        ui.empty(ei, g::EDIT, tr("No notes yet"), tr("Create a new Markdown note to get started"));
        return;
    };

    // Bottom toolbar: [Checklist] [Copy] [Open] [Delete]
    let mut foot = ei.cut_bottom(32.0);
    ei.cut_bottom(8.0);
    let chk_w = ui.p.measure(tr("Checklist"), 11.5, 600) + 34.0;
    ui.button(foot.cut_left(chk_w), Some(g::TODO), tr("Checklist"), Kind::Normal, Act::NotesAddChecklist(note.path.clone()));
    ui.icon_button(foot.cut_right(30.0), g::DELETE, tr("Delete"), Act::NotesDelete(note.path.clone()));
    foot.cut_right(4.0);
    ui.icon_button(foot.cut_right(30.0), g::EDIT, tr("Open"), Act::Url(note.path.clone())).tip = Some(tr("Open").into());
    foot.cut_right(4.0);
    ui.icon_button(foot.cut_right(30.0), g::COPY, tr("Copy"), Act::Copy(note.body.clone())).tip = Some(tr("Copy").into());

    let lines: Vec<&str> = if note.body.is_empty() { vec![""] } else { note.body.lines().collect() };
    let editing = if st.field == Some(Field::NoteAppend) { st.note_edit_line } else { None };
    let is_blank_note = lines.len() <= 1 && lines.first().is_none_or(|s| s.trim().is_empty());

    for (line_idx, raw) in lines.iter().enumerate() {
        if ei.h < 22.0 {
            break;
        }
        if editing == Some(line_idx) {
            let h = if line_idx == 0 { 34.0 } else { 28.0 };
            let sz = if line_idx == 0 { 16.5 } else { 13.0 };
            let ph = if line_idx == 0 { tr("Write something down") } else { "" };
            ui.field(ei.cut_top(h), Field::NoteAppend, ph, None, sz);
            ei.cut_top(4.0);
            continue;
        }
        let line = raw.trim();
        if line.is_empty() {
            let r = ei.cut_top(18.0);
            if line_idx == 0 {
                ui.text(tr("Write something down"), r, 16.5, 600, c.faint);
            }
            ui.spot(r, tr("Edit"), 6.0, Act::NotesEditLine(note.path.clone(), line_idx));
            continue;
        }
        if let Some(rest) = line.strip_prefix("- [x] ").or_else(|| line.strip_prefix("- [X] ")) {
            let mut row = ei.cut_top(26.0);
            let chk = row.cut_left(22.0).center(16.0, 16.0);
            ui.p.circle(chk.cx(), chk.cy(), 8.0, rgb(0x4ade80));
            ui.p.icon(g::CHECK, chk, 10.0, rgb(0x111216));
            ui.spot(chk.inset(-2.0, -2.0), tr("Undo"), 8.0, Act::NotesToggleCheck(note.path.clone(), line_idx));
            row.cut_left(6.0);
            ui.text(&strip_md_inline(rest), row, 12.5, 400, c.dim);
            ui.spot(row, rest, 6.0, Act::NotesEditLine(note.path.clone(), line_idx));
            ei.cut_top(2.0);
        } else if let Some(rest) = line.strip_prefix("- [ ] ") {
            let mut row = ei.cut_top(26.0);
            let chk = row.cut_left(22.0).center(16.0, 16.0);
            ui.p.ring(chk.cx(), chk.cy(), 7.0, 1.5, 1.0, c.dim, c.dim);
            ui.spot(chk.inset(-2.0, -2.0), tr("Mark done"), 8.0, Act::NotesToggleCheck(note.path.clone(), line_idx));
            row.cut_left(6.0);
            ui.text(&strip_md_inline(rest), row, 12.5, 500, c.text);
            ui.spot(row, rest, 6.0, Act::NotesEditLine(note.path.clone(), line_idx));
            ei.cut_top(2.0);
        } else if line_idx == 0 || line.starts_with("# ") {
            let clean = strip_md_inline(line.trim_start_matches('#').trim());
            let r = ei.cut_top(28.0);
            ui.text(&clean, r, 16.5, 700, c.text);
            ui.spot(r, &clean, 6.0, Act::NotesEditLine(note.path.clone(), line_idx));
            ei.cut_top(4.0);
        } else if let Some(h) = line.strip_prefix("## ").or_else(|| line.strip_prefix("### ")) {
            let clean = strip_md_inline(h);
            let r = ei.cut_top(24.0);
            ui.text(&clean, r, 13.5, 600, c.accent);
            ui.spot(r, &clean, 6.0, Act::NotesEditLine(note.path.clone(), line_idx));
            ei.cut_top(2.0);
        } else if let Some(b) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            let clean = strip_md_inline(b);
            let row = ei.cut_top(22.0);
            ui.p.circle(row.x + 5.0, row.cy(), 2.5, c.accent);
            ui.text(&clean, rect(row.x + 14.0, row.y, (row.w - 14.0).max(20.0), row.h), 12.5, 400, c.text);
            ui.spot(row, &clean, 6.0, Act::NotesEditLine(note.path.clone(), line_idx));
            ei.cut_top(2.0);
        } else {
            let clean = strip_md_inline(line);
            let h = ui.p.shared().measure(&clean, 12.5, 400, Some(ei.w)).1.clamp(20.0, ei.h);
            let r = ei.cut_top(h + 2.0);
            ui.para(&clean, r, 12.5, c.text.alpha(0.88));
            ui.spot(r, &clean, 6.0, Act::NotesEditLine(note.path.clone(), line_idx));
            ei.cut_top(3.0);
        }
    }

    // Markdown syntax hints on an empty note (matching Refract!)
    if is_blank_note && ei.h > 90.0 {
        ei.cut_top(12.0);
        for (sym, desc) in [("[]", tr("a box to check")), ("-", tr("a list")), ("#", tr("a title"))] {
            let mut r = ei.cut_top(26.0);
            let pill = r.cut_left(26.0).center(24.0, 20.0);
            ui.p.fill(pill, 6.0, c.raised);
            ui.center(sym, pill, 10.5, 600, c.dim);
            r.cut_left(8.0);
            ui.text(desc, r, 12.0, 400, c.faint);
            ei.cut_top(4.0);
        }
    }

    // Clicking any empty space below the last line starts typing a new line right there!
    if ei.h > 16.0 {
        ui.spot(ei, tr("Write something down"), 8.0, Act::NotesEditLine(note.path.clone(), usize::MAX)).glow = None;
    }
}
