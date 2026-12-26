<p align="center"><img src="docs/images/banner.webp" width="100%" alt="The bar over three wallpapers: its glass takes their colours while the pill shows music, a message and the volume"></p>
<h1 align="center">Smooth Pro</h1>
<p align="center">A power-user fork of <a href="https://github.com/fursonek/smooth">Smooth</a> — a native Rust Windows 11 shell with floating glass islands, macOS-style Dock physics, Windows 11/iOS Start &amp; App Library, Jalali/Dual calendar, Google Calendar &amp; Tasks, and a dedicated Notifications center.</p>

![Dark theme: quick settings, home panel and Start above the bar](docs/images/dark.jpg)

Smooth Pro builds directly on top of [fursonek/smooth](https://github.com/fursonek/smooth), keeping everything that makes Smooth special — **single native Rust binary**, **Windows Composition GPU animations**, **near-zero idle CPU**, and the **crash-safe taskbar guard process** — while adding deeply polished everyday productivity features, motion physics, and Persian/Jalali support.

> **Upstream credit:** Built on [fursonek/smooth](https://github.com/fursonek/smooth) (v0.5.0). `smooth --try` always runs safely beside the Windows taskbar without replacing it.

## What's New in Smooth Pro

### Start Menu, Folders & App Library
- **Live GPU spring reordering** for pinned apps, folders, and folder popups — tiles glide smoothly across rows and columns on Windows Composition instead of snapping.
- **Buttonless Windows 11 folder gestures:** drag an app onto the **center** of another app to create a folder with live preview, drag to the **side edges** to reorder, click a folder's title to **rename inline**, and drag the last app out to auto-dissolve the folder.
- **Shared-element morphing popups:** folders and App Library pods morph smoothly into centered frosted glass popups, with layered right-click menus (`Pin/Unpin`, `Category`, `Remove from folder`) that stay open on top without dismissing the popup.
- **Auto-categorized App Library (`Tab`):** iOS/VisionOS-style borderless glass pods with automatic app classification, per-app category overrides, hidden-category toggles, and configurable grid columns (`6–10`), popup columns (`3–6`), icon sizes, Most Used shelf, and JSON layout import.
- **Floating Phone Link companion panel beside Start** *(inspired by Windows 11, based on [fursonek/smooth#538](https://github.com/fursonek/smooth/pull/538))*: slides out from behind Start as its own frosted glass island with liquid spring physics, collapsible via the phone button next to Start's search bar; shows your connected phone, battery, Bluetooth status, vertical quick actions (Messages, Calls, Photos, Send files, Phone screen), and recent activity with zero background polling.

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/images/pro/start-phone.png" alt="Minimal borderless Start menu with Phone Link companion panel" width="100%">
      <br><sub><b>Start Menu + Phone Link Companion</b> — borderless pills, folders &amp; live phone card</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/images/pro/start-library.png" alt="Auto-categorized App Library glass pods" width="100%">
      <br><sub><b>App Library (Tab)</b> — auto-categorized frosted glass pods</sub>
    </td>
  </tr>
</table>

<p align="center">
  <img src="docs/images/pro/folder-pop.png" alt="Buttonless morphing folder popup with inline rename" width="52%">
  <br><sub><b>Morphing Folder Popup</b> — click title to rename live, drag apps in or out</sub>
</p>

### macOS-Grade Dock & Bar Islands
- **True Apple cosine-bell Dock magnification** with zero-overlap horizontal push, synchronized dock & neighbor glass expansion, and a continuous magnification strength slider.
- **Desktop expand mode:** optionally enlarges only the Apps dock when all windows are minimized.
- **Reactive Recycle Bin & Downloads:** optional Recycle Bin icon on the bar supporting **drag-and-drop to trash**, right-click empty, and a zero-CPU kernel watcher that plays a gulp/bounce animation whenever files are deleted anywhere in Windows, plus an optional Downloads folder shortcut.
- **Recent unpinned apps:** optionally suggests up to 3 recently used unpinned apps on the bar (macOS style).
- **Bluetooth battery ring:** shows a live circular battery ring around a headphone icon right on the Status island whenever a Bluetooth audio device reports battery, with warning colors on low charge and click-through to Bluetooth settings.

### Dedicated Notifications Island & `Win+N`
- **Standalone Notifications island** with stacked sender avatars, unread badge, live unclipped toast banner expansion, and morphing full-height panel (`Win+N`).
- **Inline previews & quick actions:** attached notification images display immediately inside cards, every card has a clean top-aligned timestamp and one-click **Mark as read (`✓`)**, and clicking expands full text, larger media, `Open`, native toast action buttons, and `Copy`.
- **Fast polling (`300ms`)** for snappy notification sync without busy-looping.

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/images/pro/notifications.png" alt="Dedicated Notifications panel with inline images, timestamps, and Mark as read" width="100%">
      <br><sub><b>Notifications Panel (Win+N)</b> — inline previews, Open/Copy &amp; one-click Mark as read</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/images/pro/pill-event.png" alt="Smart Pill with Apple-style live mini calendar badge and event countdown" width="85%">
      <br><sub><b>Smart Pill</b> — live calendar badge &amp; upcoming event countdown</sub>
    </td>
  </tr>
</table>

### Jalali (Persian) & Dual Calendar + Google Calendar & Tasks
- **Jalali, Dual (Jalali + Gregorian), and Gregorian** calendar modes selectable in *Settings → General*, with Persian month/weekday names and Saturday-first weeks while keeping internal dates and agenda intact.
- **Google Calendar & Google Tasks (OAuth 2.0 + PKCE):** connect your own Desktop OAuth client (tokens encrypted locally with Windows DPAPI), view color-coded events in a spacious **Calendar tab** or hourly **Timeline view**, get **10-minute event reminders**, join meetings in one click, and manage Google Tasks with expandable cards and a collapsible *Completed* section.
- **Smart Pill priority & Apple-style mini calendar badge:** shows ongoing events → next upcoming event with live countdown (`in 1h 12m`) → all-day events → greeting, paired with a crisp live day-number calendar badge.

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/images/pro/calendar-dual.png" alt="Dual Jalali and Gregorian calendar with event details and Google Meet link" width="100%">
      <br><sub><b>Dual Jalali / Gregorian Calendar</b> — color-coded events &amp; meeting join</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/images/pro/todo.png" alt="Google Tasks and local To-do with expandable cards and Completed section" width="100%">
      <br><sub><b>Google Tasks &amp; To-do</b> — expandable cards, due dates &amp; Completed fold</sub>
    </td>
  </tr>
</table>

### Clipboard (`Win+V`), Network & System Extras
- **Clipboard categories & notes:** create/manage custom categories, attach notes to any clip right inside `Win+V`, filter by category alongside `All / Pictures / Texts / Files` and pins, and search across text, categories, and notes (100% backward-compatible with `stash.json`).
- **Compact Network widget:** displays live speed graph plus persistent **Today** and **Last 24h** total download/upload traffic.
- **Power, Settings & AI limits:** adds **Hibernate** to the Power menu, keeps Settings open when clicking another window while preserving scroll position, and adds **Antigravity CLI** quota tracking alongside T3 Code, Claude Code, and Codex.
- **Curated Upstream Community Upgrades:** includes **Aero Peek & Show Desktop** ([#513](https://github.com/fursonek/smooth/pull/513)), **Keyboard Language indicator & `Win+Space`/`Alt+Shift` pill** ([#558](https://github.com/fursonek/smooth/pull/558)), **Minimized window previews & `×` close button in `Alt+Tab`** ([#488](https://github.com/fursonek/smooth/pull/488), [#574](https://github.com/fursonek/smooth/pull/574)), **Drag-and-drop files onto bar apps & hover-to-bring-forward** ([#514](https://github.com/fursonek/smooth/pull/514), [#381](https://github.com/fursonek/smooth/pull/381)), **Minimize animation toward Smooth icons** ([#371](https://github.com/fursonek/smooth/pull/371)), **Beat-synced music wave** ([#486](https://github.com/fursonek/smooth/pull/486)), **Task Manager `% Processor Utility` CPU reading** ([#511](https://github.com/fursonek/smooth/pull/511)), **`Ctrl+Win+V` Sound Mixer** ([#556](https://github.com/fursonek/smooth/pull/556)), **Click media cover/title to open player** ([#575](https://github.com/fursonek/smooth/pull/575)), **Resume power/brightness refresh** ([#560](https://github.com/fursonek/smooth/pull/560)), **Cleared notifications stay gone** ([#310](https://github.com/fursonek/smooth/pull/310)), and **Win-key mask fix under load** ([#546](https://github.com/fursonek/smooth/pull/546)).

<p align="center">
  <img src="docs/images/pro/clipboard.png" alt="Clipboard manager with custom categories, notes, and search" width="82%">
  <br><sub><b>Clipboard (Win+V)</b> — custom categories, per-item notes &amp; instant search</sub>
</p>

---

## Core Smooth Features (Inherited from Upstream)

**The bar** has one island per thing: apps, date and weather, memory, processor, disks, network, AI plan limits, GitHub
activity, screen time, wallpaper. Drag islands and apps to reorder them. Icons grow under the pointer, a file dropped on one opens in that app, windows show live
previews that can be dragged to where the window should go, a program that wants you turns amber. It appears on every
screen, at the bottom or at the top, and always in the middle, whatever is on it. It can hide by itself, always or only
while a window reaches it: touch the edge of the screen and it comes out from under the pointer, spreading to both
sides.

Rest the pointer on a window's preview to peek at it: the window itself shows where it is, and the others turn to glass until the
pointer moves on. The *Desktop* island (*Settings → Bar → Islands*) does the same for the desktop, and a click on it puts every window away
or brings them back. Turn off *Settings → Bar → Apps → Peek at windows* if you would rather not look behind the windows by pointing.

Hover over a player on the bar to play, pause or skip tracks from its window preview. Smooth shows the controls the
player offers to Windows when it can match the app to a single media session. Turn off *Settings → Home panel → Music*
to hide these controls.

**It answers to the touch.** Icons give way when pressed and hop when they open something, until its window is there. Buttons
light up from the point of the click, islands rise to meet the pointer. There is a calm style without the bounces, and
three speeds.

**The pill** in the middle shows what matters now: the music with a live sound wave, a running timer, the next event, a
notification, a volume change, a microphone or camera in use, a login code to copy. Click it and it becomes the home panel:

- player with seeking, timer and focus mode;
- stash: the last things you copied, and files you dropped on the pill, ready to be dragged out again into any program;
- to-do list, notifications, calendar. “Dentist at 3 pm tomorrow” is enough to add an event.

**What you copied** opens with <kbd>Win</kbd>+<kbd>V</kbd>: texts, links, colours, files, and pictures you can actually see.
Type to search, arrows to choose, and <kbd>Enter</kbd> puts it right where you were typing. What you use often can be kept for good.

**A screenshot** flies into the pill and waits there for a few seconds. Drag it straight into a chat or a folder, or point at it for a
closer look and draw on it. If you do nothing, it goes away by itself, and is in the list if you need it later.

![The clipboard list and a screenshot in the pill](docs/images/clipboard.jpg)

**Start and search** open with the Windows key: apps, Steam games, settings, files, sums, a few words with a meaning
of their own (`timer 10`, `yt lo-fi`, `gh rust`), and the web. A right click on an app pins it, runs it as administrator, shows where
its file is, or uninstalls it.

**Alt+Tab** shows live windows. Type to filter or press a number to jump. While holding Alt, click **×** on a window,
middle-click its preview or press Delete to close the selected window. Keep holding Alt to close more windows.

**AI plan limits** of all your accounts are one small mark on the bar, a ring for each that empties as the plan is used,
quiet until little is left. A click shows how much of every limit is left, when it starts over, and whether it will last at
this pace. The numbers come from what other programs keep on your computer: [T3 Code](https://github.com/pingdotgg/t3code)
(every account you use in it), Claude Code, Codex, or [any file or address of your own](#limits-from-anywhere).

**Agents.** If you let several of them work in T3 Code, the pill can tell you when one is done, has a question or needs your
permission, and a click opens that thread. Off until you switch it on under *Notifications*.

**Quick settings** hold Wi-Fi, Bluetooth, sound output, a volume for every app, brightness (external monitors too), power
mode, colour picker, night light, and the icons other programs keep in the notification area.

**The language of the keyboard** stands next to them when there are several. A click offers the others.

![Light theme: weather, home panel and Start](docs/images/light.jpg)

Colours follow the wallpaper. There is a dark and a light theme, English and Polish, keyboard control everywhere, names
and values for screen readers, and no movement when Windows is told to show no animations.

| Keys | |
|---|---|
| <kbd>Win</kbd> | Start and search |
| <kbd>Win</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | that app on the bar; with <kbd>Shift</kbd> a new window |
| <kbd>Win</kbd>+<kbd>A</kbd> | quick settings |
| <kbd>Win</kbd>+<kbd>N</kbd> | notifications panel |
| <kbd>Win</kbd>+<kbd>B</kbd> | focus the first notification-area icon in quick settings. Use the arrows to choose one and <kbd>Shift</kbd>+<kbd>F10</kbd> or the Menu key to open its menu |
| <kbd>Win</kbd>+<kbd>V</kbd> | what you copied, with categories &amp; notes; <kbd>Ctrl</kbd>+<kbd>Enter</kbd> copies it without pasting, <kbd>Ctrl</kbd>+<kbd>P</kbd> keeps it, <kbd>Ctrl</kbd>+<kbd>Tab</kbd> shows only pictures, texts or files |
| <kbd>Win</kbd>+<kbd>Space</kbd> | the next language of the keyboard, when there are several; with <kbd>Shift</kbd> the one before. <kbd>Alt</kbd>+<kbd>Shift</kbd> does it too, unless Windows is set to other keys |
| <kbd>Tab</kbd> (in Start) | switch between *Pinned* and *Library* |
| <kbd>Alt</kbd>+<kbd>Tab</kbd> | windows |
| middle click on an app | new window by default. Turn on *Settings → Bar → Apps → Middle-click to close an app* to close all its windows instead |
| drag a window's preview | move the window there, also to another screen; <kbd>Esc</kbd> puts it back |
| right click | menu; <kbd>Shift</kbd>+right click on a notification-area icon to pin it, unpin it or end its program |

Each of these can be handed back to Windows in the settings.

Turn on *Settings → Bar → Floating panels* to open Start, search, quick settings and other panels above the bar without moving its icons.
If the bar is at the top, panels open below it. Turn the switch off to let the islands expand again.

To show the bar on the main monitor alone, turn off *Settings → Bar → On every screen*. With a bar on every screen, *Open apps* below it chooses
whether each shows all open apps or only those with a window on that screen.

To keep a notification-area icon on the bar, open quick settings and choose *Pin icons* beside *In the background*.
You can also use *Settings → Bar → Tray icons*. Pinned icons appear together while their apps are running.
Drag the group to move it. When space runs out, select the count to see the rest in quick settings.

## Your taskbar always comes back

Replacing a part of the system is only acceptable if it can never leave you without one.

- What the taskbar was like is written down **before** it is hidden.
- A second, tiny process waits for the first. When Smooth quits, crashes or is killed, even together with its process tree, that one
  puts the taskbar back. After a crash it also starts Smooth again, unless it had been running for less than a minute.
- No system file is touched, nothing is injected into other programs, no administrator rights are needed.
- If all else fails: `smooth --restore`.

## Getting it

Build from source (requires [Rust](https://rustup.rs) and the Visual Studio C++ build tools):

```powershell
git clone https://github.com/MMETehrani/smooth-pro.git
cd smooth-pro
cargo build --release -p smooth-shell
```

The single binary is at `target\release\smooth.exe`:

```
smooth.exe --try        beside the Windows taskbar, no keys taken
smooth.exe              the real thing
smooth.exe --install    copies it to your programs, with a shortcut
```

You can also grab upstream releases from [fursonek/smooth](https://github.com/fursonek/smooth/releases/latest).

`--quit` ends it, and `--uninstall` (or *Installed apps* in Windows) removes it. Settings, to-dos and the rest live in
`%LOCALAPPDATA%\Smooth`; `config.toml` can be edited by hand.

Needs Windows 11 on x64. So far it has run on one build of Windows, 26300.

**Updates** come from inside. When there is a new version, the pill says so; a click shows what is new, and *Update now* brings
it. Smooth is back within a second or two, with a running timer still running. If the new version does not start, the old one takes its place
again. Nothing is installed without that click, and *Settings → About* has a switch to stop looking.

## What it costs

Release build, Ryzen 7 9800X3D, Radeon RX 7900 XTX, Windows 11 build 26300, December 2026:

| | |
|---|---|
| Program file | 3.6 MB, nothing beside it |
| From starting it to seeing the bar | 120–150 ms |
| Private memory, one 1080p screen | 25 MB; 36 MB after Start has shown its apps |
| Private memory, three screens | 37 MB |
| Processor while nothing is touched | 0.4–0.9 % of one core (of sixteen), with the memory, processor and disk islands on |
| The guard process | under 1 MB |

The interface sleeps between events, and the compositor moves things at the refresh rate of each screen without it. Processor
time at rest comes from reading the load for the islands every two seconds, and from the sound wave while music plays.

## Privacy

There is no telemetry and no account. One thing is on from the start, and can be switched off under *Settings → About*: a few times a
day Smooth asks GitHub whether there is a new version. GitHub sees what it sees of every visitor, an address and the name of the program. Everything
else talks to the network only once you switch it on:

| | |
|---|---|
| New versions | nothing about you or your computer, to [GitHub](https://github.com/fursonek/smooth/releases) |
| Weather | what you type to find your town, then its coordinates, to [Open-Meteo](https://open-meteo.com) |
| GitHub activity | your public contributions page, once you enter a user name |
| Calendars | the `.ics` addresses you add, or Google Calendar &amp; Tasks API only if you explicitly connect your own OAuth client (tokens encrypted locally with Windows DPAPI) |
| AI plan limits | the `https://` addresses you add, if any |

Login codes are found by looking at notifications on your computer, and stay there. The clipboard list, pictures included, is
a folder on your computer and nothing else. It can be switched off, and leaves out what password managers mark as private. AI plan limits come from files T3 Code and Codex keep on your computer and from the
status line of Claude Code, which you can connect in the settings; Smooth never signs in anywhere for them. The pictures of
people in notifications come from the list of notifications Windows keeps.

## Limits from anywhere

*Settings → AI limits → Something else* takes the path of a JSON file or an `https://` address. Whatever can write this
can put a limit on the bar:

```json
{
  "name": "Budget",
  "windows": [{ "label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200 }]
}
```

`used` is a percentage unless there is an `of`. `resets_at` is a date or Unix seconds, `minutes` is how long the limit runs; both
may be left out. For several accounts, give a list of these, or `{"accounts": [...]}`. The file is read again every few minutes.

## Known limits

- Virtual desktops and Win+Tab stay with Windows.
- Night light and casting have no public interface, so those tiles open the page Windows has for them.
- While a program that runs as administrator is in front, Windows keeps its keys from normal programs, so the Windows key and
  Alt+Tab behave as usual there.
- Some parts have only been tested with made-up data, because the computer they were written on does not have the hardware:
  battery, laptop brightness, joining a Wi-Fi network.
- Not tried at all: touch screens, input method editors, games in exclusive full screen, ARM64.

## The code

| | |
|---|---|
| [`crates/motion`](crates/motion) | springs that can be interrupted at any moment |
| [`crates/shapes`](crates/shapes) | colours, palettes from a wallpaper, rectangles |
| [`crates/compose`](crates/compose) | glass, shadows, text and springs on the Windows compositor |
| [`crates/core`](crates/core) | everything decided without asking Windows; fully unit-tested |
| [`crates/platform`](crates/platform) | windows, sound, media, notifications, network, taskbar |
| [`crates/shell`](crates/shell) | the program |

[docs/DESIGN.md](docs/DESIGN.md) explains how it works and why. [CONTRIBUTING.md](CONTRIBUTING.md) says how to change it.
The film and the banner above are code too: see [`film`](film).

## Licence

The program is free software under the [GNU GPL, version 3](LICENSE). `motion`, `shapes` and `compose` can be used in anything, under
MIT or Apache 2.0. Weather data by [Open-Meteo](https://open-meteo.com), CC BY 4.0.

Smooth is an independent project, not affiliated with or endorsed by Microsoft. Windows is a trademark of Microsoft.
