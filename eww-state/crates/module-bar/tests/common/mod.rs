//! A fake world to drive the bar against.
//!
//! No module does IO here, so a test can stand in for the entire runtime: play
//! the part of nmcli, wpctl and the compositor, answer the actions the machine
//! dispatches, and then assert on exactly what the user would see. No eww, no
//! processes, no sleeping — and no clock either: time is a field the test moves,
//! sent in as the same tick the daemon would have sent.

#![allow(dead_code)] // a harness offers more than any one test uses

use std::collections::BTreeMap;

use api::Millis;
use module_audio::Audio;
use module_audio::AudioOutputs;
use module_audio::AudioSink;
use module_audio::EventAudio;
use module_audio::SinkKind;
use module_backlight::EventBacklight;
use module_bar::Action;
use module_bar::ActionBar;
use module_bar::ConfigBar;
use module_bar::Event;
use module_bar::EventBar;
use module_bar::EventClock;
use module_bar::EwwGen;
use module_bar::MenuId;
use module_bar::ServerId;
use module_bar::StateBar;
use module_bar::Window;
use module_bar::EWW_GEN_VAR;
use module_battery::Battery;
use module_battery::EventBattery;
use module_bluetooth::BtSnapshot;
use module_bluetooth::EventBluetooth;
use module_date::EventDate;
use module_dock::DockApp;
use module_dock::EventDock;
use module_search::App;
use module_search::EventSearch;
use module_shot::EventShot;
use module_shot::Shot;
use module_spaces::ActionSpaces;
use module_spaces::Client;
use module_spaces::EventSpaces;
use module_spaces::MoveTarget;
use module_spaces::Rect;
use module_spaces::Snapshot;
use module_spaces::WindowAddr;
use module_spaces::WorkspaceId;
use module_theme::EventTheme;
use module_theme::Theme;
use module_wifi::EventWifi;
use module_wifi::NetSnapshot;

/// The workspace the compositor puts minimized windows on. A special workspace
/// in reality, and its id is the compositor's to pick; the number here only has
/// to be one no ordinary workspace uses.
const HIDDEN: WorkspaceId = WorkspaceId(-98);

pub struct World {
    pub bar: StateBar,
    now: Millis,

    // What the machine can observe about the world.
    pub volume: u8,
    pub muted: bool,
    /// The outputs a listing would find, and the one sound is going to.
    pub sinks: Vec<AudioSink>,
    pub default_sink: String,
    pub brightness: u8,
    pub net: NetSnapshot,
    pub bt: BtSnapshot,
    pub dock: Vec<DockApp>,
    /// Dock ids the fake compositor has a window for, so a test can say which
    /// tiles should be wearing the running dot.
    pub dock_running: Vec<String>,
    /// The eww server the probe would find, if there is one. A takeover is this
    /// changing without ever being `None` in between, which is the shape of the
    /// real failure.
    eww: Option<ServerId>,
    /// Ids handed out so far, so a restarted server is never mistaken for the
    /// one it replaced.
    eww_started: u64,
    /// The generation eww's variable table is holding. A reload clears this
    /// without the server ever changing, which is the shape of the second
    /// failure: same socket, same inode, nothing left in it.
    eww_gen: Option<EwwGen>,
    /// Whether asking for a server produces one. False is a start that failed,
    /// which is the only way to watch what the machine does with a run of
    /// observations that find nothing.
    pub eww_starts: bool,
    /// The compositor's windows, and which workspace is being looked at.
    clients: Vec<Client>,
    focused: WorkspaceId,
    /// The compositor's monitors, by id, and the one the cursor is on.
    monitors: Vec<i32>,
    focused_monitor: i32,
    /// The thumbnails staged for minimized windows, so a test can see one
    /// taken and dropped again.
    thumbs: Vec<String>,

    /// Joining a network fails until this is cleared.
    pub wifi_fails: bool,
    /// Actions are answered immediately unless they are held here first.
    held: Vec<Action>,
    pub hold: bool,
    /// The capture the user is currently dragging out a region for.
    capturing: Option<api::JobId>,
    /// What a scan of the applications directories would find.
    pub apps: Vec<App>,
    /// Which compositor submap the fake compositor is in, so a test can see
    /// the launcher take the arrow keys and give them back.
    pub submap: bool,

    /// Everything that actually happened, in order.
    pub log: Vec<String>,
}

impl World {
    pub fn new() -> World {
        World {
            bar: StateBar::new(ConfigBar::new("/icons", "/cache", "/thumbs")),
            now: Millis::default(),
            volume: 50,
            muted: false,
            sinks: vec![
                AudioSink {
                    id: "speaker".into(),
                    name: "Speaker".into(),
                    kind: SinkKind::Speaker,
                },
                AudioSink {
                    id: "phones".into(),
                    name: "AirPods Pro".into(),
                    kind: SinkKind::Headphones,
                },
            ],
            default_sink: "speaker".into(),
            brightness: 40,
            net: NetSnapshot::default(),
            bt: BtSnapshot::default(),
            dock: Vec::new(),
            dock_running: Vec::new(),
            eww: Some(ServerId::new(1)),
            eww_started: 1,
            eww_gen: None,
            eww_starts: true,
            clients: Vec::new(),
            focused: WorkspaceId(1),
            monitors: vec![0],
            focused_monitor: 0,
            thumbs: Vec::new(),
            wifi_fails: false,
            held: Vec::new(),
            hold: false,
            capturing: None,
            apps: Vec::new(),
            submap: false,
            log: Vec::new(),
        }
    }

    /// Feed events in and settle: run every action they produced, and every
    /// action those produced, until nothing is left. This is the runtime's
    /// whole job, minus the waiting.
    pub fn feed(&mut self, events: &[Event]) -> &mut World {
        self.bar.handle_events(events);
        let mut queue = Vec::new();
        self.bar.emit_actions(&mut queue);
        self.drain(queue);
        self
    }

    /// What the probe sees now, sent in as the probe's own event: who is
    /// listening, and what their variable table is stamped with.
    pub fn eww_seen(&mut self) -> &mut World {
        let server = self.eww;
        let gen = self.eww_gen;
        self.feed(&[Event::Bar(EventBar::EwwObserved { server, gen })])
    }

    /// A read the probe took before the last republish landed, arriving after
    /// it. Says what eww held a moment ago, which is not what it holds now.
    pub fn eww_seen_stale(&mut self, gen: Option<EwwGen>) -> &mut World {
        let server = self.eww;
        self.feed(&[Event::Bar(EventBar::EwwObserved { server, gen })])
    }

    /// `eww reload`. The server never went anywhere — same process, same
    /// socket, same inode — and it has thrown away every variable it held,
    /// because re-reading the config puts each `defvar` back at its default.
    pub fn eww_reloaded(&mut self) -> &mut World {
        self.eww_gen = None;
        self.eww_seen()
    }

    /// What eww is holding for a var, as opposed to what the machine believes.
    pub fn eww_gen(&self) -> Option<EwwGen> {
        self.eww_gen
    }

    /// A client that could not connect forked itself into a server and rebound
    /// the socket. Nothing died: there was a server before and there is one
    /// after, and it is a different one.
    pub fn eww_taken_over(&mut self) -> &mut World {
        self.eww_started += 1;
        self.eww = Some(ServerId::new(self.eww_started));
        // A server nobody has published to holds the defaults, stamp included.
        self.eww_gen = None;
        self.eww_seen()
    }

    /// Nothing listening at all.
    pub fn eww_gone(&mut self) -> &mut World {
        self.eww = None;
        self.eww_seen()
    }

    pub fn menu(&mut self, menu: MenuId) -> &mut World {
        self.feed(&[Event::Bar(EventBar::MenuToggled { menu })])
    }

    pub fn close_menu(&mut self) -> &mut World {
        self.feed(&[Event::Bar(EventBar::MenuDismissed)])
    }

    /// Move the clock and tell the machine, the way the daemon's tick does.
    pub fn wait(&mut self, d: Millis) -> &mut World {
        self.now = self.now + d;
        let now = self.now;
        self.feed(&[Event::Clock(EventClock::Tick { now })])
    }

    /// Answer everything that was held while `hold` was set, in the order it
    /// was dispatched — the way a slow command finally returning would.
    pub fn release(&mut self) -> &mut World {
        self.hold = false;
        let held = std::mem::take(&mut self.held);
        self.drain(held);
        self
    }

    /// Deliver a sample the machine never asked for — a poll that was already
    /// in flight when something else changed.
    pub fn stale_sample(&mut self, event: Event) -> &mut World {
        self.feed(&[event])
    }

    fn drain(&mut self, mut queue: Vec<Action>) {
        let mut guard = 0;
        while !queue.is_empty() {
            guard += 1;
            assert!(guard < 100, "actions did not settle: {queue:?}");
            let mut next = Vec::new();
            for action in queue {
                if self.hold {
                    self.held.push(action);
                    continue;
                }
                let events = self.perform(action);
                self.bar.handle_events(&events);
                self.bar.emit_actions(&mut next);
            }
            queue = next;
        }
    }

    fn perform(&mut self, action: Action) -> Vec<Event> {
        self.log.push(describe(&action));
        match action {
            Action::Spaces(a) => self.spaces(a),
            Action::Audio(a) => self.audio(a),
            Action::Backlight(a) => self.backlight(a),
            Action::Battery(a) => self.battery(a),
            Action::Bluetooth(a) => self.bluetooth(a),
            Action::Date(_) => vec![Event::Date(EventDate::Observed {
                text: "Mon Aug 12  14:30".into(),
            })],
            Action::Dock(a) => self.dock_action(a),
            Action::Search(a) => self.search(a),
            Action::Shot(a) => self.shot(a),
            Action::Theme(_) => vec![Event::Theme(EventTheme::Observed { theme: Theme::Dark })],
            Action::Wifi(a) => self.wifi(a),
            Action::Bar(a) => self.eww_action(a),
        }
    }

    /// eww's half: starting a server puts a new one behind the socket, and the
    /// probe that follows is what tells the machine it is there.
    fn eww_action(&mut self, action: ActionBar) -> Vec<Event> {
        match action {
            ActionBar::EwwStart if self.eww_starts => {
                self.eww_started += 1;
                self.eww = Some(ServerId::new(self.eww_started));
                self.eww_gen = None;
                let (server, gen) = (self.eww, self.eww_gen);
                vec![Event::Bar(EventBar::EwwObserved { server, gen })]
            }
            ActionBar::EwwStart => Vec::new(),
            // The runtime answers an adopt by publishing every var again, the
            // stamp among them. That is the reconciler's job in the daemon;
            // here it is the one line of it this fake needs.
            ActionBar::EwwAdopt { .. } => {
                self.eww_gen = self.bar.vars().get(EWW_GEN_VAR).and_then(EwwGen::parse);
                Vec::new()
            }
        }
    }

    /// The compositor's half of a Space: answer a look, carry out a move, and
    /// let the window follow it the way `follow = true` does.
    fn spaces(&mut self, action: ActionSpaces) -> Vec<Event> {
        match action {
            ActionSpaces::Look { id } => {
                let snapshot = Snapshot {
                    focused: self.focused,
                    active: self
                        .clients
                        .iter()
                        .find(|c| c.workspace == self.focused)
                        .map(|c| c.addr.clone()),
                    clients: self.clients.clone(),
                    monitors: self.monitors.clone(),
                    focused_monitor: self.focused_monitor,
                };
                vec![
                    Event::Spaces(EventSpaces::Sampled { id, snapshot }),
                    Event::Spaces(EventSpaces::Finished { id }),
                ]
            }
            ActionSpaces::Move { id, addr, to } => {
                self.move_window(&addr, to);
                vec![Event::Spaces(EventSpaces::Finished { id })]
            }
            ActionSpaces::Minimize {
                id,
                addr,
                thumb,
                to,
                ..
            } => {
                self.thumbs.push(thumb);
                self.move_window(&addr, to);
                vec![Event::Spaces(EventSpaces::Finished { id })]
            }
            ActionSpaces::Focus { workspace } => {
                self.focused = workspace;
                Vec::new()
            }
            ActionSpaces::Close { addr } => {
                self.clients.retain(|c| c.addr != addr);
                Vec::new()
            }
            ActionSpaces::Forget { thumb } => {
                self.thumbs.retain(|t| t != &thumb);
                Vec::new()
            }
        }
    }

    /// Carry out a move, and let the window take the focus with it the way
    /// `follow = true` does — except into the hidden workspace, which is the
    /// one destination nothing follows a window to.
    fn move_window(&mut self, addr: &WindowAddr, to: MoveTarget) {
        let (workspace, name) = match to {
            MoveTarget::Empty => {
                let w = self.empty_workspace();
                (w, w.to_string())
            }
            MoveTarget::Workspace(w) => (w, w.to_string()),
            MoveTarget::Hidden(name) => (HIDDEN, name),
        };
        for c in &mut self.clients {
            if &c.addr == addr {
                c.workspace = workspace;
                c.workspace_name = name.clone();
            }
        }
        if workspace != HIDDEN {
            self.focused = workspace;
        }
    }

    /// The lowest workspace with nothing on it, which is what the compositor
    /// hands out for `empty`.
    fn empty_workspace(&self) -> WorkspaceId {
        (1..)
            .map(WorkspaceId)
            .find(|w| !self.clients.iter().any(|c| c.workspace == *w))
            .unwrap_or(WorkspaceId(1))
    }

    /// A window appears on the focused workspace.
    pub fn open_window(&mut self, addr: &str) -> &mut World {
        self.clients.push(Client {
            addr: WindowAddr::parse(addr).expect("an address"),
            workspace: self.focused,
            workspace_name: self.focused.to_string(),
            fullscreen: false,
            floating: true,
            monitor: 0,
            geometry: Rect {
                x: 0,
                y: 0,
                width: 800,
                height: 600,
            },
            class: "firefox".to_string(),
            title: "Mozilla Firefox".to_string(),
            pid: 0,
        });
        self.compositor_moved()
    }

    /// Monitors were plugged in or taken away, which the compositor announces.
    pub fn set_monitors(&mut self, ids: &[i32]) -> &mut World {
        self.monitors = ids.to_vec();
        self.compositor_moved()
    }

    /// The cursor crossed onto another monitor, which the compositor announces.
    pub fn focus_monitor(&mut self, id: i32) -> &mut World {
        self.focused_monitor = id;
        self.compositor_moved()
    }

    /// The user switched a window between tiled and floating.
    pub fn set_tiled(&mut self, addr: &str, on: bool) -> &mut World {
        let addr = WindowAddr::parse(addr).expect("an address");
        for c in &mut self.clients {
            if c.addr == addr {
                c.floating = !on;
            }
        }
        self.compositor_moved()
    }

    /// The user pressed fullscreen on a window, or left it.
    pub fn set_fullscreen(&mut self, addr: &str, on: bool) -> &mut World {
        let addr = WindowAddr::parse(addr).expect("an address");
        for c in &mut self.clients {
            if c.addr == addr {
                c.fullscreen = on;
            }
        }
        self.compositor_moved()
    }

    /// Which workspace the user is looking at.
    pub fn switch_to(&mut self, workspace: i32) -> &mut World {
        self.focused = WorkspaceId(workspace);
        self.compositor_moved()
    }

    /// The compositor said something happened, which is all it ever says.
    pub fn compositor_moved(&mut self) -> &mut World {
        self.feed(&[module_bar::ModuleId::Spaces.due()])
    }

    /// Which workspace a window is on, as the fake compositor has it.
    pub fn workspace_of(&self, addr: &str) -> Option<i32> {
        let addr = WindowAddr::parse(addr).expect("an address");
        self.clients
            .iter()
            .find(|c| c.addr == addr)
            .map(|c| c.workspace.0)
    }

    pub fn window_count(&self) -> usize {
        self.clients.len()
    }

    fn audio(&mut self, action: module_audio::ActionAudio) -> Vec<Event> {
        use module_audio::ActionAudio;
        match action {
            ActionAudio::Sample => vec![Event::Audio(EventAudio::Observed {
                audio: Audio {
                    volume: self.volume,
                    muted: self.muted,
                },
            })],
            ActionAudio::Set { percent } => {
                self.volume = percent;
                vec![Event::Audio(EventAudio::Finished)]
            }
            ActionAudio::SampleOutputs => vec![Event::Audio(EventAudio::OutputsObserved {
                outputs: AudioOutputs {
                    sinks: self.sinks.clone(),
                    default: self.default_sink.clone(),
                },
            })],
            ActionAudio::SetDefaultOutput { id } => {
                self.default_sink = id;
                vec![Event::Audio(EventAudio::OutputSwitched { ok: true })]
            }
        }
    }

    fn backlight(&mut self, action: module_backlight::ActionBacklight) -> Vec<Event> {
        use module_backlight::ActionBacklight;
        match action {
            ActionBacklight::Sample => vec![Event::Backlight(EventBacklight::Observed {
                percent: self.brightness,
            })],
            ActionBacklight::Set { percent } => {
                self.brightness = percent;
                vec![Event::Backlight(EventBacklight::Finished)]
            }
        }
    }

    fn battery(&mut self, action: module_battery::ActionBattery) -> Vec<Event> {
        use module_battery::ActionBattery;
        match action {
            ActionBattery::Sample { .. } => vec![Event::Battery(EventBattery::Observed {
                reading: module_battery::Reading {
                    battery: Battery {
                        percent: 80,
                        charging: false,
                    },
                    ..module_battery::Reading::default()
                },
                history: Vec::new(),
            })],
            ActionBattery::SampleProcs { .. } => {
                vec![Event::Battery(EventBattery::ProcsObserved {
                    procs: Vec::new(),
                })]
            }
            ActionBattery::Render { id, .. } => {
                vec![Event::Battery(EventBattery::Finished { id, ok: true })]
            }
            ActionBattery::RenderGraph { id, .. } => {
                vec![Event::Battery(EventBattery::GraphFinished { id, ok: true })]
            }
        }
    }

    fn bluetooth(&mut self, action: module_bluetooth::ActionBluetooth) -> Vec<Event> {
        use module_bluetooth::ActionBluetooth;
        match action {
            ActionBluetooth::Sample => vec![Event::Bluetooth(EventBluetooth::Observed {
                bt: self.bt.clone(),
            })],
            ActionBluetooth::Scan | ActionBluetooth::Notify { .. } => Vec::new(),
            ActionBluetooth::SetPowered { id, on } => {
                self.bt.powered = on;
                vec![Event::Bluetooth(EventBluetooth::Finished { id, ok: true })]
            }
            ActionBluetooth::Connect { id, mac } => {
                for d in &mut self.bt.devices {
                    if d.mac == mac {
                        d.connected = true;
                    }
                }
                vec![Event::Bluetooth(EventBluetooth::Finished { id, ok: true })]
            }
            ActionBluetooth::Disconnect { id, mac } => {
                for d in &mut self.bt.devices {
                    if d.mac == mac {
                        d.connected = false;
                    }
                }
                vec![Event::Bluetooth(EventBluetooth::Finished { id, ok: true })]
            }
        }
    }

    fn dock_action(&mut self, action: module_dock::ActionDock) -> Vec<Event> {
        use module_dock::ActionDock;
        match action {
            ActionDock::Sample => vec![Event::Dock(EventDock::Observed {
                apps: self.dock.clone(),
            })],
            ActionDock::SampleRunning { ids } => vec![Event::Dock(EventDock::Running {
                ids: ids
                    .into_iter()
                    .filter(|id| self.dock_running.contains(id))
                    .collect(),
            })],
            ActionDock::Launch { .. } => Vec::new(),
            ActionDock::Write { apps } => {
                self.dock = apps;
                Vec::new()
            }
        }
    }

    /// A scan answers immediately: there is no user holding anything up, and
    /// the directories it would read are this field.
    fn search(&mut self, action: module_search::ActionSearch) -> Vec<Event> {
        use module_search::ActionSearch;
        match action {
            ActionSearch::Index { id } => vec![
                Event::Search(EventSearch::Indexed {
                    apps: self.apps.clone(),
                }),
                Event::Search(EventSearch::Finished { id }),
            ],
            ActionSearch::Launch { .. } => Vec::new(),
            ActionSearch::Keys { grabbed } => {
                self.submap = grabbed;
                Vec::new()
            }
        }
    }

    fn shot(&mut self, action: module_shot::ActionShot) -> Vec<Event> {
        use module_shot::ActionShot;
        match action {
            // Answered by the test calling `capture_finished`, because the user
            // is holding the mouse in the middle of it.
            ActionShot::Capture { id } => {
                self.capturing = Some(id);
                Vec::new()
            }
            ActionShot::Copy { .. } | ActionShot::Save { .. } | ActionShot::Delete { .. } => {
                Vec::new()
            }
        }
    }

    fn wifi(&mut self, action: module_wifi::ActionWifi) -> Vec<Event> {
        use module_wifi::ActionWifi;
        match action {
            ActionWifi::Sample => vec![Event::Wifi(EventWifi::Observed {
                net: self.net.clone(),
            })],
            ActionWifi::Scan | ActionWifi::Notify { .. } => Vec::new(),
            ActionWifi::SetEnabled { id, on } => {
                self.net.enabled = on;
                if !on {
                    self.net.connected = None;
                    self.net.networks.iter_mut().for_each(|n| n.active = false);
                }
                vec![Event::Wifi(EventWifi::Finished {
                    id,
                    ok: true,
                    detail: None,
                })]
            }
            ActionWifi::Connect { id, ssid } => {
                let ok = !self.wifi_fails;
                if ok {
                    self.net.connected = Some(ssid.clone());
                    for n in &mut self.net.networks {
                        n.active = n.ssid == ssid;
                    }
                }
                vec![Event::Wifi(EventWifi::Finished {
                    id,
                    ok,
                    detail: None,
                })]
            }
        }
    }

    /// The user finished dragging out a region.
    pub fn capture_finished(&mut self, path: &str, width: u32, height: u32) -> &mut World {
        self.feed(&[Event::Shot(EventShot::Staged {
            shot: Shot {
                path: path.into(),
                width,
                height,
            },
        })]);
        if let Some(id) = self.capturing.take() {
            self.feed(&[Event::Shot(EventShot::Finished { id })]);
        }
        self
    }

    /// Whether this window, on this monitor, should be up.
    pub fn has_window(&self, window: Window) -> bool {
        self.bar.windows().contains(&window)
    }

    pub fn windows(&self) -> Vec<String> {
        self.bar.windows().into_iter().map(|w| w.name()).collect()
    }

    pub fn var(&self, name: &str) -> String {
        self.bar
            .vars()
            .get(name)
            .unwrap_or_else(|| panic!("no such var: {name}"))
            .to_string()
    }

    /// Bar dropdowns only — the screenshot preview is not one of them.
    pub fn menus_open(&self) -> Vec<String> {
        let bar_menus: Vec<String> = MenuId::ALL.iter().map(|m| m.window()).collect();
        self.windows()
            .into_iter()
            .filter(|w| bar_menus.contains(w))
            .collect()
    }

    pub fn notifications(&self) -> Vec<&str> {
        self.log
            .iter()
            .filter_map(|l| l.strip_prefix("notify "))
            .collect()
    }

    pub fn counts(&self) -> BTreeMap<&str, usize> {
        let mut counts = BTreeMap::new();
        for line in &self.log {
            let head = line.split(' ').next().unwrap_or(line);
            *counts.entry(head).or_insert(0) += 1;
        }
        counts
    }
}

fn describe(action: &Action) -> String {
    use module_bluetooth::ActionBluetooth as Bt;
    use module_dock::ActionDock as Dock;
    use module_search::ActionSearch as Search;
    use module_shot::ActionShot as Shot;
    use module_spaces::ActionSpaces as Spaces;
    use module_wifi::ActionWifi as Wifi;
    match action {
        Action::Audio(a) => format!("audio {a:?}"),
        Action::Backlight(a) => format!("backlight {a:?}"),
        Action::Battery(a) => format!("battery {a:?}"),
        Action::Date(_) => "sample date".into(),
        Action::Theme(_) => "sample theme".into(),
        Action::Bluetooth(Bt::Notify { body }) => format!("notify {body}"),
        Action::Bluetooth(a) => format!("bt {a:?}"),
        Action::Dock(Dock::Launch { cmd }) => format!("launch {cmd}"),
        Action::Dock(Dock::Write { apps }) => format!(
            "persist-dock {}",
            apps.iter()
                .map(|a| a.id.as_str())
                .collect::<Vec<_>>()
                .join(",")
        ),
        Action::Dock(a) => format!("dock {a:?}"),
        Action::Search(Search::Launch { exec }) => format!("launch {exec}"),
        Action::Search(Search::Index { .. }) => "index-apps".into(),
        Action::Search(Search::Keys { grabbed }) => format!("search-keys {grabbed}"),
        Action::Shot(Shot::Capture { .. }) => "shot-capture".into(),
        Action::Shot(Shot::Save { path }) => format!("shot-save {path}"),
        Action::Shot(a) => format!("shot {a:?}"),
        Action::Spaces(Spaces::Look { .. }) => "look".into(),
        Action::Spaces(a) => format!("spaces {a:?}"),
        Action::Wifi(Wifi::Notify { body }) => format!("notify {body}"),
        Action::Wifi(Wifi::Scan) => "wifi-scan".into(),
        Action::Wifi(a) => format!("wifi {a:?}"),
        Action::Bar(ActionBar::EwwStart) => "eww-start".into(),
        Action::Bar(ActionBar::EwwAdopt { .. }) => "eww-adopt".into(),
    }
}
