//! Doing what was asked for.
use crate::app::{App, Tick};
use crate::jobs;
use crate::overlay::{grows_from, panel_owner, Slot};
use crate::state::*;
use crate::surface::{Poke, STEP};
use crate::views::topic;
use smooth_core::edit::TextBox;
use smooth_core::i18n::tr;
use smooth_core::removal::Remove;
use smooth_core::stash::StashKind;
use smooth_core::store::{OwnEvent, Todo};
use smooth_core::{quickadd, rect, Rect};
use smooth_platform::{apps, audio, clipboard, layouts, media, net, notify, power, taskbar, tray, util, wallpaper, wins};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::RECT;

/// Where an action was started.
#[derive(Clone, Copy)]
pub struct At {
    pub monitor: isize,
    pub slot: Slot,
    pub from: Rect,
    pub x: f32,
    pub y: f32,
}

impl App {
    pub fn show_desktop(&mut self) {
        self.close(false);
        if !taskbar::toggle_desktop() {
            self.say(tr("Show desktop"), tr("That did not work"));
        }
    }
    pub fn act(&mut self, a: Act, at: At) {
        // A menu is gone once something was chosen from it.
        if at.slot == Slot::Menu {
            self.close_menu();
        }
        match a {
            Act::None | Act::Slide(_) => {}
            Act::Open(What::Menu(m)) => {
                // A menu of the bar has nothing to do with the panel that is open next to it.
                if matches!(at.slot, Slot::Bar(i) if self.panel().is_some_and(|p| grows_from(&self.st, p) != Some(i))) {
                    self.close(false);
                }
                if matches!(m, Menu::FolderPop(_) | Menu::CategoryPop(_)) {
                    self.open_folder(What::Menu(m), at.monitor, at.from);
                } else {
                    self.open_menu_from(What::Menu(m), at.monitor, rect(at.x, at.y, 0.0, 0.0));
                }
            }
            // It must not take the keyboard from whatever the screenshot is for.
            Act::Open(What::Shot) => self.open_soft(What::Shot, at.monitor, at.from),
            Act::Open(w) => {
                let from = matches!(w, What::Windows(_)).then_some(at.from);
                self.open(w, Some(at.monitor), from)
            }
            Act::Toggle(w) => {
                if self.is_open(&w, at.monitor) && !self.soft {
                    self.close(true)
                } else {
                    let from = (self.st.cfg.bar.floating_panels && panel_owner(&w).is_some() || matches!(w, What::Widget(smooth_core::config::Island::Apps))).then_some(at.from);
                    self.open(w, Some(at.monitor), from)
                }
            }
            Act::Close => self.close(true),

            Act::App(id) => self.app(&id, at.monitor),
            Act::Windows(id) => self.open(What::Windows(id), Some(at.monitor), Some(at.from)),
            Act::Launch(id) => self.launch(id, false),
            Act::Admin(id) => self.launch(id, true),
            Act::NewWindow(id) => self.launch(id, false),
            Act::Pin(id) => {
                let mut v = self.st.pins().to_vec();
                if !v.iter().any(|p| crate::views::start::same_app(&self.st, p, &id)) {
                    v.push(id);
                }
                self.set(|c| c.bar.pins = Some(v));
            }
            Act::Unpin(id) => {
                let mut v = self.st.pins().to_vec();
                v.retain(|p| !crate::views::start::same_app(&self.st, p, &id));
                self.set(|c| c.bar.pins = Some(v));
            }
            Act::StartPin(id, on) => {
                let mut v = crate::views::start::pinned(&self.st);
                v.retain(|p| !crate::views::start::same_app(&self.st, p, &id));
                if on {
                    v.push(id.clone());
                    self.set(|c| c.bar.start_pins = Some(v));
                } else {
                    // Unpinning from Start also removes the app from any Start folder (pruning empty folders).
                    let match_indices: Vec<usize> =
                        self.st.cfg.bar.start_folders.iter().enumerate().filter(|(_, f)| f.apps.iter().any(|a| crate::views::start::same_app(&self.st, a, &id))).map(|(i, _)| i).collect();
                    let cur_pop = self.st.popup_folder;
                    let mut close_pop = false;
                    self.set(|c| {
                        c.bar.start_pins = Some(v);
                        for &fi in match_indices.iter().rev() {
                            if let Some(f) = c.bar.start_folders.get_mut(fi) {
                                f.apps.retain(|a| !a.eq_ignore_ascii_case(&id));
                                if f.apps.is_empty() {
                                    c.bar.start_folders.remove(fi);
                                    if cur_pop == Some(fi) {
                                        close_pop = true;
                                    }
                                }
                            }
                        }
                    });
                    if close_pop {
                        self.close_folder();
                    }
                }
            }
            Act::StartTabSelect(tab) => {
                self.st.start_tab = tab;
                self.st.start_folder_adding = false;
                self.dirty |= topic::VIEW;
            }
            Act::StartFolderRenameStart(idx) => {
                let Some(name) = self.st.cfg.bar.start_folders.get(idx).map(|f| f.name.clone()) else { return };
                self.st.start_folder_renaming = Some(idx);
                let mut tb = TextBox::default();
                tb.insert(&name);
                tb.select_all();
                self.st.drafts.insert(Field::StartFolderRename, tb);
                if !matches!(self.shown.folder.as_ref().map(|p| &p.what), Some(What::Menu(Menu::FolderPop(i))) if *i == idx) {
                    self.open_folder(What::Menu(Menu::FolderPop(idx)), at.monitor, at.from);
                }
                self.set_field(Some(Field::StartFolderRename));
                self.dirty |= topic::VIEW | topic::EDIT;
            }
            Act::StartFolderMove(idx, delta) => {
                let len = self.st.cfg.bar.start_folders.len();
                if idx < len && len > 1 {
                    let target = (idx as isize + delta as isize).clamp(0, len as isize - 1) as usize;
                    if target != idx {
                        if self.st.popup_folder == Some(idx) {
                            self.st.popup_folder = Some(target);
                            if let Some(p) = &mut self.shown.folder {
                                p.what = What::Menu(Menu::FolderPop(target));
                            }
                        }
                        self.set(move |c| {
                            smooth_core::start_layout::move_folder(&mut c.bar.start_folders, idx, target);
                        });
                    }
                }
            }
            Act::StartFolderDelete(idx) => {
                if self.st.start_folder_renaming == Some(idx) {
                    self.st.start_folder_renaming = None;
                }
                if self.st.popup_folder == Some(idx) {
                    self.close_folder();
                } else if let Some(cur) = self.st.popup_folder.filter(|c| *c > idx) {
                    self.st.popup_folder = Some(cur - 1);
                    if let Some(p) = &mut self.shown.folder {
                        p.what = What::Menu(Menu::FolderPop(cur - 1));
                    }
                }
                self.set(|c| {
                    smooth_core::start_layout::remove_folder(&mut c.bar.start_folders, idx);
                });
            }
            Act::StartFolderAddApp(idx, id) => {
                self.set(move |c| {
                    smooth_core::start_layout::add_app(&mut c.bar.start_folders, idx, &id);
                });
            }
            Act::StartFolderRemoveApp(idx, id) => {
                let mut pruned = false;
                self.set(|c| {
                    pruned = smooth_core::start_layout::remove_app_and_prune(&mut c.bar.start_folders, idx, &id);
                });
                if pruned {
                    self.close_folder();
                }
            }
            Act::StartAppCategory(id, cat) => {
                self.set(move |c| match &cat {
                    Some(name) => {
                        c.search.app_categories.insert(id.clone(), name.clone());
                    }
                    None => {
                        c.search.app_categories.remove(&id);
                    }
                });
            }
            Act::StartCategoryToggle(name) => {
                self.set(move |c| {
                    if let Some(pos) = c.search.hidden_categories.iter().position(|x| x.eq_ignore_ascii_case(&name)) {
                        c.search.hidden_categories.remove(pos);
                    } else {
                        c.search.hidden_categories.push(name.clone());
                    }
                });
            }
            Act::ChooseStartLayout => {
                jobs::choose_start_layout(&self.link);
            }
            Act::Uninstall(id) => {
                self.expect();
                self.close(false);
                if let Some(a) = self.st.app(&id).cloned() {
                    if matches!(a.remove, Remove::Package(_)) {
                        self.say(&tr("Uninstalling {}").replace("{}", &a.name), "");
                    }
                    jobs::uninstall(&self.link, a);
                }
            }
            Act::HideApp(id) => self.set(|c| c.bar.hidden_apps.push(id)),
            Act::ChooseIcon(id) => {
                self.close(false);
                jobs::choose_icon(&self.link, id);
            }
            Act::ResetIcon(id) => self.set(|c| {
                c.bar.icons.remove(&id);
            }),
            Act::CloseApp(id) => {
                for h in self.windows_of(&id, at.monitor) {
                    wins::close(h);
                }
            }
            Act::EndTask(id) => {
                let mut pids: Vec<u32> = self.st.wins.iter().filter(|w| self.st.owner.get(&w.hwnd) == Some(&id)).map(|w| w.pid).collect();
                pids.sort_unstable();
                pids.dedup();
                let failed = pids.into_iter().filter(|p| !wins::end_task(*p)).count();
                if failed > 0 {
                    self.say(tr("Windows did not allow it"), &self.st.app_name(&id));
                }
            }
            Act::EndProcess(pid) => {
                if !wins::end_task(pid) {
                    self.say(tr("Windows did not allow it"), "");
                }
            }
            Act::Window(h) => {
                self.peek(None);
                self.close(false);
                wins::activate(h);
            }
            Act::CloseWindow(h) if self.panel() == Some(&What::Switcher) => self.close_switch_window(h),
            Act::ShowDesktop => self.show_desktop(),
            Act::CloseWindow(h) => {
                wins::close(h);
                self.st.wins.retain(|x| x.hwnd != h);
                self.st.switch.retain(|x| *x != h);
                self.switch_all.retain(|x| *x != h);
                self.st.selected = self.st.selected.min(self.st.switch.len().saturating_sub(1));
                self.dirty |= topic::ALL;
                self.after(Tick::Windows, 200);
            }

            Act::Media(c) => {
                if c == media::Cmd::Toggle {
                    // Do not wait for the player to answer.
                    if let Some(t) = &mut self.st.track {
                        (t.position, t.at, t.playing) = (t.now(), Instant::now(), !t.playing);
                        self.dirty |= topic::MEDIA;
                    }
                }
                let _ = self.to.media.send(c);
            }
            Act::Timer(s) => self.timer(s, false),
            Act::Focus => self.timer(self.st.cfg.home.focus_minutes * 60, true),
            Act::TimerPause => {
                if let Some(t) = &mut self.st.timer {
                    match t.paused.take() {
                        Some(left) => t.ends = Instant::now() + left,
                        None => t.paused = Some(t.left()),
                    }
                }
                self.cancel(Tick::Second);
                self.dirty |= topic::TIMER;
            }
            Act::TimerStop => {
                self.st.timer = None;
                self.cancel(Tick::Second);
                self.dirty |= topic::TIMER;
            }

            Act::Tab(t) => {
                self.set_field(None);
                self.st.tab = t;
                self.dirty |= topic::VIEW;
            }
            Act::Paste(id) => self.paste(id),
            Act::StashCopy(id) => self.copy_item(id),
            Act::Sort(s) => self.sort_clips(s),
            Act::Edit(p) => self.draw_on(p),
            Act::StashPin(id) => {
                if let Some(i) = self.st.stash.items.iter_mut().find(|i| i.id == id) {
                    i.pinned ^= true;
                }
                self.forget_pictures(vec![]);
            }
            Act::StashDelete(id) => {
                let gone = self.st.stash.remove(id);
                self.forget_pictures(gone);
            }
            Act::StashClear => {
                let gone = self.st.stash.clear();
                self.forget_pictures(gone);
            }
            Act::StashCategory(id, cat) => {
                self.st.stash.set_category(id, cat);
                self.forget_pictures(vec![]);
            }
            Act::ClipCategoryFilter(cat) => {
                self.set_field(Some(Field::Clips));
                self.st.clip_cat = cat;
                self.first_clip();
            }
            Act::ClipCategoryAddStart => {
                self.st.clip_cat_adding = true;
                self.st.drafts.insert(Field::ClipCategory, TextBox::default());
                self.set_field(Some(Field::ClipCategory));
                self.dirty |= topic::VIEW | topic::EDIT;
            }
            Act::ClipCategoryDelete(name) => {
                if self.st.clip_cat.as_deref().is_some_and(|c| c.eq_ignore_ascii_case(&name)) {
                    self.st.clip_cat = None;
                }
                self.st.stash.remove_category(&name);
                self.forget_pictures(vec![]);
            }
            Act::TodoDone(i) => {
                if let Some(t) = self.st.todos.get_mut(i) {
                    t.done ^= true;
                    if t.done {
                        self.st.todo_show_done = true;
                    }
                }
                self.todos_changed();
            }
            Act::TodoDelete(i) => {
                if i < self.st.todos.len() {
                    self.st.todos.remove(i);
                }
                self.st.selected_todo = None;
                self.todos_changed();
            }
            Act::Agent(id) => {
                if self.st.toast.as_ref().is_some_and(|t| t.to == To::Thread(id.clone())) {
                    self.st.toast = None;
                    self.dirty |= topic::NOTES;
                }
                if let Some(link) = smooth_platform::agents::root().and_then(|r| smooth_platform::agents::link(&r, &id)) {
                    self.act(Act::Url(link), at);
                }
            }
            Act::NoteOpen(id) => {
                let note = self.st.notes.iter().find(|n| n.id == id).or(self.st.toast.as_ref().map(|t| &t.note)).cloned();
                self.dismiss(id);
                match note {
                    Some(notify::Note { link: Some(l), .. }) => self.act(Act::Url(l), at),
                    Some(n) if !n.aumid.is_empty() => self.show(&self.st.sender(&n)),
                    _ => {}
                }
            }
            Act::NoteSelect(id) => {
                if self.st.selected_note == id {
                    self.st.selected_note = None;
                } else {
                    self.st.selected_note = id;
                }
                self.dirty |= topic::NOTES | topic::VIEW;
            }
            Act::NoteDismiss(id) => {
                if self.st.selected_note == Some(id) {
                    self.st.selected_note = None;
                }
                self.dismiss(id);
            }
            Act::NotesClear => {
                self.to.notes(notify::Cmd::Clear);
                self.st.notes.clear();
                self.st.selected_note = None;
                self.st.toast = None;
                self.dirty |= topic::NOTES;
            }
            Act::CopyCode => {
                if let Some(c) = self.st.code.clone() {
                    if self.copy(&c.digits) {
                        self.st.code = Some(Code { copied: true, until: Instant::now() + Duration::from_millis(1800), ..c });
                        self.dirty |= topic::PILL;
                    }
                }
            }

            Act::Day(d) => {
                self.st.day = d;
                self.st.selected_event = None;
                self.dirty |= topic::VIEW;
            }
            Act::Month => {
                self.st.month ^= true;
                self.dirty |= topic::VIEW;
            }
            Act::EventSelect(ev) => {
                if self.st.selected_event == ev {
                    self.st.selected_event = None;
                } else {
                    self.st.selected_event = ev;
                }
                self.dirty |= topic::VIEW;
            }
            Act::EventDelete(i) => {
                if i < self.st.own.len() {
                    self.st.own.remove(i);
                }
                self.events_changed();
            }
            Act::Field(f) => self.set_field(Some(f)),
            Act::Submit(f) => self.submit(f),
            Act::Result(i) => {
                if let Some(h) = self.st.results.get(i).cloned() {
                    self.act(h.act, at);
                }
            }

            Act::Session(s) => {
                self.close(false);
                self.save();
                match s {
                    Session::Lock => util::session::lock(),
                    Session::Sleep => util::session::sleep(),
                    Session::Hibernate => util::session::hibernate(),
                    Session::SignOut => util::session::sign_out(),
                    Session::Restart => util::session::restart(),
                    Session::ShutDown => util::session::shut_down(),
                }
            }

            Act::Wifi(on) => {
                self.st.net.wifi = Some(on);
                let _ = self.to.net.send(net::Cmd::WifiPower(on));
                if on {
                    self.after(Tick::Rescan, 0);
                }
                self.dirty |= topic::NET;
            }
            Act::RefreshWifi => self.after(Tick::Rescan, 0),
            Act::Bluetooth(on) => {
                self.st.net.bluetooth = Some(on);
                let _ = self.to.net.send(net::Cmd::BluetoothPower(on));
                self.dirty |= topic::NET;
            }
            Act::Connect(ssid, ask) => {
                if ask {
                    self.st.drafts.insert(Field::WifiPassword, TextBox::default());
                    self.st.wifi_ask = Some(ssid);
                    self.set_field(Some(Field::WifiPassword));
                    self.dirty |= topic::VIEW;
                } else {
                    self.st.wifi_ask = None;
                    let _ = self.to.net.send(net::Cmd::Connect(ssid, None));
                }
            }
            Act::Disconnect => {
                let _ = self.to.net.send(net::Cmd::Disconnect);
            }
            Act::MicDevice(id) => drop(self.to.audio.send(audio::Cmd::MicDevice(id))),
            Act::ToggleMicMute => drop(self.to.audio.send(audio::Cmd::ToggleMicMute)),
            Act::CallFocus => {
                if let Some(call) = self.st.call.clone() {
                    let app_low = call.app.to_ascii_lowercase();
                    let exe_low = call.exe.to_ascii_lowercase();
                    let hwnd = self
                        .st
                        .wins
                        .iter()
                        .find(|w| w.exe.to_ascii_lowercase() == exe_low || w.exe.to_ascii_lowercase().contains(&app_low) || w.title.to_ascii_lowercase().contains(&app_low))
                        .map(|w| w.hwnd);
                    if let Some(hwnd) = hwnd {
                        self.close(false);
                        wins::activate(hwnd);
                    } else {
                        self.close(false);
                        util::thread("call-open", move || {
                            apps::launch(&call.exe, false);
                        });
                    }
                }
            }
            Act::Output(id) => {
                self.st.sound.device.clone_from(&id);
                let _ = self.to.audio.send(audio::Cmd::Device(id));
                self.dirty |= topic::SOUND;
            }
            Act::Mixer => {
                self.st.mixer ^= true;
                let _ = self.to.audio.send(audio::Cmd::Watch(self.st.mixer));
                self.dirty |= topic::SOUND;
            }
            Act::Mute => {
                self.st.sound.muted ^= true;
                let _ = self.to.audio.send(audio::Cmd::ToggleMute);
                self.dirty |= topic::SOUND;
            }
            Act::MuteApp(exe, on) => {
                for s in self.st.sound.sessions.iter_mut().filter(|s| s.exe == exe) {
                    s.muted = on;
                }
                let _ = self.to.audio.send(audio::Cmd::SessionMute(exe, on));
                self.dirty |= topic::SOUND;
            }
            Act::Mode(m) => {
                self.st.mode = Some(m);
                let _ = self.to.power.send(power::Pick::Mode(m));
                self.dirty |= topic::POWER;
            }
            Act::Plan(id) => {
                self.st.plans.iter_mut().for_each(|p| p.active = p.id == id);
                let _ = self.to.power.send(power::Pick::Plan(id));
                self.dirty |= topic::POWER;
            }

            Act::Tray(i) => {
                let again = self.tray_click.take().is_some_and(|(k, t)| k == i && t.elapsed() < tray::double_click_time());
                if !again {
                    self.tray_click = Some((i, Instant::now()));
                    self.later(Tick::TrayClick, tray::double_click_time().as_millis() as u64);
                }
                self.tray_icon(i, at, if again { tray::Click::Double } else { tray::Click::Left });
            }
            Act::TrayMenu(i) => self.tray_icon(i, at, tray::Click::Right),
            Act::Keyboard(id) => {
                // A panel that made room for the menu has already forgotten whose keyboard it was.
                if let Some(h) = [self.before(), self.st.active].into_iter().find(|h| wins::exists(*h)) {
                    wins::front(h);
                    layouts::choose(h, id);
                }
                self.later(Tick::Keyboard, 120);
            }

            Act::Wallpaper(p) => util::thread("set wallpaper", move || {
                wallpaper::set(&p);
            }),
            Act::ScreenDay(d) => {
                self.st.screen_day = d.clamp(-59, 0);
                self.dirty |= topic::VIEW | topic::SCREEN;
            }
            Act::Url(u) => {
                self.expect();
                self.close(false);
                let shot = u.starts_with("ms-screenclip:");
                util::thread("open", move || {
                    if shot {
                        // Our own panel should not be in the picture.
                        std::thread::sleep(Duration::from_millis(350));
                    }
                    util::open(&u);
                });
            }
            Act::Reveal(p) => {
                self.expect();
                self.close(false);
                util::thread("open", move || util::reveal(&p));
            }
            Act::Copy(t) => {
                if self.copy(&t) {
                    self.close(true);
                    self.say(tr("Copied"), &t);
                }
            }
            Act::Town(t) => {
                self.st.drafts.insert(Field::Town, TextBox::default());
                self.set_field(None);
                self.set(|c| c.weather.town = Some(t));
            }
            Act::Set(f) => self.set(|c| f(c)),
            Act::Autostart(on) => {
                if let Err(e) = crate::install::set_autostart(on) {
                    self.say(tr("That did not work"), &e.message());
                }
                self.st.autostart = crate::install::autostart();
                self.dirty |= topic::VIEW;
            }
            Act::Claude(to) => {
                let done = if to == Claude::Code { crate::install::claude_setup() } else { crate::install::claude_undo() };
                match &done {
                    Ok(()) if to == Claude::Code => self.say("Claude Code", tr("Connected. The limits appear after its next answer.")),
                    Ok(()) => {}
                    Err(e) => self.say(tr("That did not work"), e),
                }
                if done.is_ok() || to == Claude::Off {
                    self.set(|c| c.ai.claude = to != Claude::Off);
                }
                self.after(Tick::Limits, 0);
                self.st.claude_ready = crate::install::claude_ready();
                self.dirty |= topic::VIEW | topic::LIMITS;
            }
            Act::AgySetup => {
                match crate::install::agy_setup() {
                    Ok(()) => self.say("Antigravity", tr("Connected. The limits appear after its next answer.")),
                    Err(e) => self.say(tr("That did not work"), &e),
                }
                self.st.agy_ready = crate::install::agy_ready();
                self.dirty |= topic::VIEW | topic::LIMITS;
            }
            Act::GoogleConnect => {
                self.commit_field();
                let (id, sec) = (self.st.cfg.feeds.google_client_id.clone(), self.st.cfg.feeds.google_client_secret.clone());
                if id.trim().is_empty() {
                    self.say("Google", tr("Enter your Client ID first"));
                } else {
                    self.say("Google", tr("Finish sign-in in your browser"));
                    jobs::google_connect(&self.link, id, sec);
                }
            }
            Act::GoogleSync => {
                self.later(Tick::Google, 0);
            }
            Act::GoogleDisconnect => {
                smooth_platform::google::disconnect();
                self.st.google_connected = false;
                self.st.google_events.clear();
                self.st.google_lists.clear();
                self.st.google_list = None;
                self.st.google_tasks.clear();
                self.st.gmail.clear();
                self.st.gmail_ready = false;
                self.cancel(Tick::Google);
                self.dirty |= topic::VIEW | topic::AGENDA | topic::LISTS;
            }
            Act::GoogleList(id) => {
                self.st.google_list = id;
                self.dirty |= topic::VIEW | topic::LISTS;
            }
            Act::TodoToggleDoneFilter => {
                self.st.todo_show_done ^= true;
                self.dirty |= topic::VIEW | topic::LISTS;
            }
            Act::TodoSelect(key) => {
                if self.st.selected_todo == key {
                    self.st.selected_todo = None;
                } else {
                    self.st.selected_todo = key;
                }
                self.dirty |= topic::VIEW | topic::LISTS;
            }
            Act::GoogleTaskDone(i) => {
                if let Some(t) = self.st.google_tasks.get_mut(i) {
                    t.done ^= true;
                    if t.done {
                        self.st.todo_show_done = true;
                    }
                    let (list_id, id, title, done) = (t.list_id.clone(), t.id.clone(), t.title.clone(), t.done);
                    jobs::google_toggle_task(&self.link, self.st.cfg.feeds.google_client_id.clone(), self.st.cfg.feeds.google_client_secret.clone(), list_id, id, title, done);
                    self.dirty |= topic::LISTS;
                }
            }
            Act::GoogleTaskDelete(i) => {
                if i < self.st.google_tasks.len() {
                    let t = self.st.google_tasks.remove(i);
                    self.st.selected_todo = None;
                    jobs::google_delete_task(&self.link, self.st.cfg.feeds.google_client_id.clone(), self.st.cfg.feeds.google_client_secret.clone(), t.list_id, t.id);
                    self.dirty |= topic::LISTS;
                }
            }
            Act::LookForUpdate => self.look_for_update(),
            Act::Update => {
                if let (Some(r), false) = (self.st.update.newer().cloned(), self.st.update.busy()) {
                    self.st.update.stage = Stage::Fetching(0.0);
                    self.dirty |= topic::UPDATE;
                    crate::update::fetch(&self.link, r, self.run.trial);
                }
            }
            Act::ColorPicker => {
                self.close(false);
                crate::pick::colour(&self.link);
            }
            Act::EmptyRecycleBin => {
                self.close(false);
                util::thread("recycle", || {
                    util::empty_recycle_bin();
                });
            }
            Act::Quit => self.quit(),
            Act::RestartExplorer => util::thread("explorer", || {
                let mut pids: Vec<u32> = taskbar::explorer_bars().into_iter().map(wins::pid).collect();
                pids.dedup();
                for p in pids {
                    wins::end(p);
                }
                // Windows usually starts it again by itself.
                std::thread::sleep(Duration::from_secs(3));
                if taskbar::explorer_bars().is_empty() {
                    util::run("explorer.exe", "", false);
                }
            }),
            Act::LookSelectPanel(p) => {
                self.st.look_panel = p;
                self.dirty |= topic::VIEW;
            }
            Act::LookApplyStyle(style, everywhere) => {
                if everywhere {
                    self.st.cfg.look.set_style_everywhere(style);
                } else {
                    let p = self.st.look_panel;
                    self.st.cfg.look.set_panel_style(p, style);
                }
                self.save();
                self.dirty |= topic::ALL;
            }
            Act::HomeMode(mode) => {
                self.st.home_mode = mode;
                self.set_field(None);
                if self.panel() != Some(&What::Home) {
                    self.open(What::Home, Some(at.monitor), None);
                }
                self.dirty |= topic::VIEW;
            }
            Act::QuickPage(p) => {
                self.st.quick_page = p % 2;
                self.dirty |= topic::VIEW;
            }
            Act::NotesPickFolder => {
                let init = self.st.cfg.home.notes_dir.clone();
                let link = self.link.clone();
                util::thread("pick-notes-folder", move || {
                    link.send(jobs::Msg::NotesFolderPicked(smooth_platform::notes::pick_folder(&init)));
                });
            }
            Act::NotesUseDefault => {
                if let Some(dir) = smooth_platform::notes::default_dir() {
                    let _ = std::fs::create_dir_all(&dir);
                    let d = dir.clone();
                    self.set(move |c| c.home.notes_dir = d.clone());
                    self.reload_md_notes();
                }
            }
            Act::NotesSelectFolder(f) => {
                self.st.note_folder = f;
                self.dirty |= topic::VIEW;
            }
            Act::NotesOpen(path) => {
                self.st.note_selected = Some(path.clone());
                self.st.note_edit_line = None;
                if self.panel() != Some(&What::Notes) {
                    self.open(What::Notes, Some(at.monitor), None);
                }
                self.dirty |= topic::VIEW;
            }
            Act::NotesNew => {
                let dir = self.st.cfg.home.notes_dir.clone();
                let folder = self.st.note_folder.clone();
                if !dir.is_empty() {
                    if let Ok(mut note) = smooth_platform::notes::create_note(&dir, &folder) {
                        note.body.clear();
                        note.title = tr("Untitled").to_string();
                        note.snippet.clear();
                        let _ = smooth_platform::notes::save_note(&note.path, "");
                        let path = note.path.clone();
                        self.st.note_selected = Some(path.clone());
                        self.st.md_notes.insert(0, note);
                        self.focus_note_line(&path, 0);
                    }
                }
            }
            Act::NotesDelete(path) => {
                if smooth_platform::notes::delete_note(&path).is_ok() {
                    self.st.md_notes.retain(|n| n.path != path);
                    if self.st.note_selected.as_deref() == Some(path.as_str()) {
                        self.st.note_selected = self.st.md_notes.first().map(|n| n.path.clone());
                    }
                    self.dirty |= topic::VIEW;
                }
            }
            Act::NotesToggleCheck(path, line_idx) => {
                if let Some(note) = self.st.md_notes.iter_mut().find(|n| n.path == path) {
                    let mut lines: Vec<String> = note.body.lines().map(|s| s.to_string()).collect();
                    if let Some(line) = lines.get_mut(line_idx) {
                        if let Some(pos) = line.find("- [ ] ") {
                            line.replace_range(pos..pos + 6, "- [x] ");
                        } else if let Some(pos) = line.find("- [x] ") {
                            line.replace_range(pos..pos + 6, "- [ ] ");
                        } else if let Some(pos) = line.find("- [X] ") {
                            line.replace_range(pos..pos + 6, "- [ ] ");
                        }
                        note.body = lines.join("\n") + "\n";
                        let _ = smooth_platform::notes::save_note(&path, &note.body);
                        self.dirty |= topic::VIEW;
                    }
                }
            }
            Act::NotesAddChecklist(path) => {
                if let Some(note) = self.st.md_notes.iter_mut().find(|n| n.path == path) {
                    let mut lines: Vec<String> = note.body.lines().map(|s| s.to_string()).collect();
                    let idx = self.st.note_edit_line.map_or(lines.len(), |i| (i + 1).min(lines.len()));
                    let item = "- [ ] ";
                    lines.insert(idx, item.to_string());
                    note.body = lines.join("\n") + "\n";
                    let _ = smooth_platform::notes::save_note(&path, &note.body);
                    self.focus_note_line(&path, idx);
                }
            }
            Act::NotesEditLine(path, idx) => {
                self.focus_note_line(&path, idx);
            }
        }
    }

    pub fn windows_of(&self, id: &str, monitor: isize) -> Vec<isize> {
        self.st.windows_on(id, monitor).iter().map(|w| w.hwnd).collect()
    }
    /// A click on an app: start it, bring it forward, put it away, or go to its next window.
    fn app(&mut self, id: &str, monitor: isize) {
        let w = self.windows_of(id, monitor);
        let front = w.iter().position(|h| *h == self.st.active);
        let away = front.is_some_and(|i| self.st.wins.iter().any(|x| x.hwnd == w[i] && x.minimized));
        let Some(first) = w.first().copied() else {
            return self.launch(id.to_string(), false);
        };
        match front.filter(|_| !away) {
            Some(i) if w.len() == 1 => {
                self.close(false);
                self.poke(id, Poke::Dip);
                wins::minimize(w[i]);
            }
            Some(_) => {
                self.close(false);
                self.poke(id, Poke::Hop(STEP));
                // The one at the very back comes next, so clicking again goes through all of them.
                wins::activate(*w.last().unwrap());
            }
            None => {
                self.close(false);
                self.poke(id, Poke::Hop(STEP));
                wins::activate(first);
            }
        }
    }
    /// A click on something an app said: bring it forward. Unlike a click on its icon, this never puts it away.
    fn show(&mut self, id: &str) {
        // On whatever screen it is.
        let all: Vec<isize> = self.st.wins.iter().filter(|w| self.st.owner.get(&w.hwnd).is_some_and(|o| o == id)).map(|w| w.hwnd).collect();
        let Some(w) = smooth_core::tasks::to_show(&all, self.st.active) else {
            return self.launch(id.to_string(), false);
        };
        self.close(false);
        self.poke(id, Poke::Hop(STEP));
        wins::activate(w);
    }
    fn launch(&mut self, id: String, admin: bool) {
        self.expect();
        self.close(false);
        self.starts(&id);
        util::thread("launch", move || {
            apps::launch(&id, admin);
        });
    }
    /// Files were dropped on an app: it opens them.
    pub fn open_with(&mut self, id: String, files: Vec<String>) {
        self.expect();
        self.close(false);
        self.starts(&id);
        let exe = self.st.wins.iter().find(|w| self.st.owner.get(&w.hwnd) == Some(&id)).map(|w| w.exe.clone()).unwrap_or_default();
        let (link, name) = (self.link.clone(), self.st.app_name(&id));
        util::thread("open", move || {
            if !apps::open_with(&id, &exe, &files) {
                link.send(jobs::Msg::NotOpened(name));
            }
        });
    }
    fn timer(&mut self, secs: i64, focus: bool) {
        self.st.timer = Some(Timer { total: secs, ends: Instant::now() + Duration::from_secs(secs.max(1) as u64), paused: None, focus });
        self.cancel(Tick::Second);
        self.dirty |= topic::TIMER;
        if self.panel() == Some(&What::Start) {
            self.close(true);
        }
    }
    fn dismiss(&mut self, id: u32) {
        if id != 0 {
            self.to.notes(notify::Cmd::Remove(id));
            self.st.notes.retain(|n| n.id != id);
        }
        if self.st.toast.as_ref().is_some_and(|t| t.note.id == id) {
            self.st.toast = None;
        }
        self.dirty |= topic::NOTES;
    }
    fn tray_icon(&mut self, i: usize, at: At, c: tray::Click) {
        // Keyboard users can have their pointer on an entirely different monitor.
        if let (Some(t), Some(screen)) = (self.st.tray.get(i).cloned(), self.screen(at.monitor)) {
            let point = |x: f32, y: f32| (screen.m.x + (x * screen.scale).round() as i32, screen.m.y + (y * screen.scale).round() as i32);
            let (x, y) = point(at.x, at.y);
            let ((left, top), (right, bottom)) = (point(at.from.x, at.from.y), point(at.from.right(), at.from.bottom()));
            // Some programs open their menu with the left button too.
            if c == tray::Click::Right || self.shown.panel.is_none() {
                self.begin_tray_menu(screen.input, t.hwnd, tray::owner_pid(&t));
            }
            tray::click(&t, c, x, y, RECT { left, top, right, bottom });
        }
    }
    pub fn copy(&self, t: &str) -> bool {
        // Automatic checks leave the user's clipboard alone.
        if self.run.hands_off {
            return true;
        }
        clipboard::write(self.link_host(), &clipboard::Clip::Text(t.into()))
    }
    fn todos_changed(&mut self) {
        self.unsaved.todos = true;
        self.after(Tick::Save, 500);
        self.dirty |= topic::LISTS;
    }
    fn events_changed(&mut self) {
        self.unsaved.own = true;
        self.after(Tick::Save, 500);
        self.dirty |= topic::AGENDA;
    }

    /// Enter in a field, or the button next to it.
    pub fn submit(&mut self, f: Field) {
        let text = self.st.draft(f).trim().to_string();
        let clear = |a: &mut App| {
            a.st.drafts.insert(f, TextBox::default());
            a.dirty |= topic::EDIT;
        };
        match f {
            Field::Search | Field::Filter | Field::Clips => {}
            Field::Todo | Field::Agenda => {
                let today = self.st.today();
                // On another day's page a day has to be named only to mean a different one.
                let page = if f == Field::Agenda { self.st.day } else { today };
                let Some(e) = quickadd::parse(&text, today, page) else { return };
                let day = e.day;
                match (f, e.minutes) {
                    (Field::Todo, None) => {
                        if self.st.google_connected && !self.st.cfg.feeds.google_client_id.trim().is_empty() {
                            let list_id = self.st.google_list.clone().or_else(|| self.st.google_lists.first().map(|l| l.id.clone())).unwrap_or_else(|| "@default".into());
                            let due = (e.day != today).then_some(e.day);
                            self.st
                                .google_tasks
                                .insert(0, smooth_core::google::GoogleTask { id: String::new(), list_id: list_id.clone(), title: e.title.clone(), done: false, notes: String::new(), due });
                            jobs::google_add_task(&self.link, self.st.cfg.feeds.google_client_id.clone(), self.st.cfg.feeds.google_client_secret.clone(), list_id, e.title, due);
                            self.dirty |= topic::LISTS;
                        } else {
                            self.st.todos.push(Todo { text: e.title, done: false, day });
                            self.todos_changed();
                        }
                    }
                    (_, m) => {
                        let start = day.at(m.unwrap_or(0));
                        if self.st.google_connected && !self.st.cfg.feeds.google_client_id.trim().is_empty() {
                            jobs::google_add_event(&self.link, self.st.cfg.feeds.google_client_id.clone(), self.st.cfg.feeds.google_client_secret.clone(), e.title.clone(), start);
                        }
                        self.st.own.push(OwnEvent { title: e.title, start });
                        self.events_changed();
                        if f == Field::Todo {
                            self.st.day = day;
                        }
                    }
                }
                clear(self);
            }
            Field::Timer => {
                if let Some(s) = quickadd::duration(&text) {
                    clear(self);
                    self.set_field(None);
                    self.timer(s, false);
                }
            }
            Field::WifiPassword => {
                if let Some(ssid) = self.st.wifi_ask.take() {
                    let _ = self.to.net.send(net::Cmd::Connect(ssid, Some(self.st.draft(f).to_string())));
                }
                clear(self);
                self.set_field(None);
                self.dirty |= topic::VIEW;
            }
            Field::Town => {
                if let Some(t) = self.st.towns.first().cloned() {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| c.weather.town = Some(t));
                }
            }
            Field::Calendar => {
                let url = text.replacen("webcal://", "https://", 1);
                if url.starts_with("http://") {
                    self.say(tr("Only addresses that start with https:// work"), "");
                } else if url.starts_with("https://") {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| {
                        if !c.feeds.calendars.contains(&url) {
                            c.feeds.calendars.push(url)
                        }
                    });
                }
            }
            Field::Limits => {
                // Explorer copies paths in quotes.
                let from = text.trim().trim_matches('"').to_string();
                if from.starts_with("http://") {
                    self.say(tr("Only addresses that start with https:// work"), "");
                } else if from.starts_with("https://") || std::path::Path::new(&from).is_file() {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| {
                        if !c.ai.sources.contains(&from) {
                            c.ai.sources.push(from)
                        }
                    });
                } else if !from.is_empty() {
                    self.say(tr("There is no such file"), &from);
                }
            }
            Field::Name | Field::Font | Field::Github => self.set_field(None),
            Field::ClipNote => {
                self.save_selected_clip_note();
                self.set_field(Some(Field::Clips));
            }
            Field::ClipCategory => {
                if let Some(cat) = self.st.stash.add_category(&text) {
                    if let Some(&id) = self.st.clips.get(self.st.selected) {
                        self.st.stash.set_category(id, Some(cat));
                    }
                    self.forget_pictures(vec![]);
                }
                clear(self);
                self.st.clip_cat_adding = false;
                self.set_field(Some(Field::Clips));
                self.dirty |= topic::VIEW;
            }
            Field::StartFolder => {
                if !text.is_empty() {
                    let name = text.clone();
                    self.set(|c| {
                        smooth_core::start_layout::add_folder(&mut c.bar.start_folders, &name);
                    });
                }
                clear(self);
                self.st.start_folder_adding = false;
                self.set_field(Some(Field::Search));
                self.dirty |= topic::VIEW;
            }
            Field::StartFolderRename => {
                if let Some(idx) = self.st.start_folder_renaming.take() {
                    let name = text.clone();
                    if !name.is_empty() {
                        self.set(move |c| {
                            smooth_core::start_layout::rename_folder(&mut c.bar.start_folders, idx, &name);
                        });
                    }
                }
                clear(self);
                self.set_field(None);
                self.dirty |= topic::VIEW;
            }
            Field::GoogleClientId | Field::GoogleClientSecret | Field::NoteSearch => self.set_field(None),
            Field::NoteAppend => {
                let target_path = self.st.note_selected.clone().or_else(|| self.st.md_notes.first().map(|n| n.path.clone()));
                if let Some(path) = target_path {
                    let cur_line = self.st.note_edit_line.unwrap_or(0);
                    let cur_text = self.st.draft(Field::NoteAppend).to_string();
                    let next_prefix = if cur_text.trim_start().starts_with("- [ ] ") || cur_text.trim_start().starts_with("- [x] ") {
                        if cur_text.trim() == "- [ ]" || cur_text.trim() == "- [x]" {
                            ""
                        } else {
                            let p = "- [ ] ";
                            p
                        }
                    } else if cur_text.trim_start().starts_with("- ") && cur_text.trim() != "-" {
                        "- "
                    } else {
                        ""
                    };
                    if let Some(note) = self.st.md_notes.iter_mut().find(|n| n.path == path) {
                        let mut lines: Vec<String> = if note.body.is_empty() { vec![String::new()] } else { note.body.lines().map(|s| s.to_string()).collect() };
                        while lines.len() <= cur_line {
                            lines.push(String::new());
                        }
                        lines[cur_line] = cur_text;
                        let next_idx = cur_line + 1;
                        lines.insert(next_idx, next_prefix.to_string());
                        note.body = lines.join("\n") + "\n";
                        let stem = std::path::Path::new(&path).file_stem().and_then(|s| s.to_str()).unwrap_or("Untitled");
                        let (title, snippet) = smooth_platform::notes::parse_meta(&note.body, stem);
                        note.title = title;
                        note.snippet = snippet;
                        let _ = smooth_platform::notes::save_note(&path, &note.body);
                        self.focus_note_line(&path, next_idx);
                    }
                }
            }
        }
    }
    fn save_selected_clip_note(&mut self) {
        let Some(&id) = self.st.clips.get(self.st.selected) else { return };
        let note = self.st.draft(Field::ClipNote).trim().to_string();
        let next = (!note.is_empty()).then_some(note);
        if self.st.stash.get(id).map(|i| &i.note) != Some(&next) {
            self.st.stash.set_note(id, next);
            self.unsaved.stash = true;
            self.after(Tick::Save, 500);
            self.dirty |= topic::LISTS | topic::VIEW;
        }
    }
    /// Fields that hold a setting take effect when they are left.
    pub fn commit_field(&mut self) {
        let Some(f) = self.st.field else { return };
        let t = self.st.draft(f).trim().to_string();
        match f {
            Field::Name => self.set(|c| c.general.name = t),
            Field::Font => self.set(|c| c.look.font = t),
            Field::Github => {
                // A pasted address of the profile is fine too.
                let name = t.trim_end_matches('/').rsplit(['/', '@']).next().unwrap_or("").to_string();
                self.set(|c| c.feeds.github = name)
            }
            Field::GoogleClientId => self.set(|c| c.feeds.google_client_id = t),
            Field::GoogleClientSecret => self.set(|c| c.feeds.google_client_secret = t),
            Field::ClipNote => self.save_selected_clip_note(),
            Field::ClipCategory => {
                self.st.clip_cat_adding = false;
            }
            Field::StartFolderRename => {
                if let Some(idx) = self.st.start_folder_renaming.take() {
                    if !t.is_empty() {
                        let name = t.clone();
                        self.set(move |c| {
                            smooth_core::start_layout::rename_folder(&mut c.bar.start_folders, idx, &name);
                        });
                    }
                }
            }
            _ => {}
        }
    }

    /// The colour under the pointer, and the click that takes it.
    pub fn picked(&mut self, p: Option<(smooth_core::color::Color, i32, i32, bool)>) {
        self.shown.picker = None;
        self.dirty |= topic::VIEW;
        let Some((c, x, y, taken)) = p else { return };
        let hex = c.hex();
        if taken {
            self.copy(&hex);
            self.keep(StashKind::Text(hex.clone()));
            self.say(tr("Copied"), &hex);
        } else {
            self.cursor_tip(hex, x, y);
        }
    }

    /// To-dos ticked off before today have done their duty.
    pub fn tidy(&mut self) {
        let today = self.st.today();
        self.st.todos.retain(|t| !(t.done && t.day < today));
        let old = self.st.now - 90 * 86400;
        self.st.own.retain(|e| e.start > old);
    }
}
