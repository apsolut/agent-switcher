//! The app's state, the per-frame loop and the actions the screens ask for.

use crate::agent::{self, AgentEvent, Run, TurnRequest};
use crate::harness::{self, Board};
use crate::model::*;
use crate::theme::{self, Palette};
use crate::tools::{self, GitState};
use eframe::egui::{self, pos2, vec2, Pos2};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Route {
    NewThread,
    Thread(u64),
    Settings,
    Board(u64),
    Usage,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Popup {
    None,
    Model,
    Mode,
    ProjectPicker,
    ProjectFilter,
    AddScript,
    About,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SettingsSection {
    General,
    Chat,
    Sidebar,
    Providers,
    Instructions,
    Privacy,
    Harness,
    Help,
    About,
}

pub enum Action {
    Go(Route),
    Back,
    Forward,
    NewThreadIn(Option<u64>),
    Send,
    Stop(u64),
    /// Queued follow-ups: send one now (stops the current turn), edit it, or drop it.
    QueueSendNow(u64, usize),
    QueueEdit(u64, usize),
    QueueRemove(u64, usize),
    QueueMove(u64, usize, isize),
    QueueEditStart(u64, usize),
    QueueEditSave,
    QueueEditCancel,
    /// Put an earlier prompt (and its attachments) back in the message box.
    ReusePrompt(String, Vec<String>),
    /// Send an earlier prompt again to its thread (queued if the agent is busy).
    SendAgain(u64, String, Vec<String>),
    ScrollTo(u64, usize),
    AddProject,
    RemoveProject(u64),
    TogglePinProject(u64),
    RenameStart(u64),
    RenameCommit,
    RenameCancel,
    AskDelete(u64),
    Delete(u64),
    TogglePin(u64),
    Settle(u64),
    Unsettle(u64),
    Archive(u64),
    SetCfg(TurnConfig),
    OpenPopup(Popup, Pos2),
    ClosePopup,
    OpenVsCode(String),
    OpenFolder(String),
    GitInit(String),
    RunInTerminal(String),
    /// Runs a harness script (POSIX sh) in the terminal drawer through Git Bash.
    RunHarness(String),
    /// A night: always its own new Git Bash tab, so other tools never type into it.
    RunNight(String),
    SaveScript,
    RemoveScript(usize),
    Attach,
    RefreshGit,
    SelectDiff(usize),
    /// Terminal tabs: a new one (in the current project, with this shell), close one, pick one.
    TerminalNew(Option<String>),
    TerminalClose(usize),
    TerminalSelect(usize),
    /// Answer an approval request: (thread, index in its pending list, decision).
    Approve(u64, usize, agent::Decision),
    Install(bool),
    Uninstall,
    /// Remove the copy installed under the old name "Agent Desk".
    RemoveOldCopy,
    Toast(String),
    CopyText(String),
    Window(egui::ViewportCommand),
}

/// One prompt: what was typed and the files or pictures attached to it.
#[derive(Clone, Debug, Default)]
pub struct Draft {
    pub text: String,
    pub attachments: Vec<String>,
}

/// An agent waiting for a yes or no.
#[derive(Clone, Debug)]
pub struct Pending {
    pub id: agent::ApprovalId,
    pub tool: String,
    pub title: String,
    pub detail: String,
    pub at: i64,
}

pub struct ShotState {
    pub path: String,
    pub frames: u32,
    pub requested: bool,
    pub done: Arc<AtomicBool>,
}

pub struct App {
    pub store: Store,
    pub persist: bool,
    pub route: Route,
    pub back: Vec<Route>,
    pub fwd: Vec<Route>,
    pub draft_project: Option<u64>,
    pub draft_cfg: TurnConfig,
    pub composer: String,
    pub attachments: Vec<String>,
    pub runs: HashMap<u64, Run>,
    pub stderr_tail: HashMap<u64, Vec<String>>,
    pub got_done: HashMap<u64, bool>,
    pub queued: HashMap<u64, Vec<Draft>>,
    pub thumbs: crate::rich::Thumbs,
    pub search: String,
    pub filter_project: Option<u64>,
    pub settled_open: bool,
    pub sidebar_open: bool,
    pub show_details: bool,
    pub show_terminal: bool,
    pub show_changes: bool,
    pub popup: Popup,
    pub popup_anchor: Pos2,
    pub popup_opened_frame: u64,
    pub rename: Option<(u64, String)>,
    pub confirm_delete: Option<u64>,
    pub git: Option<(String, GitState)>,
    pub git_rx: Option<Receiver<(String, GitState)>>,
    pub git_at: Option<Instant>,
    pub diff_sel: Option<usize>,
    pub diff_text: String,
    pub terms: Vec<crate::term::Term>,
    pub active_term: usize,
    /// Approval requests waiting for an answer, per thread.
    pub pending: HashMap<u64, Vec<Pending>>,
    /// Tools the person allowed for the rest of a chat (Claude): (thread, tool).
    pub allowed_tools: std::collections::HashSet<(u64, String)>,
    /// Replies being written live: (thread, reply key) -> message index.
    pub streaming: HashMap<(u64, String), usize>,
    pub install_desktop: bool,
    pub install_note: String,
    pub focus_terminal: bool,
    /// Board: which agent "Start a night" uses, and whether setup also wires CLAUDE.md.
    pub night_agent: String,
    /// The terminal font setting changed: load fonts again.
    pub fonts_dirty: bool,
    pub harness_wire: bool,
    /// Boards the person chose to read although their protocol is newer than the pin.
    pub read_anyway: std::collections::HashSet<u64>,
    /// For checks: switch to this theme at frame 60 (--switch-theme).
    pub switch_theme: Option<ThemePref>,
    /// `--view about`: open the Credits section (screenshots only).
    pub credits_open: bool,
    /// What Claude last reported about its analytics (shown in Settings → Privacy).
    pub claude_analytics_off: Option<bool>,
    pub instructions_project: Option<u64>,
    pub board: Option<(u64, Board, Instant)>,
    pub board_summaries: HashMap<u64, (usize, usize, bool)>,
    pub board_summary_at: Option<Instant>,
    pub versions: HashMap<Provider, Option<String>>,
    pub ver_rx: Option<Receiver<(Provider, Option<String>)>>,
    pub shot: Option<ShotState>,
    pub settings_section: SettingsSection,
    pub script_name: String,
    pub script_cmd: String,
    pub toast: Option<(String, Instant)>,
    pub palette: Palette,
    pub dirty: bool,
    pub last_save: Instant,
    pub file_cache: Option<(String, Vec<String>)>,
    pub frame_no: u64,
    pub focus_composer: bool,
    pub machine: String,
    pub custom_model: String,
    pub suggestion_count: usize,
    pub accept_suggestion: bool,
    pub right_tab: RightTab,
    /// A queued message being edited in place: (thread, index, text).
    pub queue_edit: Option<(u64, usize, String)>,
    /// Scroll the timeline to this message: (thread, message index).
    pub scroll_to_msg: Option<(u64, usize)>,
    pub focus_queue_edit: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RightTab {
    Prompts,
    Changes,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, shot: Option<String>) -> Self {
        let demo = shot.is_some();
        // `--view thread|board|settings|changes` picks what a `--screenshot` picture shows.
        let args: Vec<String> = std::env::args().collect();
        let view = args.iter().position(|a| a == "--view").and_then(|i| args.get(i + 1).cloned()).unwrap_or_default();
        // `--view welcome`: a first start (no projects yet).
        let mut store = if demo && view == "welcome" { Store::default() } else if demo { demo_store() } else { Store::load() };
        let mut start_route = Route::NewThread;
        // `--theme ghibli|paper|carbon|light|dark` for a `--screenshot` picture.
        if demo {
            if let Some(t) = args.iter().position(|a| a == "--theme").and_then(|i| args.get(i + 1)) {
                store.settings.theme = match t.as_str() {
                    "ghibli" => ThemePref::Ghibli,
                    "paper" => ThemePref::Paper,
                    "carbon" => ThemePref::Carbon,
                    "dark" => ThemePref::Dark,
                    _ => ThemePref::Light,
                };
            }
            if let Some(tf) = args.iter().position(|a| a == "--term-font").and_then(|i| args.get(i + 1)) {
                store.settings.terminal_font = tf.clone();
            }
        }
        if demo {
            match view.as_str() {
                "thread" | "changes" | "prompts" => {
                    if let Some(id) = demo_thread(&mut store) {
                        start_route = Route::Thread(id);
                    }
                }
                "board" | "board-changes" => {
                    // A project with a harness to picture: AGENT_SWITCHYARD_DEMO_BOARD, else none.
                    if let Some(path) = std::env::var("AGENT_SWITCHYARD_DEMO_BOARD").ok().filter(|p| std::path::Path::new(p).join(".apsolut-agents").is_dir()) {
                        let pid = store.add_project(&path);
                        start_route = Route::Board(pid);
                    }
                }
                "settings" => start_route = Route::Settings,
                _ => {}
            }
        }
        let draft_project = if demo {
            store.projects.first().map(|p| p.id)
        } else {
            store.last_project.filter(|id| store.projects.iter().any(|p| p.id == *id))
        };
        let draft_cfg = store.default_cfg();
        let (tx, rx) = channel();
        agent::spawn_versions(store.settings.all_commands(), tx);
        let palette = theme::LIGHT;
        theme::apply(&cc.egui_ctx, &palette);
        let show_changes = view == "changes" || view == "board-changes" || view == "prompts";
        let demo_composer = if view == "thread" { "Now make the **footer** match:\n- same spacing as `site.css`\n- links from @src/footer.html".to_string() } else { String::new() };
        let mut demo_queue: HashMap<u64, Vec<Draft>> = HashMap::new();
        if let (true, Route::Thread(id)) = (view == "thread" || view == "prompts", start_route) {
            demo_queue.insert(
                id,
                vec![
                    Draft { text: "Also check the header on phones".into(), attachments: vec![] },
                    Draft { text: "Then run the tests".into(), attachments: vec![] },
                ],
            );
        }
        let mut app = App {
            persist: !demo,
            route: start_route,
            back: Vec::new(),
            fwd: Vec::new(),
            draft_project,
            draft_cfg,
            composer: demo_composer,
            attachments: Vec::new(),
            runs: HashMap::new(),
            stderr_tail: HashMap::new(),
            got_done: HashMap::new(),
            queued: demo_queue,
            thumbs: Default::default(),
            search: String::new(),
            filter_project: None,
            settled_open: false,
            sidebar_open: true,
            show_details: demo && start_route == Route::NewThread && view != "welcome",
            show_terminal: view == "changes",
            show_changes,
            popup: Popup::None,
            popup_anchor: pos2(0.0, 0.0),
            popup_opened_frame: 0,
            rename: None,
            confirm_delete: None,
            git: None,
            git_rx: None,
            git_at: None,
            diff_sel: None,
            diff_text: String::new(),
            terms: Vec::new(),
            active_term: 0,
            pending: HashMap::new(),
            allowed_tools: Default::default(),
            streaming: HashMap::new(),
            install_desktop: false,
            install_note: String::new(),
            focus_terminal: false,
            night_agent: String::new(),
            fonts_dirty: false,
            harness_wire: false,
            read_anyway: Default::default(),
            switch_theme: if demo && args.iter().any(|a| a == "--switch-theme") { Some(ThemePref::Carbon) } else { None },
            credits_open: view == "about",
            claude_analytics_off: None,
            instructions_project: None,
            board: None,
            board_summaries: HashMap::new(),
            board_summary_at: None,
            versions: HashMap::new(),
            ver_rx: Some(rx),
            shot: shot.map(|path| ShotState { path, frames: 0, requested: false, done: Arc::new(AtomicBool::new(false)) }),
            settings_section: SettingsSection::General,
            script_name: String::new(),
            script_cmd: String::new(),
            toast: None,
            palette,
            dirty: false,
            last_save: Instant::now(),
            file_cache: None,
            frame_no: 0,
            focus_composer: !demo,
            // Pictures (README screenshots) never show this computer's real name.
            machine: if demo { "my-computer".to_string() } else { tools::machine_name() },
            custom_model: String::new(),
            suggestion_count: 0,
            accept_suggestion: false,
            right_tab: if show_changes && view != "prompts" { RightTab::Changes } else { RightTab::Prompts },
            queue_edit: None,
            scroll_to_msg: None,
            focus_queue_edit: false,
            store,
        };
        if view == "harness-settings" || view == "help" {
            if view == "harness-settings" {
                if let Ok(p) = std::env::var("AGENT_SWITCHYARD_DEMO_BOARD") {
                    app.store.add_project(&p);
                }
            }
            app.route = Route::Settings;
            app.settings_section = if view == "help" { SettingsSection::Help } else { SettingsSection::Harness };
            app.show_details = false;
        }
        if view == "board-setup" {
            if let Some(pid) = app.store.projects.first().map(|p| p.id) {
                app.route = Route::Board(pid);
                app.show_details = false;
            }
        }
        if view == "privacy" || view == "about" || view == "providers" {
            app.route = Route::Settings;
            app.settings_section = match view.as_str() {
                "about" => SettingsSection::About,
                "providers" => SettingsSection::Providers,
                _ => SettingsSection::Privacy,
            };
            app.show_details = false;
        }
        // `--view terminal`: a picture of the terminal drawer running a command.
        if view == "terminal" {
            app.route = Route::NewThread;
            app.show_details = false;
            let c = cc.egui_ctx.clone();
            if let Ok(mut t) = crate::term::Term::spawn("pwsh", &std::env::temp_dir().to_string_lossy(), "pwsh · sites".into(), move || c.request_repaint()) {
                t.run_line("Write-Host 'Agent Switchyard terminal' -ForegroundColor Cyan; git --version; Get-ChildItem | Select-Object -First 5");
                app.terms.push(t);
                app.show_terminal = true;
            }
        }
        app
    }

    // ---------- small lookups ----------

    pub fn current_thread(&self) -> Option<&Thread> {
        match self.route {
            Route::Thread(id) => self.store.thread(id),
            _ => None,
        }
    }

    /// The project the screen is about: the open thread's, or the one picked for a new thread.
    pub fn current_project(&self) -> Option<&Project> {
        match self.route {
            Route::Thread(id) => self.store.thread(id).and_then(|t| self.store.project(t.project)),
            Route::Board(pid) => self.store.project(Some(pid)),
            _ => self.store.project(self.draft_project),
        }
    }

    pub fn current_cfg(&self) -> TurnConfig {
        self.current_thread().map(|t| t.cfg.clone()).unwrap_or_else(|| self.draft_cfg.clone())
    }

    pub fn is_running(&self, thread: u64) -> bool {
        self.runs.contains_key(&thread)
    }

    pub fn provider_installed(&self, p: Provider) -> Option<bool> {
        self.versions.get(&p).map(|v| v.is_some())
    }

    pub fn toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    fn go(&mut self, r: Route) {
        if r != self.route {
            self.back.push(self.route);
            self.fwd.clear();
            self.route = r;
        }
        if let Route::Thread(id) = r {
            if let Some(t) = self.store.thread_mut(id) {
                t.unread = false;
            }
            self.focus_composer = true;
        }
        self.popup = Popup::None;
    }

    // ---------- the frame ----------

    pub fn frame(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.frame_no += 1;
        self.poll(&ctx);

        if self.frame_no == 60 {
            if let Some(t) = self.switch_theme.take() {
                self.store.settings.theme = t;
            }
        }
        let want = match self.store.settings.theme {
            ThemePref::Light => theme::LIGHT,
            ThemePref::Dark => theme::DARK,
            ThemePref::Ghibli => theme::GHIBLI,
            ThemePref::Paper => theme::PAPER,
            ThemePref::Carbon => theme::CARBON,
            ThemePref::System => {
                if ctx.global_style().visuals.dark_mode && ctx.system_theme() == Some(egui::Theme::Dark) {
                    theme::DARK
                } else if ctx.system_theme() == Some(egui::Theme::Dark) {
                    theme::DARK
                } else {
                    theme::LIGHT
                }
            }
        };
        if std::mem::take(&mut self.fonts_dirty) {
            theme::install_fonts(&ctx, &want, &self.store.settings.terminal_font);
        }
        if want.name != self.palette.name || self.frame_no == 1 {
            // Fonts only change when the theme's own families differ.
            let fonts_change = want.sans_fonts != self.palette.sans_fonts || want.mono_fonts != self.palette.mono_fonts || self.frame_no == 1;
            self.palette = want;
            if fonts_change {
                theme::install_fonts(&ctx, &self.palette, &self.store.settings.terminal_font);
            }
            theme::apply(&ctx, &self.palette);
        }

        self.clipboard_and_drops(&ctx);
        let mut actions: Vec<Action> = Vec::new();
        self.draw(ui, &mut actions);
        for a in actions {
            self.apply(a, &ctx);
        }

        if self.dirty && self.persist && self.last_save.elapsed() > Duration::from_millis(800) {
            self.store.save();
            self.dirty = false;
            self.last_save = Instant::now();
        }

        // Keep drawing while agents or commands run (spinners, elapsed time).
        if !self.runs.is_empty() || self.shot.is_some() {
            ctx.request_repaint_after(Duration::from_millis(if self.shot.is_some() { 16 } else { 120 }));
        } else {
            ctx.request_repaint_after(Duration::from_secs(2));
        }
        self.screenshot_step(&ctx);
    }

    fn screenshot_step(&mut self, ctx: &egui::Context) {
        // Wait for every agent's version check (each gives up after 15 s), so the picture shows
        // what was found.
        let versions_ready = self.versions.len() >= Provider::ALL.len();
        let Some(shot) = &mut self.shot else { return };
        shot.frames += 1;
        if shot.done.load(Ordering::SeqCst) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if shot.frames >= 120 && (versions_ready || shot.frames >= 2400) && !shot.requested {
            shot.requested = true;
            let path = shot.path.clone();
            let done = shot.done.clone();
            let c2 = ctx.clone();
            ctx.request_screenshot(move |img| {
                let [w, h] = img.size;
                let mut buf = Vec::with_capacity(w * h * 4);
                for px in &img.pixels {
                    buf.extend_from_slice(&px.to_srgba_unmultiplied());
                }
                if let Some(dir) = std::path::Path::new(&path).parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                if let Err(e) = image::save_buffer(&path, &buf, w as u32, h as u32, image::ColorType::Rgba8) {
                    eprintln!("Could not save the picture: {e}");
                }
                done.store(true, Ordering::SeqCst);
                c2.request_repaint();
            });
        }
        // A fallback in case the picture never arrives.
        if shot.frames > 900 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        ctx.request_repaint();
    }

    fn poll(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.ver_rx {
            while let Ok((p, v)) = rx.try_recv() {
                self.versions.insert(p, v);
            }
        }
        if let Some(rx) = &self.git_rx {
            if let Ok(g) = rx.try_recv() {
                self.git = Some(g);
                self.git_rx = None;
                self.reload_diff();
            }
        }
        // Agent events.
        let ids: Vec<u64> = self.runs.keys().copied().collect();
        for id in ids {
            let mut events = Vec::new();
            let mut stall = false;
            if let Some(run) = self.runs.get(&id) {
                while let Ok(ev) = run.rx.try_recv() {
                    events.push(ev);
                }
                let mins = self.store.settings.stall_minutes;
                // Waiting for the user's answer isn't a stall.
                let waiting = self.pending.get(&id).map(|p| !p.is_empty()).unwrap_or(false);
                if mins > 0 && !run.stopping && !waiting && run.last_output.lock().unwrap().elapsed() > Duration::from_secs(mins as u64 * 60) {
                    stall = true;
                }
            }
            if stall {
                if let Some(run) = self.runs.get_mut(&id) {
                    run.stop();
                }
                self.push_msg(id, Role::Notice, format!("Stopped: no output for {} minutes.", self.store.settings.stall_minutes), String::new());
            }
            for ev in events {
                self.on_event(id, ev, ctx);
            }
        }
        // Git and board refresh.
        if self.show_changes {
            let due = self.git_at.map(|t| t.elapsed() > Duration::from_secs(5)).unwrap_or(true);
            if due && self.git_rx.is_none() {
                self.refresh_git();
            }
        }
        if let Route::Board(pid) = self.route {
            let due = match &self.board {
                Some((p, _, at)) => *p != pid || at.elapsed() > Duration::from_secs(2),
                None => true,
            };
            if due {
                if let Some(ws) = self.store.project(Some(pid)).and_then(|p| harness::workspace_for(&p.path)) {
                    self.board = Some((pid, harness::load(&ws), Instant::now()));
                } else {
                    self.board = None;
                }
            }
        }
        if self.store.settings.show_harness
            && self.board_summary_at.map(|t| t.elapsed() > Duration::from_secs(5)).unwrap_or(true)
        {
            self.board_summary_at = Some(Instant::now());
            self.board_summaries.clear();
            for p in &self.store.projects {
                if let Some(ws) = harness::workspace_for(&p.path) {
                    let b = harness::load(&ws);
                    let running = b.lanes.iter().filter(|l| l.running).count();
                    self.board_summaries.insert(p.id, (b.waiting_on_you().len(), running, b.andon.is_some()));
                }
            }
        }
    }

    fn push_msg(&mut self, id: u64, role: Role, text: String, detail: String) {
        if let Some(t) = self.store.thread_mut(id) {
            t.messages.push(Message { role, text, detail, at: now(), attachments: Vec::new(), sent_with: String::new() });
            t.updated = now();
        }
        self.dirty = true;
    }

    fn on_event(&mut self, id: u64, ev: AgentEvent, ctx: &egui::Context) {
        match ev {
            AgentEvent::Session(s) => {
                if let Some(t) = self.store.thread_mut(id) {
                    t.session_id = Some(s);
                }
                self.dirty = true;
            }
            AgentEvent::AnalyticsOff(off) => self.claude_analytics_off = Some(off),
            AgentEvent::TextDelta { key, text } => {
                let k = (id, key);
                let idx = self.streaming.get(&k).copied();
                let mut appended = false;
                if let (Some(i), Some(t)) = (idx, self.store.thread_mut(id)) {
                    if let Some(m) = t.messages.get_mut(i) {
                        m.text.push_str(&text);
                        appended = true;
                    }
                }
                if !appended {
                    self.push_msg(id, Role::Assistant, text, String::new());
                    let n = self.store.thread(id).map(|t| t.messages.len()).unwrap_or(1);
                    self.streaming.insert(k, n - 1);
                }
                self.dirty = true;
            }
            AgentEvent::Text { key, text } => {
                // The finished reply replaces what the live pieces built.
                match self.streaming.remove(&(id, key)) {
                    Some(i) => {
                        if let Some(m) = self.store.thread_mut(id).and_then(|t| t.messages.get_mut(i)) {
                            m.text = text;
                        }
                        self.dirty = true;
                    }
                    None => self.push_msg(id, Role::Assistant, text, String::new()),
                }
            }
            AgentEvent::Approval { id: aid, tool, title, detail } => {
                // Allowed for the rest of this chat (Claude asks per tool).
                if self.allowed_tools.contains(&(id, tool.clone())) {
                    if let Some(run) = self.runs.get(&id) {
                        run.respond(&aid, agent::Decision::Allow);
                    }
                    return;
                }
                self.pending.entry(id).or_default().push(Pending { id: aid, tool, title, detail, at: now() });
                if self.store.settings.notify_approvals && !ctx.input(|i| i.focused) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(egui::UserAttentionType::Informational));
                }
                let viewing = self.route == Route::Thread(id);
                if let Some(t) = self.store.thread_mut(id) {
                    t.unread = !viewing;
                }
            }
            AgentEvent::Thought(t) => self.push_msg(id, Role::Thought, "Thought".into(), t),
            AgentEvent::Tool { title, output } => {
                if title.is_empty() {
                    if let Some(t) = self.store.thread_mut(id) {
                        if let Some(m) = t.messages.iter_mut().rev().find(|m| m.role == Role::Tool) {
                            if m.detail.is_empty() {
                                m.detail = output;
                            }
                        }
                    }
                    self.dirty = true;
                } else {
                    self.push_msg(id, Role::Tool, title, output);
                }
            }
            AgentEvent::Done { ok, text, cost } => {
                self.got_done.insert(id, ok);
                if let Some(c) = cost {
                    if let Some(t) = self.store.thread_mut(id) {
                        t.cost_usd += c;
                    }
                }
                if !ok {
                    self.push_msg(id, Role::Error, text.unwrap_or_else(|| "The agent reported an error.".into()), String::new());
                }
            }
            AgentEvent::Stderr(l) => {
                let tail = self.stderr_tail.entry(id).or_default();
                tail.push(l);
                if tail.len() > 30 {
                    tail.remove(0);
                }
            }
            AgentEvent::Exited(code) => {
                let run = self.runs.remove(&id);
                // Questions from a finished turn can't be answered any more.
                if let Some(p) = self.pending.remove(&id) {
                    if !p.is_empty() {
                        self.push_msg(id, Role::Notice, format!("{} approval request(s) went unanswered.", p.len()), String::new());
                    }
                }
                self.streaming.retain(|(t, _), _| *t != id);
                let stopped = run.as_ref().map(|r| r.stopping).unwrap_or(false);
                let done = self.got_done.remove(&id);
                let tail = self.stderr_tail.remove(&id).unwrap_or_default();
                let ok = match done {
                    Some(ok) => ok,
                    None => code == Some(0),
                };
                if stopped {
                    self.push_msg(id, Role::Notice, "Stopped.".into(), String::new());
                } else if done.is_none() && !ok {
                    let detail = tail.iter().rev().take(12).rev().cloned().collect::<Vec<_>>().join("\n");
                    self.push_msg(
                        id,
                        Role::Error,
                        format!("The agent stopped unexpectedly (exit {}).", code.map(|c| c.to_string()).unwrap_or("?".into())),
                        detail,
                    );
                }
                let viewing = self.route == Route::Thread(id);
                if let Some(t) = self.store.thread_mut(id) {
                    t.status = if ok && !stopped { ThreadStatus::Completed } else { ThreadStatus::Failed };
                    t.unread = !viewing;
                    t.updated = now();
                }
                self.dirty = true;
                // Queued follow-ups go next.
                // An item being edited waits; the next one goes instead.
                let editing = self.queue_edit.as_ref().filter(|(t, _, _)| *t == id).map(|(_, i, _)| *i);
                let next_idx = match editing {
                    Some(0) => 1,
                    _ => 0,
                };
                let next = self.queued.get_mut(&id).and_then(|q| (next_idx < q.len()).then(|| q.remove(next_idx)));
                if let Some(next) = next {
                    if let Some((_, i, _)) = &mut self.queue_edit {
                        if editing.is_some() && *i > next_idx {
                            *i -= 1;
                        }
                    }
                    self.send_to_thread(id, next, ctx);
                }
            }
        }
    }

    fn start_turn(&mut self, id: u64, draft: Draft, ctx: &egui::Context) {
        let Some(t) = self.store.thread(id) else { return };
        // The agent gets the text plus the attached paths; Codex also gets pictures as images.
        let mut prompt = draft.text.clone();
        if !draft.attachments.is_empty() {
            prompt.push_str("\n\nAttached files:\n");
            for a in &draft.attachments {
                prompt.push_str(&format!("- {a}\n"));
            }
        }
        let images: Vec<String> = draft.attachments.iter().filter(|a| crate::rich::is_image(a)).cloned().collect();
        let cwd = self.store.project(t.project).map(|p| p.path.clone());
        let command = self.store.settings.command(t.cfg.provider);
        let req = TurnRequest {
            provider: t.cfg.provider,
            command,
            model: t.cfg.model.clone(),
            effort: t.cfg.effort,
            mode: t.cfg.mode,
            plan: t.cfg.plan,
            cwd,
            session: t.session_id.clone(),
            prompt,
            images,
            codex_exec: self.store.settings.codex_exec,
            instructions: self.instructions_for(t.project),
            quiet: self.store.settings.quiet_agents,
        };
        let c = ctx.clone();
        match agent::start(req, move || c.request_repaint()) {
            Ok(run) => {
                self.runs.insert(id, run);
                if let Some(t) = self.store.thread_mut(id) {
                    t.status = ThreadStatus::Working;
                }
            }
            Err(e) => {
                self.push_msg(id, Role::Error, e, "Check the agent's command in Settings → Providers.".into());
                if let Some(t) = self.store.thread_mut(id) {
                    t.status = ThreadStatus::Failed;
                }
            }
        }
        self.dirty = true;
    }

    /// Instructions sent with every turn: the ones for all chats, then the project's.
    pub fn instructions_for(&self, project: Option<u64>) -> String {
        let mut parts = Vec::new();
        let g = self.store.settings.instructions.trim();
        if !g.is_empty() {
            parts.push(g.to_string());
        }
        if let Some(p) = self.store.project(project) {
            let pi = p.instructions.trim();
            if !pi.is_empty() {
                parts.push(format!("For the project {}:\n{}", p.name, pi));
            }
        }
        parts.join("\n\n")
    }

    /// Opens a terminal tab in the current project (or reuses the active one there).
    fn terminal_for_project(&mut self, shell: Option<String>, ctx: &egui::Context, force_new: bool) -> Option<usize> {
        let dir = self
            .current_project()
            .map(|p| p.path.clone())
            .unwrap_or_else(|| dirs::home_dir().map(|h| h.to_string_lossy().to_string()).unwrap_or_default());
        let shell = shell.unwrap_or_else(|| self.store.settings.terminal_shell.clone());
        if !force_new {
            if let Some(i) = self.terms.iter().position(|t| t.cwd == dir && t.shell == shell && !t.title.starts_with("night ·") && !t.exited.load(Ordering::SeqCst)) {
                self.active_term = i;
                self.show_terminal = true;
                return Some(i);
            }
        }
        let name = std::path::Path::new(&dir).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| dir.clone());
        let c = ctx.clone();
        match crate::term::Term::spawn(&shell, &dir, format!("{shell} · {name}"), move || c.request_repaint()) {
            Ok(t) => {
                self.terms.push(t);
                self.active_term = self.terms.len() - 1;
                self.show_terminal = true;
                Some(self.active_term)
            }
            Err(e) => {
                self.toast(e);
                None
            }
        }
    }

    fn send_to_thread(&mut self, id: u64, draft: Draft, ctx: &egui::Context) {
        let first = self.store.thread(id).map(|t| t.messages.iter().all(|m| m.role != Role::User)).unwrap_or(false);
        if let Some(t) = self.store.thread_mut(id) {
            if first {
                t.title = if draft.text.trim().is_empty() {
                    draft.attachments.first().map(|a| crate::rich::file_name(a)).unwrap_or_else(|| "New thread".into())
                } else {
                    title_from_prompt(&draft.text)
                };
            }
            // Any new activity un-settles a thread.
            t.settled_at = None;
            t.messages.push(Message {
                role: Role::User,
                text: draft.text.clone(),
                detail: String::new(),
                at: now(),
                attachments: draft.attachments.clone(),
                sent_with: format!("{} · {}", t.cfg.provider.label(), model_chip_name(t.cfg.provider, &t.cfg.model)),
            });
            t.updated = now();
        }
        self.dirty = true;
        if let Some(pid) = self.store.thread(id).and_then(|t| t.project) {
            if let Some(p) = self.store.projects.iter_mut().find(|p| p.id == pid) {
                p.updated = now();
            }
        }
        self.start_turn(id, draft, ctx);
    }

    fn composed_prompt(&mut self) -> Option<Draft> {
        let text = self.composer.trim().to_string();
        if text.is_empty() && self.attachments.is_empty() {
            return None;
        }
        let d = Draft { text, attachments: std::mem::take(&mut self.attachments) };
        self.composer.clear();
        Some(d)
    }

    /// Ctrl+C / Ctrl+X / Ctrl+V for the whole window (the app turns off the built-in
    /// translation so a paste can also bring pictures and copied files), and dropped files.
    fn clipboard_and_drops(&mut self, ctx: &egui::Context) {
        let mut copy = false;
        let mut cut = false;
        let mut paste = false;
        ctx.input(|i| {
            for ev in &i.events {
                if let egui::Event::Key { key, pressed: true, modifiers, .. } = ev {
                    let cmd = modifiers.command_only();
                    match key {
                        egui::Key::C if cmd => copy = true,
                        egui::Key::X if cmd => cut = true,
                        egui::Key::V if cmd => paste = true,
                        egui::Key::Insert if modifiers.shift && !modifiers.ctrl => paste = true,
                        egui::Key::Insert if modifiers.ctrl && !modifiers.shift => copy = true,
                        egui::Key::Copy => copy = true,
                        egui::Key::Cut => cut = true,
                        egui::Key::Paste => paste = true,
                        _ => {}
                    }
                }
            }
        });
        let mut extra: Vec<egui::Event> = Vec::new();
        if copy {
            extra.push(egui::Event::Copy);
        }
        if cut {
            extra.push(egui::Event::Cut);
        }
        // A focused terminal takes pastes as typed text (and copied files as their paths).
        let term_focused = ctx.memory(|m| m.has_focus(egui::Id::new("terminal_view")));
        let chat = matches!(self.route, Route::NewThread | Route::Thread(_)) && !term_focused;
        let composer_focused = ctx.memory(|m| m.has_focus(egui::Id::new(crate::chat::COMPOSER_ID)));
        let to_composer = chat && (composer_focused || ctx.memory(|m| m.focused().is_none()));
        if paste {
            match crate::rich::read_clipboard() {
                crate::rich::Clip::Text(t) => {
                    let long = t.chars().count() > crate::rich::LONG_PASTE_CHARS || t.lines().count() > crate::rich::LONG_PASTE_LINES;
                    if to_composer && long {
                        if let Some(p) = crate::rich::save_text(&t) {
                            self.attachments.push(p);
                            self.toast(format!("Pasted text ({} lines) attached as a file", t.lines().count()));
                        }
                    } else {
                        extra.push(egui::Event::Paste(t));
                    }
                }
                crate::rich::Clip::Image(img) => {
                    if chat {
                        match crate::rich::save_image(&img) {
                            Some(p) => self.attachments.push(p),
                            None => self.toast("Could not save the pasted picture"),
                        }
                    }
                }
                crate::rich::Clip::Files(files) => {
                    if chat {
                        self.attachments.extend(files);
                    } else {
                        extra.push(egui::Event::Paste(files.join(" ")));
                    }
                }
                crate::rich::Clip::Nothing => {}
            }
            if to_composer {
                self.focus_composer = true;
            }
        }
        if !extra.is_empty() {
            ctx.input_mut(|i| i.events.extend(extra));
        }
        // Files dropped on the window.
        let dropped: Vec<String> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_string_lossy().to_string())
                .filter(|p| !p.is_empty())
                .collect()
        });
        if !dropped.is_empty() {
            if chat {
                self.attachments.extend(dropped);
                self.focus_composer = true;
            } else {
                self.toast("Open a chat to attach dropped files");
            }
        }
        self.attachments.dedup();
    }

    pub fn refresh_git(&mut self) {
        let Some(dir) = self.current_project().map(|p| p.path.clone()) else {
            self.git = None;
            return;
        };
        let (tx, rx) = channel();
        self.git_rx = Some(rx);
        self.git_at = Some(Instant::now());
        std::thread::spawn(move || {
            let st = tools::git_state(&dir);
            let _ = tx.send((dir, st));
        });
    }

    fn reload_diff(&mut self) {
        self.diff_text.clear();
        if let (Some(i), Some((dir, st))) = (self.diff_sel, &self.git) {
            if let Some(f) = st.files.get(i) {
                self.diff_text = tools::file_diff(dir, f);
            }
        }
    }

    pub fn project_files(&mut self) -> Vec<String> {
        let Some(dir) = self.current_project().map(|p| p.path.clone()) else { return vec![] };
        if let Some((d, f)) = &self.file_cache {
            if *d == dir {
                return f.clone();
            }
        }
        let f = tools::list_files(&dir, 4000);
        self.file_cache = Some((dir, f.clone()));
        f
    }

    fn apply(&mut self, a: Action, ctx: &egui::Context) {
        match a {
            Action::Go(r) => {
                if let Route::Thread(id) = r {
                    if let Some(t) = self.store.thread(id) {
                        if t.project.is_some() {
                            self.draft_project = t.project;
                        }
                    }
                }
                self.go(r);
            }
            Action::Back => {
                if let Some(r) = self.back.pop() {
                    self.fwd.push(self.route);
                    self.route = r;
                }
            }
            Action::Forward => {
                if let Some(r) = self.fwd.pop() {
                    self.back.push(self.route);
                    self.route = r;
                }
            }
            Action::NewThreadIn(p) => {
                self.draft_project = p;
                self.store.last_project = p;
                self.draft_cfg = self.store.default_cfg();
                self.go(Route::NewThread);
                self.focus_composer = true;
                self.dirty = true;
            }
            Action::Send => {
                if let Some(prompt) = self.composed_prompt() {
                    // Slash commands handled here.
                    match prompt.text.trim() {
                        "/plan" => {
                            let mut c = self.current_cfg();
                            c.plan = !c.plan;
                            self.apply(Action::SetCfg(c), ctx);
                            return;
                        }
                        "/new" => {
                            self.apply(Action::NewThreadIn(self.draft_project), ctx);
                            return;
                        }
                        "/settings" => {
                            self.go(Route::Settings);
                            return;
                        }
                        _ => {}
                    }
                    match self.route {
                        Route::Thread(id) => {
                            if self.is_running(id) {
                                match self.store.settings.follow_up {
                                    FollowUp::Queue => {
                                        self.queued.entry(id).or_default().push(prompt);
                                        self.toast("Queued. See it above the message box.");
                                    }
                                    FollowUp::Steer => {
                                        if let Some(run) = self.runs.get_mut(&id) {
                                            run.stop();
                                        }
                                        self.queued.entry(id).or_default().insert(0, prompt);
                                    }
                                }
                            } else {
                                self.send_to_thread(id, prompt, ctx);
                            }
                        }
                        _ => {
                            let id = self.store.new_thread(self.draft_project, self.draft_cfg.clone());
                            self.go(Route::Thread(id));
                            self.send_to_thread(id, prompt, ctx);
                        }
                    }
                }
            }
            Action::QueueSendNow(id, i) => {
                // Save an open edit of this item first.
                if let Some((t, j, text)) = self.queue_edit.clone() {
                    if t == id && j == i {
                        if let Some(d) = self.queued.get_mut(&id).and_then(|q| q.get_mut(i)) {
                            d.text = text.trim().to_string();
                        }
                    }
                }
                self.queue_edit = None;
                let item = self.queued.get_mut(&id).and_then(|q| (i < q.len()).then(|| q.remove(i)));
                if let Some(d) = item {
                    if let Some(run) = self.runs.get_mut(&id) {
                        // It goes first; the current turn stops and this is sent when it ends.
                        self.queued.entry(id).or_default().insert(0, d);
                        run.stop();
                    } else {
                        self.send_to_thread(id, d, ctx);
                    }
                }
            }
            Action::QueueEdit(id, i) => {
                let item = self.queued.get_mut(&id).and_then(|q| (i < q.len()).then(|| q.remove(i)));
                if let Some(d) = item {
                    if !self.composer.trim().is_empty() {
                        self.composer.push('\n');
                    }
                    self.composer.push_str(&d.text);
                    self.attachments.extend(d.attachments);
                    self.focus_composer = true;
                }
            }
            Action::QueueRemove(id, i) => {
                if let Some(q) = self.queued.get_mut(&id) {
                    if i < q.len() {
                        q.remove(i);
                    }
                }
                self.queue_edit = None;
            }
            Action::QueueMove(id, i, delta) => {
                if let Some(q) = self.queued.get_mut(&id) {
                    let j = i as isize + delta;
                    if i < q.len() && j >= 0 && (j as usize) < q.len() {
                        q.swap(i, j as usize);
                    }
                }
                self.queue_edit = None;
            }
            Action::QueueEditStart(id, i) => {
                let text = self.queued.get(&id).and_then(|q| q.get(i)).map(|d| d.text.clone());
                if let Some(t) = text {
                    self.queue_edit = Some((id, i, t));
                    self.focus_queue_edit = true;
                }
            }
            Action::QueueEditSave => {
                if let Some((id, i, text)) = self.queue_edit.take() {
                    if let Some(d) = self.queued.get_mut(&id).and_then(|q| q.get_mut(i)) {
                        d.text = text.trim().to_string();
                    }
                }
            }
            Action::QueueEditCancel => self.queue_edit = None,
            Action::ReusePrompt(text, atts) => {
                if !self.composer.trim().is_empty() {
                    self.composer.push('\n');
                }
                self.composer.push_str(&text);
                self.attachments.extend(atts);
                self.focus_composer = true;
            }
            Action::SendAgain(id, text, atts) => {
                let d = Draft { text, attachments: atts };
                if self.is_running(id) {
                    self.queued.entry(id).or_default().push(d);
                    self.toast("Queued");
                } else {
                    if self.route != Route::Thread(id) {
                        self.go(Route::Thread(id));
                    }
                    self.send_to_thread(id, d, ctx);
                }
            }
            Action::ScrollTo(id, idx) => {
                if self.route != Route::Thread(id) {
                    self.go(Route::Thread(id));
                }
                self.scroll_to_msg = Some((id, idx));
            }
            Action::Stop(id) => {
                if let Some(run) = self.runs.get_mut(&id) {
                    run.stop();
                }
                self.queued.remove(&id);
            }
            Action::AddProject => {
                if let Some(dir) = rfd::FileDialog::new().set_title("Add project").pick_folder() {
                    let id = self.store.add_project(&dir.to_string_lossy());
                    self.board_summary_at = None;
                    self.apply(Action::NewThreadIn(Some(id)), ctx);
                }
            }
            Action::RemoveProject(id) => {
                self.store.projects.retain(|p| p.id != id);
                for t in &mut self.store.threads {
                    if t.project == Some(id) {
                        t.project = None;
                    }
                }
                if self.draft_project == Some(id) {
                    self.draft_project = None;
                }
                self.dirty = true;
            }
            Action::TogglePinProject(id) => {
                if let Some(p) = self.store.projects.iter_mut().find(|p| p.id == id) {
                    p.pinned = !p.pinned;
                }
                self.dirty = true;
            }
            Action::RenameStart(id) => {
                let title = self.store.thread(id).map(|t| t.title.clone()).unwrap_or_default();
                self.rename = Some((id, title));
            }
            Action::RenameCommit => {
                if let Some((id, title)) = self.rename.take() {
                    let title = title.trim().to_string();
                    if title.is_empty() {
                        self.toast("Thread title cannot be empty");
                    } else if let Some(t) = self.store.thread_mut(id) {
                        t.title = title;
                        self.dirty = true;
                    }
                }
            }
            Action::RenameCancel => self.rename = None,
            Action::AskDelete(id) => {
                if self.store.settings.confirm_delete {
                    self.confirm_delete = Some(id);
                } else {
                    self.apply(Action::Delete(id), ctx);
                }
            }
            Action::Delete(id) => {
                if let Some(run) = self.runs.get_mut(&id) {
                    run.stop();
                }
                self.store.threads.retain(|t| t.id != id);
                self.confirm_delete = None;
                if self.route == Route::Thread(id) {
                    self.route = Route::NewThread;
                }
                self.back.retain(|r| *r != Route::Thread(id));
                self.fwd.retain(|r| *r != Route::Thread(id));
                self.dirty = true;
            }
            Action::TogglePin(id) => {
                if let Some(t) = self.store.thread_mut(id) {
                    t.pinned = !t.pinned;
                    if t.pinned {
                        t.settled_at = None;
                    }
                }
                self.dirty = true;
            }
            Action::Settle(id) => {
                if let Some(t) = self.store.thread_mut(id) {
                    t.settled_at = Some(now());
                }
                self.dirty = true;
            }
            Action::Unsettle(id) => {
                if let Some(t) = self.store.thread_mut(id) {
                    t.settled_at = None;
                    t.updated = now();
                }
                self.dirty = true;
            }
            Action::Archive(id) => {
                if let Some(t) = self.store.thread_mut(id) {
                    t.archived = true;
                }
                if self.route == Route::Thread(id) {
                    self.route = Route::NewThread;
                }
                self.toast("Thread archived. Find it in Settings → Chat.");
                self.dirty = true;
            }
            Action::SetCfg(c) => {
                match self.route {
                    Route::Thread(id) => {
                        if let Some(t) = self.store.thread_mut(id) {
                            if t.cfg.provider != c.provider {
                                // A different agent can't resume the other's session.
                                t.session_id = None;
                            }
                            t.cfg = c;
                        }
                    }
                    _ => self.draft_cfg = c,
                }
                self.dirty = true;
            }
            Action::OpenPopup(p, at) => {
                if self.popup == p {
                    self.popup = Popup::None;
                } else {
                    self.popup = p;
                    self.popup_anchor = at;
                    self.popup_opened_frame = self.frame_no;
                }
            }
            Action::ClosePopup => self.popup = Popup::None,
            Action::OpenVsCode(dir) => {
                if let Err(e) = tools::open_in_vscode(&dir) {
                    self.toast(format!("Could not open VS Code: {e}"));
                }
            }
            Action::OpenFolder(dir) => tools::open_folder(&dir),
            Action::GitInit(dir) => match tools::git_init(&dir) {
                Ok(()) => {
                    self.toast("Initialized a Git repository");
                    self.refresh_git();
                }
                Err(e) => self.toast(e),
            },
            Action::RunInTerminal(cmd) => {
                if let Some(i) = self.terminal_for_project(None, ctx, false) {
                    self.terms[i].run_line(&cmd);
                    self.focus_terminal = true;
                }
            }
            Action::RunHarness(cmd) => {
                if tools::git_bash().is_none() {
                    self.toast("Git Bash wasn't found. The command is copied; run it in your terminal.");
                    ctx.copy_text(cmd);
                    return;
                }
                if let Some(i) = self.terminal_for_project(Some("bash".into()), ctx, false) {
                    self.terms[i].run_line(&cmd);
                    self.focus_terminal = true;
                }
            }
            Action::RunNight(cmd) => {
                if tools::git_bash().is_none() {
                    self.toast("Git Bash wasn't found. The command is copied; run it in your terminal.");
                    ctx.copy_text(cmd);
                    return;
                }
                if let Some(i) = self.terminal_for_project(Some("bash".into()), ctx, true) {
                    self.terms[i].title = format!("night · {}", cmd.rsplit(' ').next().unwrap_or(""));
                    self.terms[i].run_line(&cmd);
                    self.focus_terminal = true;
                }
            }
            Action::TerminalNew(shell) => {
                self.terminal_for_project(shell, ctx, true);
                self.focus_terminal = true;
            }
            Action::TerminalClose(i) => {
                if i < self.terms.len() {
                    let mut t = self.terms.remove(i);
                    t.kill();
                    if self.active_term >= self.terms.len() {
                        self.active_term = self.terms.len().saturating_sub(1);
                    }
                    if self.terms.is_empty() {
                        self.show_terminal = false;
                    }
                }
            }
            Action::TerminalSelect(i) => {
                if i < self.terms.len() {
                    self.active_term = i;
                    self.focus_terminal = true;
                }
            }
            Action::Approve(id, i, d) => {
                let item = self.pending.get_mut(&id).and_then(|p| (i < p.len()).then(|| p.remove(i)));
                if let Some(p) = item {
                    let ok = self.runs.get(&id).map(|r| r.respond(&p.id, d)).unwrap_or(false);
                    if !ok {
                        self.toast("The agent isn't waiting any more.");
                        return;
                    }
                    if d == agent::Decision::AllowForChat {
                        self.allowed_tools.insert((id, p.tool.clone()));
                    }
                    let verb = match d {
                        agent::Decision::Allow => "Allowed",
                        agent::Decision::AllowForChat => "Allowed for this chat",
                        agent::Decision::Deny => "Declined",
                    };
                    self.push_msg(id, Role::Notice, format!("{verb}: {}", p.title), String::new());
                    if let Some(run) = self.runs.get(&id) {
                        *run.last_output.lock().unwrap() = Instant::now();
                    }
                }
            }
            Action::Install(desktop) => {
                self.install_note = match crate::install::install(desktop) {
                    Ok(s) => format!("{s}. Open it from the Start menu from now on."),
                    Err(e) => format!("Could not install: {e}"),
                };
            }
            Action::Uninstall => {
                self.install_note = crate::install::uninstall().unwrap_or_else(|e| format!("Could not uninstall: {e}"));
            }
            Action::RemoveOldCopy => {
                self.install_note = crate::install::remove_old_copy().unwrap_or_else(|e| format!("Could not remove it: {e}"));
            }
            Action::SaveScript => {
                let (n, c) = (self.script_name.trim().to_string(), self.script_cmd.trim().to_string());
                if !c.is_empty() {
                    let pid = self.current_project().map(|p| p.id);
                    if let Some(p) = self.store.projects.iter_mut().find(|p| Some(p.id) == pid) {
                        p.scripts.push(Script { name: if n.is_empty() { c.clone() } else { n }, command: c });
                        self.dirty = true;
                    }
                    self.script_name.clear();
                    self.script_cmd.clear();
                    self.popup = Popup::None;
                }
            }
            Action::RemoveScript(i) => {
                let pid = self.current_project().map(|p| p.id);
                if let Some(p) = self.store.projects.iter_mut().find(|p| Some(p.id) == pid) {
                    if i < p.scripts.len() {
                        p.scripts.remove(i);
                        self.dirty = true;
                    }
                }
            }
            Action::Attach => {
                if let Some(files) = rfd::FileDialog::new().set_title("Attach files").pick_files() {
                    for f in files {
                        self.attachments.push(f.to_string_lossy().to_string());
                    }
                }
            }
            Action::RefreshGit => self.refresh_git(),
            Action::SelectDiff(i) => {
                self.diff_sel = if self.diff_sel == Some(i) { None } else { Some(i) };
                self.reload_diff();
            }
            Action::Toast(m) => self.toast(m),
            Action::CopyText(t) => {
                ctx.copy_text(t);
                self.toast("Copied");
            }
            Action::Window(cmd) => ctx.send_viewport_cmd(cmd),
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.frame(ui);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        for r in self.runs.values_mut() {
            r.stop();
        }
        for t in &mut self.terms {
            t.kill();
        }
        if self.persist {
            self.store.save();
        }
    }
}

/// What the `--screenshot` picture shows: a project like the original's start screen, with
/// two settled threads. Never saved.
fn demo_store() -> Store {
    let mut s = Store::default();
    let t = now();
    let pid = s.new_id();
    s.projects.push(Project {
        id: pid,
        name: "sites".into(),
        path: std::env::temp_dir().join("sites").to_string_lossy().to_string(),
        created: t - 86400 * 30,
        updated: t - 86400 * 6,
        pinned: false,
        scripts: Vec::new(),
        instructions: String::new(),
    });
    for (i, title) in ["Tidy the landing page styles", "Add a contact form"].iter().enumerate() {
        let cfg = s.default_cfg();
        let id = s.new_thread(Some(pid), cfg);
        if let Some(th) = s.thread_mut(id) {
            th.title = title.to_string();
            th.updated = t - 86400 * (5 + i as i64);
            th.created = th.updated;
            th.status = ThreadStatus::Completed;
        }
    }
    s.last_project = Some(pid);
    s
}

/// A sample conversation for checking the timeline's look in a picture.
fn demo_thread(s: &mut Store) -> Option<u64> {
    let pid = s.projects.first().map(|p| p.id);
    let cfg = s.default_cfg();
    let id = s.new_thread(pid, cfg);
    let t = s.thread_mut(id)?;
    t.title = "Tidy the landing page styles".into();
    t.status = ThreadStatus::Completed;
    let at = now();
    let m = |role, text: &str, detail: &str| Message {
        role,
        text: text.into(),
        detail: detail.into(),
        at,
        attachments: Vec::new(),
        sent_with: if role == Role::User { "Codex · 6 Astra".into() } else { String::new() },
    };
    let mut first = m(Role::User, "Tidy the landing page styles and make the header **sticky**.", "");
    // A picture on the first message only when asked for (AGENT_SWITCHYARD_DEMO_PICTURE), so
    // README screenshots never pick up a stray file from the working folder.
    let sample = std::path::PathBuf::from(std::env::var("AGENT_SWITCHYARD_DEMO_PICTURE").unwrap_or_default());
    if sample.is_file() {
        first.attachments.push(sample.to_string_lossy().to_string());
    }
    t.messages = vec![
        first,
        m(Role::Thought, "Thought", "Look at the header and the main stylesheet first."),
        m(Role::Tool, "Ran  rg -n \"header\" src/styles", "src/styles/site.css:12:.header {\nsrc/styles/site.css:40:.header nav {"),
        m(Role::Tool, "Edited files", "update src/styles/site.css"),
        m(
            Role::Assistant,
            "I made the header **sticky** and cleaned up the spacing.\n\n## What changed\n- `.header` now uses `position: sticky` with a soft shadow\n- Removed three unused rules\n- Spacing follows one 8 px scale\n\n```css\n.header {\n  position: sticky;\n  top: 0;\n}\n```\nRun the dev server to see it.",
            "",
        ),
    ];
    Some(id)
}

pub fn _unused() -> egui::Vec2 {
    vec2(0.0, 0.0)
}
