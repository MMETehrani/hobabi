//! Automatic offline categorization of installed Windows apps, with user overrides and usage sorting.
use std::collections::{BTreeMap, HashMap};

/// Built-in Start category names, in display order.
pub const ALL: &[&str] = &["Develop", "AI", "Browsers", "Social", "Creative", "Office", "Media", "Games", "Network", "Utilities", "Other"];

pub struct AppMeta<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub target: &'a str,
}

const RULES: &[(&str, &[&str])] = &[
    (
        "AI",
        &[
            "chatgpt",
            "claude",
            "gemini",
            "antigravity",
            "ollama",
            "openwhispr",
            "openbot",
            "hermes",
            "zcode",
            "lm studio",
            "copilot",
            "perplexity",
            "codex",
            "handy",
            "translumo",
            "lalal.ai",
            "midjourney",
            "jan.ai",
        ],
    ),
    ("Browsers", &["google chrome", "chrome", "msedge", "microsoft edge", "firefox", "brave", "opera", "vivaldi", "zen", "comet", "tor browser", "waterfox", "librewolf", "chromium", "floorp"]),
    (
        "Games",
        &[
            "steam",
            "epic games",
            "ubisoft",
            "ea app",
            "battle.net",
            "gog galaxy",
            "xbox",
            "game bar",
            "bluestacks",
            "mumuplayer",
            "wemod",
            "wand",
            "r2modman",
            "paradox",
            "chess",
            "croissant",
            "solitaire",
            "g hub",
            "lghub",
            "razer",
            "redragon",
            "signalrgb",
            "afterburner",
            "rivatuner",
            "nvidia",
            "forza",
            "counter-strike",
            "among us",
            "buckshot",
            "risk global",
            "playnite",
            "retroarch",
            "minecraft",
            "riot",
            "valorant",
            "roblox",
        ],
    ),
    (
        "Develop",
        &[
            "visual studio",
            "vscode",
            "cursor",
            "android studio",
            "intellij",
            "pycharm",
            "webstorm",
            "goland",
            "rider",
            "clion",
            "datagrip",
            "phpstorm",
            "eclipse",
            "netbeans",
            "terminal",
            "powershell",
            "cmd.exe",
            "command prompt",
            "git bash",
            "git gui",
            "git cmd",
            "github",
            "docker",
            "vmware",
            "virtualbox",
            "hyper-v",
            "wsl",
            "ubuntu",
            "debian",
            "kali",
            "postgres",
            "pgadmin",
            "psql",
            "mysql",
            "mongodb",
            "redis",
            "sqlite",
            "dbeaver",
            "python",
            "idle (",
            "node.js",
            "anaconda",
            "jupyter",
            "spyder",
            "postman",
            "insomnia",
            "termius",
            "putty",
            "winscp",
            "filezilla",
            "hxd",
            "process hacker",
            "pe viewer",
            "inno setup",
            "packet tracer",
            "wireshark",
            "fiddler",
            "linear",
            "posthog",
            "winui",
            "wpf gallery",
            "community toolkit",
            "raspberry pi",
            "dyad",
            "opencode",
            "clink",
            "oh my posh",
            "autohotkey",
            "rustyfiles",
            "filee",
            "hex",
            "nilesoft",
            "blend for",
            "windows software development",
            "windows app cert",
            "gpuview",
            "performance analyzer",
            "performance recorder",
            "application verifier",
            "qt linguist",
            "java",
            "splunk",
            "odbc",
            "stack builder",
            "console",
        ],
    ),
    (
        "Social",
        &[
            "telegram",
            "whatsapp",
            "discord",
            "eitaa",
            "slack",
            "teams",
            "zoom",
            "skype",
            "signal",
            "viber",
            "outlook",
            "thunderbird",
            "phone link",
            "yourphone",
            "offgap",
            "muse",
            "goyak",
            "bale",
            "rubika",
            "messenger",
            "instagram",
            "element",
        ],
    ),
    (
        "Creative",
        &[
            "photoshop",
            "premiere",
            "after effects",
            "illustrator",
            "indesign",
            "lightroom",
            "adobe",
            "figma",
            "affinity",
            "blender",
            "krita",
            "gimp",
            "inkscape",
            "sketchbook",
            "clip studio",
            "concepts",
            "penup",
            "paint",
            "camtasia",
            "obs studio",
            "audacity",
            "davinci",
            "capcut",
            "clipchamp",
            "handbrake",
            "fontbase",
            "open design",
            "canva",
            "airpen",
            "epic pen",
            "markeron",
            "snipping tool",
            "screensketch",
            "photos",
            "camera",
            "sound recorder",
            "iriun",
            "unity",
            "unreal",
            "godot",
            "aseprite",
            "fl studio",
            "ableton",
        ],
    ),
    (
        "Office",
        &[
            "word",
            "excel",
            "powerpoint",
            "onenote",
            "office",
            "libreoffice",
            "spreadsheet",
            "notion",
            "obsidian",
            "sticky notes",
            "journal",
            "microsoft loop",
            "whiteboard",
            "ink workspace",
            "notepad",
            "markury",
            "trello",
            "to do",
            "todos",
            "google tasks",
            "calendar",
            "clock",
            "alarms",
            "calculator",
            "taaghche",
            "fidibo",
            "updf",
            "acrobat",
            "foxit",
            "sumatra",
            "kindle",
            "calibre",
            "samsung notes",
            "onedrive",
            "چسبدونی",
            "cards",
            "logseq",
            "joplin",
            "evernote",
            "todoist",
            "ticktick",
            "anytype",
        ],
    ),
    (
        "Media",
        &[
            "spotify",
            "apple music",
            "media player",
            "zunemusic",
            "vlc",
            "potplayer",
            "aimp",
            "rise media",
            "spotplayer",
            "mp3tag",
            "boom 3d",
            "bitchord",
            "nora",
            "netflix",
            "prime video",
            "disney",
            "youtube",
            "plex",
            "kodi",
            "foobar",
            "musicbee",
            "mpc-hc",
            "mpv",
            "stremio",
            "audioconverter",
            "tageditor",
        ],
    ),
    (
        "Network",
        &[
            "vpn",
            "v2ray",
            "hiddify",
            "nekobox",
            "oblivion",
            "proxifier",
            "cloudflare",
            "warp",
            "windscribe",
            "begzar",
            "shecan",
            "betternet",
            "zerotier",
            "torcontrol",
            "download manager",
            "idm",
            "qbittorrent",
            "utorrent",
            "transmission",
            "remote desktop",
            "anydesk",
            "teamviewer",
            "rustdesk",
            "pc remote",
            "spacedesk",
            "localsend",
            "syncthing",
            "quick assist",
            "connectivity",
            "tailscale",
            "wireguard",
            "clash",
            "sing-box",
            "amnezia",
            "outline",
            "wireless display",
        ],
    ),
    (
        "Utilities",
        &[
            "file explorer",
            "windows.explorer",
            "settings",
            "control panel",
            "task manager",
            "powertoys",
            "winrar",
            "7-zip",
            "everything",
            "easeus",
            "diskgenius",
            "disk cleanup",
            "defragment",
            "registry editor",
            "regedit",
            "services",
            "event viewer",
            "resource monitor",
            "performance monitor",
            "system information",
            "system configuration",
            "computer management",
            "component services",
            "task scheduler",
            "local security",
            "firewall",
            "windows security",
            "microsoft store",
            "windowsstore",
            "lenovo",
            "samsung",
            "galaxy",
            "wintoys",
            "pc manager",
            "dropshelf",
            "fluentflyout",
            "fences",
            "custom desktop",
            "command palette",
            "پالت فرمان",
            "magnifier",
            "narrator",
            "character map",
            "on-screen keyboard",
            "live captions",
            "voice access",
            "steps recorder",
            "feedback hub",
            "get help",
            "get started",
            "windows backup",
            "recovery drive",
            "memory diagnostic",
            "click to do",
            "power automate",
            "print management",
            "printer",
            "iscsi",
            "weather",
            "news",
            "silverlight",
            "graphic tablet",
            "adoos",
            "windows tools",
            "administrative",
            "rundialog",
            "run",
        ],
    ),
];

fn target_tail(target: &str) -> String {
    let mut parts = target.rsplit(['\\', '/']).filter(|s| !s.is_empty());
    let file = parts.next().unwrap_or("");
    let parent = parts.next().unwrap_or("");
    format!("{parent} {file}")
}

/// Determine the category of one installed app, honoring explicit user overrides first.
pub fn classify(app: &AppMeta<'_>, overrides: &BTreeMap<String, String>) -> String {
    if let Some(custom) = overrides.get(app.id).map(|s| s.trim()).filter(|s| !s.is_empty()) {
        return custom.to_string();
    }
    let id_low = app.id.to_lowercase();
    if id_low.starts_with("steam:") {
        return "Games".into();
    }
    let name_low = app.name.to_lowercase();
    let tail_low = target_tail(app.target).to_lowercase();
    let hay = format!("{name_low} {id_low} {tail_low}");

    // Avoid false match on "zen" inside unrelated words like "citizen" or "frozen", and "run" inside words.
    for (cat, keys) in RULES {
        for &k in *keys {
            let matched = if k == "zen" || k == "run" || k == "hex" || k == "word" || k == "mail" || k == "news" {
                name_low == k || name_low.split(|c: char| !c.is_alphanumeric()).any(|w| w == k)
            } else if k == "chrome" {
                // Chrome PWAs have `Chrome._crx_...` as ID — don't classify Google Tasks as a Browser!
                name_low.contains("chrome") || id_low == "chrome"
            } else {
                hay.contains(k)
            };
            if matched {
                return (*cat).to_string();
            }
        }
    }
    "Other".into()
}

/// Group apps into ordered visible categories `(category_name, app_ids)`.
/// Within each category, apps with higher usage (`usage_rank`, lower index = more used) come first.
pub fn group<'a>(apps: &'a [AppMeta<'a>], overrides: &BTreeMap<String, String>, hidden: &[String], usage_rank: &HashMap<String, usize>) -> Vec<(String, Vec<&'a str>)> {
    let mut buckets: BTreeMap<String, Vec<(&'a str, &'a str)>> = BTreeMap::new();
    for app in apps {
        let cat = classify(app, overrides);
        if hidden.iter().any(|h| h.eq_ignore_ascii_case(&cat)) {
            continue;
        }
        buckets.entry(cat).or_default().push((app.id, app.name));
    }

    let mut order: Vec<String> = ALL.iter().map(|s| (*s).to_string()).collect();
    let mut extras: Vec<String> = buckets.keys().filter(|k| !order.iter().any(|o| o.eq_ignore_ascii_case(k))).cloned().collect();
    extras.sort();
    // Insert any custom user categories right before "Other".
    if let Some(pos) = order.iter().position(|c| c == "Other") {
        for (i, ex) in extras.into_iter().enumerate() {
            order.insert(pos + i, ex);
        }
    } else {
        order.extend(extras);
    }

    let mut out = vec![];
    for cat in order {
        let Some(mut list) = buckets.remove(&cat) else { continue };
        list.sort_by(|a, b| {
            let ra = usage_rank.get(a.0).copied().unwrap_or(usize::MAX);
            let rb = usage_rank.get(b.0).copied().unwrap_or(usize::MAX);
            ra.cmp(&rb).then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase()))
        });
        out.push((cat, list.into_iter().map(|(id, _)| id).collect()));
    }
    out
}

/// Count apps in every built-in category (ignoring `hidden`) for Settings display.
pub fn counts(apps: &[AppMeta<'_>], overrides: &BTreeMap<String, String>) -> BTreeMap<String, usize> {
    let mut map = BTreeMap::new();
    for app in apps {
        *map.entry(classify(app, overrides)).or_insert(0) += 1;
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_common_windows_persian_and_ai_apps_accurately() {
        let none = BTreeMap::new();
        let c = |id, name, target| classify(&AppMeta { id, name, target }, &none);
        assert_eq!(c("Microsoft.VisualStudioCode", "Visual Studio Code", ""), "Develop");
        assert_eq!(c("Claude_pzs8sxrjxfjjc!Claude", "Claude", ""), "AI");
        assert_eq!(c("Chrome", "Google Chrome", ""), "Browsers");
        assert_eq!(c("Chrome._crx_okhfeehhilckndoboggdkcebmo", "Google Tasks", ""), "Office");
        assert_eq!(c("SEitaa.EitaaDesktop", "Eitaa", ""), "Social");
        assert_eq!(c("com.squirrel.Figma.Figma", "Figma", ""), "Creative");
        assert_eq!(c("steam://rungameid/730", "Counter-Strike 2", ""), "Games");
        assert_eq!(c("C:\\v2rayN.exe", "v2rayN", ""), "Network");
        assert_eq!(c("Microsoft.Windows.Explorer", "File Explorer", ""), "Utilities");
        assert_eq!(c("custom.unknown.app", "MyRandomTool", ""), "Other");
    }

    #[test]
    fn user_override_hidden_categories_and_usage_ranking_work() {
        let apps = [
            AppMeta { id: "a1", name: "Alpha Unknown", target: "" },
            AppMeta { id: "vs", name: "Visual Studio Code", target: "" },
            AppMeta { id: "term", name: "Terminal", target: "" },
            AppMeta { id: "edge", name: "Microsoft Edge", target: "" },
        ];
        let mut overrides = BTreeMap::new();
        overrides.insert("a1".into(), "Develop".into());
        let hidden = vec!["Browsers".into()];
        let mut rank = HashMap::new();
        rank.insert("term".into(), 0);
        rank.insert("vs".into(), 1);

        let grouped = group(&apps, &overrides, &hidden, &rank);
        assert_eq!(grouped.len(), 1);
        assert_eq!(grouped[0].0, "Develop");
        assert_eq!(grouped[0].1, vec!["term", "vs", "a1"]);
    }
}
