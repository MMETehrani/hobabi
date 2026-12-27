//! 3-column local Markdown Notes panel (Obsidian / OneDrive / Google Drive compatible).
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::rect;
use std::collections::BTreeSet;

pub const SIZE: (f32, f32) = (700.0, 480.0);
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

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);

    // Header
    let mut head = a.cut_top(34.0);
    ui.stagger(head, 0);
    ui.icon_button(head.cut_left(32.0), g::LEFT, tr("Back"), Act::Open(What::Home));
    head.cut_left(6.0);
    if !st.cfg.home.notes_dir.is_empty() {
        let pick_lbl = tr("Folder");
        let pw = ui.p.measure(pick_lbl, 12.0, 600) + 34.0;
        ui.button(head.cut_right(pw).inset(0.0, 2.0), Some(g::FOLDER), pick_lbl, Kind::Normal, Act::NotesPickFolder);
        head.cut_right(6.0);
        let new_lbl = tr("New note");
        let nw = ui.p.measure(new_lbl, 12.0, 600) + 34.0;
        ui.button(head.cut_right(nw).inset(0.0, 2.0), Some(g::ADD), new_lbl, Kind::Primary, Act::NotesNew);
    }
    ui.text(tr("Notes"), head, 17.0, 700, c.text);
    a.cut_top(12.0);

    // First-time folder setup
    if st.cfg.home.notes_dir.is_empty() {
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

    // 3-Column Layout: Folders (146) | Note List (206) | Markdown Preview & Quick Append (rest)
    let col_folders = a.cut_left(146.0);
    ui.stagger(col_folders, 1);
    a.cut_left(10.0);
    let col_list = a.cut_left(206.0);
    ui.stagger(col_list, 2);
    a.cut_left(10.0);
    let col_editor = a;
    ui.stagger(col_editor, 3);

    // Column 1: Folders
    ui.p.fill(col_folders, 16.0, c.card);
    let mut fi = col_folders.inset(8.0, 8.0);
    let folders: BTreeSet<&str> = st.md_notes.iter().filter(|n| !n.folder.is_empty()).map(|n| n.folder.as_str()).collect();
    let all_on = st.note_folder.is_empty();
    let all_r = fi.cut_top(34.0);
    if all_on {
        ui.p.fill(all_r, 10.0, c.raised);
    }
    let mut ai = all_r.inset(8.0, 0.0);
    ui.p.icon(g::FILE, ai.cut_left(18.0), 13.0, if all_on { c.accent } else { c.dim });
    ai.cut_left(6.0);
    ui.right(&st.md_notes.len().to_string(), ai.cut_right(26.0), 11.0, 600, c.dim);
    ui.text(tr("All notes"), ai, 12.5, if all_on { 600 } else { 400 }, if all_on { c.text } else { c.dim });
    ui.spot(all_r, tr("All notes"), 10.0, Act::NotesSelectFolder(String::new())).role = Role::Radio(all_on);
    fi.cut_top(4.0);

    for f in folders {
        if fi.h < 34.0 {
            break;
        }
        let on = st.note_folder == f;
        let r = fi.cut_top(32.0);
        if on {
            ui.p.fill(r, 10.0, c.raised);
        }
        let mut ri = r.inset(8.0, 0.0);
        ui.p.icon(g::FOLDER, ri.cut_left(18.0), 13.0, if on { c.accent } else { c.dim });
        ri.cut_left(6.0);
        ui.text(f, ri, 12.0, if on { 600 } else { 400 }, if on { c.text } else { c.dim });
        ui.spot(r, f, 10.0, Act::NotesSelectFolder(f.to_string())).role = Role::Radio(on);
        fi.cut_top(2.0);
    }

    // Column 2: Search + Notes list
    ui.p.fill(col_list, 16.0, c.card);
    let mut li = col_list.inset(8.0, 8.0);
    ui.field(li.cut_top(32.0), Field::NoteSearch, tr("Search notes"), Some(g::SEARCH), 12.0);
    li.cut_top(8.0);
    let matches = filtered_notes(st);
    if matches.is_empty() {
        ui.center(tr("No notes yet"), li, 12.5, 400, c.dim);
    } else {
        let sel_path = st.note_selected.as_deref().or_else(|| st.md_notes.get(matches[0]).map(|n| n.path.as_str()));
        for idx in matches {
            if li.h < 52.0 {
                break;
            }
            let n = &st.md_notes[idx];
            let on = sel_path == Some(n.path.as_str());
            let r = li.cut_top(52.0);
            if on {
                ui.p.fill(r, 11.0, c.raised);
            }
            let inner = r.inset(10.0, 6.0);
            ui.text(&n.title, rect(inner.x, inner.y, inner.w, 18.0), 12.5, 600, c.text);
            let sub = if n.snippet.is_empty() { tr("Empty note") } else { n.snippet.as_str() };
            ui.text(sub, rect(inner.x, inner.y + 20.0, inner.w, 16.0), 11.0, 400, c.dim);
            ui.spot(r, &n.title, 11.0, Act::NotesOpen(n.path.clone())).role = Role::Radio(on);
            li.cut_top(4.0);
        }
    }

    // Column 3: Note viewer + quick append / external open
    ui.p.fill(col_editor, 16.0, c.card);
    let mut ei = col_editor.inset(14.0, 12.0);
    let active_note = st.note_selected.as_deref().and_then(|p| st.md_notes.iter().find(|n| n.path == p)).or_else(|| st.md_notes.first());
    let Some(note) = active_note else {
        ui.empty(ei, g::EDIT, tr("No notes yet"), tr("Create a new Markdown note to get started"));
        return;
    };

    let mut nh = ei.cut_top(30.0);
    ui.icon_button(nh.cut_right(30.0), g::DELETE, tr("Delete"), Act::NotesDelete(note.path.clone()));
    nh.cut_right(4.0);
    ui.icon_button(nh.cut_right(30.0), g::EDIT, tr("Open"), Act::Url(note.path.clone()));
    ui.text(&note.title, nh, 15.5, 700, c.text);
    ei.cut_top(8.0);

    // Quick append line box at bottom of editor (Enter appends immediately & saves to .md file!)
    let add_box = ei.cut_bottom(34.0);
    ei.cut_bottom(8.0);
    ui.field(add_box, Field::NoteAppend, tr("Add a line and press Enter"), Some(g::ADD), 12.5);

    // Rendered Markdown lines (headings, bullets, body)
    for raw in note.body.lines() {
        if ei.h < 18.0 {
            break;
        }
        let line = raw.trim();
        if line.is_empty() {
            ei.cut_top(8.0);
            continue;
        }
        if let Some(h) = line.strip_prefix("# ") {
            let used = ui.para(h, ei, 15.0, c.text);
            ei.cut_top(used.min(ei.h) + 6.0);
        } else if let Some(h) = line.strip_prefix("## ") {
            let used = ui.para(h, ei, 13.5, c.accent);
            ei.cut_top(used.min(ei.h) + 4.0);
        } else if let Some(b) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            let row = ei.cut_top(20.0);
            ui.p.circle(row.x + 5.0, row.cy(), 2.5, c.accent);
            ui.text(b, rect(row.x + 14.0, row.y, (row.w - 14.0).max(20.0), row.h), 12.5, 400, c.text);
            ei.cut_top(2.0);
        } else {
            let used = ui.para(line, ei, 12.5, c.dim);
            ei.cut_top(used.min(ei.h) + 4.0);
        }
    }
}
