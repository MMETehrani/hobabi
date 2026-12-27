//! Local Markdown notes vault (Obsidian / OneDrive / Google Drive compatible).
//! Reads and writes plain `.md` files inside a user-chosen folder.
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoteFile {
    pub path: String,
    /// Relative subfolder name (`""` for root of vault).
    pub folder: String,
    pub title: String,
    pub snippet: String,
    pub body: String,
    /// Last-modified UNIX timestamp in seconds.
    pub modified: i64,
}

/// Default vault folder (`%USERPROFILE%\Documents\Hobabi Notes`).
pub fn default_dir() -> Option<String> {
    let home = std::env::var("USERPROFILE").ok().filter(|s| !s.is_empty())?;
    Some(Path::new(&home).join("Documents").join("Hobabi Notes").to_string_lossy().into_owned())
}

/// Parse a Markdown document into `(title, snippet)`.
pub fn parse_meta(body: &str, fallback_stem: &str) -> (String, String) {
    let mut title = String::new();
    let mut snippet = String::new();
    for raw in body.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if title.is_empty() {
            let cleaned = line.trim_start_matches('#').trim();
            if !cleaned.is_empty() {
                title = cleaned.chars().take(60).collect();
                continue;
            }
        }
        if snippet.is_empty() {
            let cleaned = line.trim_start_matches(['#', '-', '*', '>', ' ']).trim();
            if !cleaned.is_empty() {
                snippet = cleaned.chars().take(90).collect();
                break;
            }
        }
    }
    if title.is_empty() {
        title = fallback_stem.to_string();
    }
    (title, snippet)
}

/// Scan `dir` (up to 2 levels deep) for `.md` / `.txt` notes, newest first.
pub fn load_dir(dir: &str) -> Vec<NoteFile> {
    if dir.trim().is_empty() {
        return vec![];
    }
    let root = Path::new(dir);
    if !root.is_dir() {
        return vec![];
    }
    let mut out = Vec::new();
    scan(root, root, 0, &mut out);
    out.sort_by(|a, b| b.modified.cmp(&a.modified).then_with(|| a.title.cmp(&b.title)));
    out
}

fn scan(root: &Path, cur: &Path, depth: u8, out: &mut Vec<NoteFile>) {
    let Ok(rd) = fs::read_dir(cur) else { return };
    for entry in rd.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else { continue };
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            if depth < 2 {
                scan(root, &path, depth + 1, out);
            }
            continue;
        }
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
        if ext != "md" && ext != "txt" {
            continue;
        }
        if let Some(note) = read_one(root, &path) {
            out.push(note);
        }
    }
}

fn read_one(root: &Path, path: &Path) -> Option<NoteFile> {
    let body = fs::read_to_string(path).ok()?;
    let modified = fs::metadata(path).ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs() as i64).unwrap_or(0);
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Untitled");
    let (title, snippet) = parse_meta(&body, stem);
    let folder = path.parent().and_then(|p| p.strip_prefix(root).ok()).map(|rel| rel.to_string_lossy().replace('\\', "/")).unwrap_or_default();
    Some(NoteFile { path: path.to_string_lossy().into_owned(), folder, title, snippet, body, modified })
}

/// Save Markdown text back to disk atomically (UTF-8, no BOM).
pub fn save_note(path: &str, body: &str) -> std::io::Result<()> {
    smooth_core::store::write_atomic(Path::new(path), body.as_bytes())
}

/// Create a new `.md` file inside `dir` (optionally inside `folder`) and return it.
pub fn create_note(dir: &str, folder: &str) -> std::io::Result<NoteFile> {
    let base: PathBuf = if folder.is_empty() { PathBuf::from(dir) } else { Path::new(dir).join(folder) };
    fs::create_dir_all(&base)?;
    let secs = std::time::SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let mut candidate = base.join(format!("Note-{secs}.md"));
    let mut n = 1u32;
    while candidate.exists() {
        candidate = base.join(format!("Note-{secs}-{n}.md"));
        n += 1;
    }
    let body = "# Untitled\n\n";
    fs::write(&candidate, body)?;
    Ok(read_one(Path::new(dir), &candidate).unwrap_or(NoteFile {
        path: candidate.to_string_lossy().into_owned(),
        folder: folder.to_string(),
        title: "Untitled".into(),
        snippet: String::new(),
        body: body.into(),
        modified: secs as i64,
    }))
}

/// Delete a note file from disk.
pub fn delete_note(path: &str) -> std::io::Result<()> {
    fs::remove_file(path)
}

/// Open the native Windows folder picker dialog (run on a background thread!).
pub fn pick_folder(initial: &str) -> Option<String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let init_escaped = initial.replace('\'', "''");
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
         $d = New-Object System.Windows.Forms.FolderBrowserDialog; \
         $d.Description = 'Choose your Hobabi Markdown Notes folder'; \
         $d.UseDescriptionForTitle = $true; \
         if ('{init_escaped}' -ne '' -and (Test-Path '{init_escaped}')) {{ $d.SelectedPath = '{init_escaped}' }}; \
         if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {{ [Console]::Out.Write($d.SelectedPath) }}"
    );
    let out = std::process::Command::new("powershell.exe").args(["-NoProfile", "-STA", "-Command", &script]).creation_flags(CREATE_NO_WINDOW).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let chosen = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!chosen.is_empty()).then_some(chosen)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_heading_and_snippet() {
        let (t, s) = parse_meta("# Project Plan\n\n- Ship Phase 2 notes\nMore details", "fallback");
        assert_eq!(t, "Project Plan");
        assert_eq!(s, "Ship Phase 2 notes");
    }

    #[test]
    fn creates_loads_saves_and_deletes_markdown_note() {
        let tmp = std::env::temp_dir().join(format!("hobabi-notes-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        let dir = tmp.to_string_lossy().into_owned();

        let created = create_note(&dir, "Work").unwrap();
        assert_eq!(created.folder, "Work");
        assert_eq!(created.title, "Untitled");

        save_note(&created.path, "# Sprint Notes\nAll tests green").unwrap();
        let list = load_dir(&dir);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].title, "Sprint Notes");
        assert_eq!(list[0].snippet, "All tests green");

        delete_note(&created.path).unwrap();
        assert!(load_dir(&dir).is_empty());
        let _ = fs::remove_dir_all(&tmp);
    }
}
