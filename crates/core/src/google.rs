//! Pure Google OAuth 2.0 (PKCE), Google Calendar API v3, and Google Tasks API v1 helpers.
use crate::date::{Date, DAY};
use crate::ics::Event;
use crate::search::encode;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const AUTH_ENDPOINT: &str = "https://accounts.google.com/o/oauth2/v2/auth";
pub const TOKEN_ENDPOINT: &str = "https://oauth2.googleapis.com/token";
pub const SCOPES: &str = "https://www.googleapis.com/auth/calendar.events https://www.googleapis.com/auth/tasks";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoogleTask {
    pub id: String,
    pub title: String,
    pub done: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tokens {
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: String,
    /// UTC Unix seconds when `access_token` expires.
    pub expires_at: i64,
}

impl Tokens {
    pub fn to_bytes(&self) -> Result<Vec<u8>, String> {
        serde_json::to_vec(self).map_err(|e| e.to_string())
    }
    pub fn from_bytes(b: &[u8]) -> Option<Self> {
        serde_json::from_slice(b).ok()
    }
}

/// Parse Google OAuth token endpoint JSON into `(access_token, refresh_token, expires_in_secs)`.
pub fn parse_token_response(raw: &str) -> Result<(String, Option<String>, i64), String> {
    let v: Value = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    let access = v.get("access_token").and_then(Value::as_str).ok_or("No access token")?.to_string();
    let refresh = v.get("refresh_token").and_then(Value::as_str).map(str::to_string);
    let expires = v.get("expires_in").and_then(Value::as_i64).unwrap_or(3600);
    Ok((access, refresh, expires))
}

/// Parse the `id` returned when creating a Google Task.
pub fn parse_created_task_id(raw: &str) -> String {
    serde_json::from_str::<Value>(raw).ok().and_then(|v| v.get("id").and_then(Value::as_str).map(str::to_string)).unwrap_or_default()
}

/// URL-safe Base64 without padding (RFC 4648 §5), used for PKCE verifier & challenge.
pub fn base64url(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 63) as usize] as char);
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 63) as usize] as char);
        }
    }
    out
}

pub fn form_encode(pairs: &[(&str, &str)]) -> String {
    pairs.iter().map(|(k, v)| format!("{}={}", encode(k), encode(v))).collect::<Vec<_>>().join("&")
}

/// Build the Google OAuth 2.0 consent URL with PKCE S256 and offline refresh token access.
pub fn auth_url(client_id: &str, redirect_uri: &str, challenge: &str, state: &str) -> String {
    let q = form_encode(&[
        ("client_id", client_id),
        ("redirect_uri", redirect_uri),
        ("response_type", "code"),
        ("scope", SCOPES),
        ("code_challenge", challenge),
        ("code_challenge_method", "S256"),
        ("state", state),
        ("access_type", "offline"),
        ("prompt", "consent"),
    ]);
    format!("{AUTH_ENDPOINT}?{q}")
}

fn percent_decode(s: &str) -> String {
    let mut out = Vec::with_capacity(s.len());
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'+' {
            out.push(b' ');
            i += 1;
        } else if b[i] == b'%' && i + 2 < b.len() {
            if let Some(v) = std::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(v);
                i += 3;
                continue;
            }
            out.push(b[i]);
            i += 1;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Parse the HTTP request line of the loopback OAuth callback (`GET /?code=...&state=... HTTP/1.1`).
pub fn parse_callback(request_line: &str) -> Result<(String, String), String> {
    let target = request_line.split_whitespace().nth(1).ok_or_else(|| "Invalid callback".to_string())?;
    let query = target.split_once('?').map(|(_, q)| q).unwrap_or("");
    let (mut code, mut state, mut err) = (None, None, None);
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            match k {
                "code" => code = Some(percent_decode(v)),
                "state" => state = Some(percent_decode(v)),
                "error" => err = Some(percent_decode(v)),
                _ => {}
            }
        }
    }
    if let Some(e) = err {
        return Err(e);
    }
    match (code, state) {
        (Some(c), Some(s)) if !c.is_empty() && !s.is_empty() => Ok((c, s)),
        _ => Err("Missing authorization code".into()),
    }
}

/// Parse RFC 3339 timestamp (`2026-12-26T09:30:00Z` or `2026-12-26T13:00:00+03:30`) into UTC Unix seconds.
pub fn rfc3339_to_utc(s: &str) -> Option<i64> {
    let (date_s, rest) = s.trim().split_once('T')?;
    let date = Date::parse(date_s)?;
    let (time_part, tz_offset) = if let Some(t) = rest.strip_suffix('Z').or_else(|| rest.strip_suffix('z')) {
        (t, 0i64)
    } else if let Some(pos) = rest.rfind(['+', '-']) {
        let sign = if &rest[pos..pos + 1] == "-" { -1i64 } else { 1i64 };
        let tz = &rest[pos + 1..];
        let (th, tm) = tz.split_once(':')?;
        let off = sign * (th.parse::<i64>().ok()? * 3600 + tm.parse::<i64>().ok()? * 60);
        (&rest[..pos], off)
    } else {
        return None;
    };
    let time_part = time_part.split('.').next().unwrap_or(time_part);
    let mut p = time_part.split(':');
    let h: i64 = p.next()?.parse().ok()?;
    let m: i64 = p.next()?.parse().ok()?;
    let sec: i64 = p.next().unwrap_or("0").parse().ok()?;
    Some(date.days() * DAY + h * 3600 + m * 60 + sec - tz_offset)
}

/// Format UTC Unix seconds as RFC 3339 (`2026-12-26T09:30:00Z`).
pub fn utc_to_rfc3339(secs: i64) -> String {
    let d = Date::of(secs);
    let rem = secs.rem_euclid(DAY);
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", d.y, d.m, d.d, rem / 3600, (rem / 60) % 60, rem % 60)
}

/// Parse Google Calendar API v3 `events.list` JSON into Smooth's `ics::Event` list.
pub fn parse_calendar_events(body: &str, to_local: &impl Fn(i64) -> i64) -> Vec<Event> {
    let Ok(v) = serde_json::from_str::<Value>(body) else { return vec![] };
    let Some(items) = v.get("items").and_then(Value::as_array) else { return vec![] };
    let mut out = vec![];
    for item in items {
        if item.get("status").and_then(Value::as_str) == Some("cancelled") {
            continue;
        }
        let title = item.get("summary").and_then(Value::as_str).unwrap_or("").trim().to_string();
        if title.is_empty() {
            continue;
        }
        let place = item.get("location").and_then(Value::as_str).unwrap_or("").trim().to_string();
        let Some(start_obj) = item.get("start") else { continue };
        let end_obj = item.get("end");
        if let Some(d_str) = start_obj.get("date").and_then(Value::as_str) {
            let Some(sd) = Date::parse(d_str) else { continue };
            let ed = end_obj.and_then(|e| e.get("date")).and_then(Value::as_str).and_then(Date::parse).unwrap_or_else(|| sd.add(1));
            out.push(Event { title, place, start: sd.at(0), end: ed.at(0), all_day: true });
        } else if let Some(dt_str) = start_obj.get("dateTime").and_then(Value::as_str) {
            let Some(s_utc) = rfc3339_to_utc(dt_str) else { continue };
            let e_utc = end_obj.and_then(|e| e.get("dateTime")).and_then(Value::as_str).and_then(rfc3339_to_utc).unwrap_or(s_utc + 3600);
            out.push(Event { title, place, start: to_local(s_utc), end: to_local(e_utc), all_day: false });
        }
    }
    out.sort_by(|a, b| a.start.cmp(&b.start).then(a.title.cmp(&b.title)));
    out
}

/// Parse Google Tasks API v1 `tasks.list` JSON into `GoogleTask` items.
pub fn parse_tasks(body: &str) -> Vec<GoogleTask> {
    let Ok(v) = serde_json::from_str::<Value>(body) else { return vec![] };
    let Some(items) = v.get("items").and_then(Value::as_array) else { return vec![] };
    items
        .iter()
        .filter(|i| !i.get("deleted").and_then(Value::as_bool).unwrap_or(false))
        .filter_map(|i| {
            let id = i.get("id").and_then(Value::as_str)?.to_string();
            let title = i.get("title").and_then(Value::as_str).unwrap_or("").trim().to_string();
            if title.is_empty() {
                return None;
            }
            let done = i.get("status").and_then(Value::as_str) == Some("completed");
            Some(GoogleTask { id, title, done })
        })
        .collect()
}

pub fn build_calendar_event_json(title: &str, start_utc: i64, end_utc: i64) -> String {
    json!({
        "summary": title,
        "start": { "dateTime": utc_to_rfc3339(start_utc) },
        "end": { "dateTime": utc_to_rfc3339(end_utc.max(start_utc + 1800)) },
    })
    .to_string()
}

pub fn build_task_json(title: &str, done: bool) -> String {
    json!({
        "title": title,
        "status": if done { "completed" } else { "needsAction" },
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_base64url_and_callback_parse() {
        assert_eq!(base64url(b"hello world"), "aGVsbG8gd29ybGQ");
        let url = auth_url("cid", "http://127.0.0.1:9999/cb", "chal", "st123");
        assert!(url.contains("client_id=cid") && url.contains("code_challenge=chal") && url.contains("access_type=offline"));
        let (c, s) = parse_callback("GET /cb?state=st123&code=4%2F0AfJoh HTTP/1.1").unwrap();
        assert_eq!((c.as_str(), s.as_str()), ("4/0AfJoh", "st123"));
        assert_eq!(parse_callback("GET /cb?error=access_denied HTTP/1.1"), Err("access_denied".into()));
    }

    #[test]
    fn rfc3339_round_trip_and_offset() {
        let u = rfc3339_to_utc("2026-12-26T09:30:00Z").unwrap();
        assert_eq!(utc_to_rfc3339(u), "2026-12-26T09:30:00Z");
        let ir = rfc3339_to_utc("2026-12-26T13:00:00+03:30").unwrap();
        assert_eq!(ir, u);
    }

    #[test]
    fn parses_calendar_events_and_tasks() {
        let cal_json = r#"{
            "items": [
                {"summary": "Standup", "location": "Meet", "start": {"dateTime": "2026-12-26T09:00:00Z"}, "end": {"dateTime": "2026-12-26T09:30:00Z"}},
                {"summary": "Holiday", "start": {"date": "2026-12-27"}, "end": {"date": "2026-12-28"}},
                {"summary": "Cancelled", "status": "cancelled", "start": {"date": "2026-12-27"}}
            ]
        }"#;
        let evs = parse_calendar_events(cal_json, &|x| x);
        assert_eq!(evs.len(), 2);
        assert_eq!(evs[0].title, "Standup");
        assert!(!evs[0].all_day);
        assert_eq!(evs[1].title, "Holiday");
        assert!(evs[1].all_day);

        let tasks_json = r#"{
            "items": [
                {"id": "t1", "title": "خرید کتاب", "status": "needsAction"},
                {"id": "t2", "title": "ارسال ایمیل", "status": "completed"},
                {"id": "t3", "title": "Deleted", "deleted": true}
            ]
        }"#;
        let tasks = parse_tasks(tasks_json);
        assert_eq!(tasks.len(), 2);
        assert_eq!((tasks[0].title.as_str(), tasks[0].done), ("خرید کتاب", false));
        assert_eq!((tasks[1].title.as_str(), tasks[1].done), ("ارسال ایمیل", true));
    }
}
