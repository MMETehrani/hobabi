//! Zero-CPU-idle Windows Downloads tracker: reads real Chromium browser download metadata
//! (Chrome / Edge / Brave / Opera / Vivaldi SQLite History) + Downloads folder watcher.
use crate::sqlite::Db;
use crate::Post;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};
use windows::core::HSTRING;
use windows::Win32::Foundation::{INVALID_HANDLE_VALUE, WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows::Win32::Storage::FileSystem::{FindCloseChangeNotification, FindFirstChangeNotificationW, FindNextChangeNotification, FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_SIZE};
use windows::Win32::System::Threading::{WaitForSingleObject, INFINITE};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Download {
    pub name: String,
    /// Browser or source name (`"Chrome"`, `"Edge"`, `"Brave"`, `"Downloads"`).
    pub source: String,
    pub path: String,
    pub bytes: u64,
    /// Real total size in bytes (from browser History DB; `0` if unknown).
    pub total_bytes: u64,
    /// Live transfer speed in bytes/sec while active.
    pub speed_bps: u64,
    /// True while actively downloading.
    pub active: bool,
}

impl Download {
    pub fn percent(&self) -> Option<u8> {
        if self.total_bytes > 0 {
            Some(((self.bytes as f64 / self.total_bytes as f64) * 100.0).clamp(0.0, 100.0).round() as u8)
        } else {
            None
        }
    }
}

fn is_temp_download(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    low.ends_with(".crdownload") || low.ends_with(".part") || low.ends_with(".opdownload")
}

fn clean_display_name(name: &str) -> String {
    for suffix in [".crdownload", ".part", ".opdownload"] {
        if name.len() > suffix.len() && name[name.len() - suffix.len()..].eq_ignore_ascii_case(suffix) {
            return name[..name.len() - suffix.len()].to_string();
        }
    }
    name.to_string()
}

struct BrowserDownload {
    source: String,
    current_path: String,
    target_path: String,
    received: u64,
    total: u64,
}

/// Read active (`state = 0`) Chromium downloads from Chrome / Edge / Brave / Vivaldi History DBs.
fn read_chromium_active() -> Vec<BrowserDownload> {
    let Ok(local) = std::env::var("LOCALAPPDATA") else { return vec![] };
    let candidates = [
        ("Chrome", PathBuf::from(&local).join(r"Google\Chrome\User Data\Default\History")),
        ("Edge", PathBuf::from(&local).join(r"Microsoft\Edge\User Data\Default\History")),
        ("Brave", PathBuf::from(&local).join(r"BraveSoftware\Brave-Browser\User Data\Default\History")),
        ("Vivaldi", PathBuf::from(&local).join(r"Vivaldi\User Data\Default\History")),
    ];
    let tmp = std::env::temp_dir().join("hobabi-dl-history.db");
    let mut out = Vec::new();
    for (browser, hist) in candidates {
        if !hist.is_file() {
            continue;
        }
        // Copy History to a temp file so we never contend with the browser's write lock.
        if fs::copy(&hist, &tmp).is_err() {
            continue;
        }
        if let Some(db) = Db::open(&tmp) {
            if let Some(rows) = db.rows(c"SELECT current_path, target_path, received_bytes, total_bytes FROM downloads WHERE state = 0 ORDER BY start_time DESC LIMIT 4", 0) {
                for r in rows {
                    if r.len() >= 4 {
                        let received = r[2].parse::<u64>().unwrap_or(0);
                        let total = r[3].parse::<u64>().unwrap_or(0);
                        out.push(BrowserDownload { source: browser.into(), current_path: r[0].clone(), target_path: r[1].clone(), received, total });
                    }
                }
            }
        }
    }
    let _ = fs::remove_file(&tmp);
    out
}

/// Inspect `dir` for an active browser download (enriched with Chromium metadata!) or a file completed in the last 15s.
pub fn scan_recent(dir: &Path, now: SystemTime) -> Option<Download> {
    let rd = fs::read_dir(dir).ok()?;
    let mut best_active: Option<(SystemTime, Download)> = None;
    let mut best_done: Option<(SystemTime, Download)> = None;
    for entry in rd.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else { continue };
        let low = name.to_ascii_lowercase();
        if name.starts_with('.') || low == "desktop.ini" || low.ends_with(".tmp") {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        let Ok(mtime) = meta.modified() else { continue };
        let age = now.duration_since(mtime).unwrap_or(Duration::MAX);
        if is_temp_download(name) {
            if age <= Duration::from_secs(120) {
                let d =
                    Download { name: clean_display_name(name), source: "Downloads".into(), path: path.to_string_lossy().into_owned(), bytes: meta.len(), total_bytes: 0, speed_bps: 0, active: true };
                if best_active.as_ref().is_none_or(|(t, _)| mtime > *t) {
                    best_active = Some((mtime, d));
                }
            }
        } else if age <= Duration::from_secs(15) && meta.len() > 0 {
            let d = Download { name: name.to_string(), source: "Downloads".into(), path: path.to_string_lossy().into_owned(), bytes: meta.len(), total_bytes: meta.len(), speed_bps: 0, active: false };
            if best_done.as_ref().is_none_or(|(t, _)| mtime > *t) {
                best_done = Some((mtime, d));
            }
        }
    }
    if let Some((_, mut active)) = best_active {
        // Enrich with real filename, browser source & total_bytes from Chrome/Edge/Brave SQLite History!
        let browser_dls = read_chromium_active();
        if let Some(m) = browser_dls.iter().find(|b| b.current_path.eq_ignore_ascii_case(&active.path)).or_else(|| browser_dls.first()) {
            if let Some(real_name) = Path::new(&m.target_path).file_name().and_then(|s| s.to_str()).filter(|s| !s.is_empty()) {
                active.name = real_name.to_string();
            }
            active.source = m.source.clone();
            active.bytes = active.bytes.max(m.received);
            active.total_bytes = m.total;
        }
        return Some(active);
    }
    best_done.map(|(_, d)| d)
}

/// Watch `dir` on a background thread: sleeps at 0% CPU when idle, polls every 500ms only while a download is active.
pub fn watch(dir: String, post: Post<Option<Download>>) {
    crate::util::thread("downloads-watch", move || {
        let path = Path::new(&dir);
        if !path.is_dir() {
            return;
        }
        let wide = HSTRING::from(&dir);
        let h = unsafe { FindFirstChangeNotificationW(&wide, false, FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_SIZE) };
        let Ok(handle) = h else { return };
        if handle == INVALID_HANDLE_VALUE {
            return;
        }
        let mut last: Option<Download> = None;
        let mut last_sample: Option<(String, u64, Instant)> = None;
        loop {
            let is_active = last.as_ref().is_some_and(|d| d.active);
            let timeout = if is_active { 500 } else { INFINITE };
            let wait = unsafe { WaitForSingleObject(handle, timeout) };
            if wait != WAIT_OBJECT_0 && wait != WAIT_TIMEOUT {
                break;
            }
            if wait == WAIT_OBJECT_0 {
                std::thread::sleep(Duration::from_millis(180));
                if unsafe { FindNextChangeNotification(handle) }.is_err() {
                    break;
                }
            }
            let mut next = scan_recent(path, SystemTime::now());
            if let Some(d) = &mut next {
                let now_i = Instant::now();
                if d.active {
                    if let Some((prev_p, prev_b, prev_t)) = &last_sample {
                        let dt = now_i.saturating_duration_since(*prev_t).as_secs_f64();
                        if prev_p == &d.path && d.bytes > *prev_b && dt > 0.05 {
                            d.speed_bps = ((d.bytes - *prev_b) as f64 / dt) as u64;
                        }
                    }
                    last_sample = Some((d.path.clone(), d.bytes, now_i));
                } else {
                    last_sample = None;
                }
            } else {
                last_sample = None;
            }
            if next != last {
                last = next.clone();
                post(next);
            }
        }
        let _ = unsafe { FindCloseChangeNotification(handle) };
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_active_and_completed_downloads() {
        let tmp = std::env::temp_dir().join(format!("hobabi-dl-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let part = tmp.join("archive.zip.crdownload");
        fs::write(&part, b"1234567890").unwrap();
        let active = scan_recent(&tmp, SystemTime::now()).unwrap();
        assert!(active.active);
        assert_eq!(active.bytes, 10);

        fs::remove_file(&part).unwrap();
        let done_path = tmp.join("archive.zip");
        fs::write(&done_path, b"12345678901234").unwrap();
        let done = scan_recent(&tmp, SystemTime::now()).unwrap();
        assert!(!done.active);
        assert_eq!(done.name, "archive.zip");
        assert_eq!(done.percent(), Some(100));

        let _ = fs::remove_dir_all(&tmp);
    }
}
