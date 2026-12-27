//! Zero-CPU-idle Windows Downloads folder watcher (detects active & just-finished downloads).
use crate::Post;
use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime};
use windows::core::HSTRING;
use windows::Win32::Foundation::{INVALID_HANDLE_VALUE, WAIT_OBJECT_0};
use windows::Win32::Storage::FileSystem::{FindCloseChangeNotification, FindFirstChangeNotificationW, FindNextChangeNotification, FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_SIZE};
use windows::Win32::System::Threading::{WaitForSingleObject, INFINITE};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Download {
    pub name: String,
    pub path: String,
    pub bytes: u64,
    /// Estimated live transfer speed in bytes/sec while active.
    pub speed_bps: u64,
    /// True while a browser temp file (`.crdownload`, `.part`, `.opdownload`) is actively growing.
    pub active: bool,
}

fn is_uuid_tmp(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    if !low.ends_with(".tmp") {
        return false;
    }
    let stem = &low[..low.len() - 4];
    // Skip browser internal GUID `.tmp` files like `3e17fce9-30a4-4b6d-bb70-...tmp`
    stem.len() >= 32 && stem.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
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

/// Inspect `dir` for an active browser download or a file completed in the last 15 seconds.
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
        if name.starts_with('.') || name.eq_ignore_ascii_case("desktop.ini") || is_uuid_tmp(name) || name.to_ascii_lowercase().ends_with(".tmp") {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        let Ok(mtime) = meta.modified() else { continue };
        let age = now.duration_since(mtime).unwrap_or(Duration::MAX);
        if is_temp_download(name) {
            if age <= Duration::from_secs(120) {
                let d = Download { name: clean_display_name(name), path: path.to_string_lossy().into_owned(), bytes: meta.len(), speed_bps: 0, active: true };
                if best_active.as_ref().is_none_or(|(t, _)| mtime > *t) {
                    best_active = Some((mtime, d));
                }
            }
        } else if age <= Duration::from_secs(15) && meta.len() > 0 {
            let d = Download { name: name.to_string(), path: path.to_string_lossy().into_owned(), bytes: meta.len(), speed_bps: 0, active: false };
            if best_done.as_ref().is_none_or(|(t, _)| mtime > *t) {
                best_done = Some((mtime, d));
            }
        }
    }
    best_active.or(best_done).map(|(_, d)| d)
}

/// Watch `dir` on a background thread using `FindFirstChangeNotificationW` (0% idle CPU).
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
        let mut last_sample: Option<(String, u64, std::time::Instant)> = None;
        loop {
            let wait = unsafe { WaitForSingleObject(handle, INFINITE) };
            if wait != WAIT_OBJECT_0 {
                break;
            }
            // Coalesce burst writes briefly.
            std::thread::sleep(Duration::from_millis(250));
            let mut next = scan_recent(path, SystemTime::now());
            if let Some(d) = &mut next {
                let now_i = std::time::Instant::now();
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
            }
            if next != last {
                last = next.clone();
                post(next);
            }
            if unsafe { FindNextChangeNotification(handle) }.is_err() {
                break;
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
        assert_eq!(active.name, "archive.zip");
        assert_eq!(active.bytes, 10);

        fs::remove_file(&part).unwrap();
        let done_path = tmp.join("archive.zip");
        fs::write(&done_path, b"12345678901234").unwrap();
        let done = scan_recent(&tmp, SystemTime::now()).unwrap();
        assert!(!done.active);
        assert_eq!(done.name, "archive.zip");
        assert_eq!(done.bytes, 14);

        let _ = fs::remove_dir_all(&tmp);
    }
}
