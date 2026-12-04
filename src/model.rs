//! Projects, threads, messages and settings, saved as one JSON file in the user's data folder.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// "now", "5m", "3h", "2d", "4w" — the compact age shown in the sidebar.
pub fn ago(ts: i64) -> String {
    let d = (now() - ts).max(0);
    if d < 60 {
        "now".into()
    } else if d < 3600 {
        format!("{}m", d / 60)
    } else if d < 86400 {
        format!("{}h", d / 3600)
    } else if d < 86400 * 14 {
        format!("{}d", d / 86400)
    } else {
        format!("{}w", d / (86400 * 7))
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Provider {
    Codex,
    Claude,
    /// Command Code (`commandcode`), over the Agent Client Protocol.
    CommandCode,
    /// Google Antigravity's command line (`agy`, Gemini models), over the Agent Client Protocol.
    Antigravity,
    /// Gemini CLI (`gemini`), over the Agent Client Protocol (not tested: not installed here).
    Gemini,
    /// Mistral Vibe (`vibe`; chats through `vibe-acp`) (not tested: not installed here).
    Mistral,
}

impl Provider {
    pub const ALL: [Provider; 6] = [Provider::Codex, Provider::Claude, Provider::CommandCode, Provider::Antigravity, Provider::Gemini, Provider::Mistral];

    pub fn label(self) -> &'static str {
        match self {
            Provider::Codex => "Codex",
            Provider::Claude => "Claude",
            Provider::CommandCode => "Command Code",
            Provider::Antigravity => "Antigravity (agy)",
            Provider::Gemini => "Gemini CLI",
            Provider::Mistral => "Mistral Vibe",
        }
    }
    /// The command it is started with unless Settings → Providers says otherwise.
    pub fn default_command(self) -> &'static str {
        match self {
            Provider::Codex => "codex",
            Provider::Claude => "claude",
            Provider::CommandCode => "commandcode",
            Provider::Antigravity => "agy",
            Provider::Gemini => "gemini",
            Provider::Mistral => "vibe",
        }
    }
    /// Talks the Agent Client Protocol (the shared runner in agent.rs).
    pub fn is_acp(self) -> bool {
        !matches!(self, Provider::Codex | Provider::Claude)
    }
    /// Chatting with it was tried on this computer (the others are detected only).
    pub fn chat_tested(self) -> bool {
        matches!(self, Provider::Codex | Provider::Claude | Provider::CommandCode | Provider::Antigravity)
    }
    pub fn default_model(self) -> &'static str {
        // apps/server/dist/client/assets/utils-*.js: rx = { codex: "gpt-6-astra", claudeAgent: "claude-opus-5-5" }
        match self {
            Provider::Codex => "gpt-6-astra",
            Provider::Claude => "claude-opus-5-5",
            _ => "default",
        }
    }
    pub fn models(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Provider::Codex => &[
                ("gpt-6-astra", "GPT-6 Astra"),
                ("gpt-6-luna", "GPT-6 Luna"),
                ("gpt-5.4", "GPT-5.4"),
                ("gpt-5.3-codex", "GPT-5.3 Codex"),
                ("gpt-5.3-codex-spark", "GPT-5.3 Codex Spark"),
            ],
            // Current Claude family (Fable, Opus, Sonnet, Haiku); the original's name formatter
            // in utils-*.js matches /^claude-(opus|sonnet|haiku|fable)-\d/ and learns its list
            // from the provider at run time.
            Provider::Claude => &[
                ("claude-fable-5-2", "Claude Fable 5.2"),
                ("claude-opus-5-5", "Claude Opus 5.5"),
                ("claude-sonnet-5-5", "Claude Sonnet 5.5"),
                ("claude-haiku-5-5", "Claude Haiku 5.5"),
                ("claude-sonnet-4-6", "Claude Sonnet 4.6"),
                ("claude-opus-4-6", "Claude Opus 4.6"),
            ],
            // These agents list their own models when a chat starts; "default" keeps theirs.
            Provider::CommandCode => &[("default", "Command Code's choice")],
            Provider::Antigravity => &[
                ("default", "Antigravity's choice"),
                ("gemini-4-neon", "Gemini 4 Neon"),
                ("gemini-4-carbon", "Gemini 4 Carbon"),
                ("gemini-4-hydrogen", "Gemini 4 Hydrogen"),
            ],
            Provider::Gemini => &[("default", "Gemini CLI's choice")],
            Provider::Mistral => &[("default", "Mistral Vibe's choice")],
        }
    }
}

/// The short name shown on the composer chip ("6 Astra", "Opus 5.5").
pub fn model_chip_name(provider: Provider, slug: &str) -> String {
    if slug == "default" || slug.is_empty() {
        return provider.label().to_string();
    }
    let full = provider
        .models()
        .iter()
        .find(|(s, _)| *s == slug)
        .map(|(_, n)| n.to_string())
        .unwrap_or_else(|| pretty_model_name(slug));
    full.trim_start_matches("GPT-")
        .trim_start_matches("Claude ")
        .to_string()
}

/// A typed model id shown nicely: "claude-fable-6-0" -> "Claude Fable 6.0", "gpt-7" -> "GPT-7".
pub fn pretty_model_name(slug: &str) -> String {
    let parts: Vec<&str> = slug.split('-').collect();
    if parts.first() == Some(&"gpt") {
        return format!("GPT-{}", parts[1..].join(" "));
    }
    if parts.first() == Some(&"claude") && parts.len() >= 3 {
        let fam = parts[1];
        let mut fam = fam.to_string();
        if let Some(c) = fam.get_mut(0..1) {
            c.make_ascii_uppercase();
        }
        return format!("Claude {} {}", fam, parts[2..].join("."));
    }
    slug.to_string()
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Effort {
    Low,
    Medium,
    High,
    XHigh,
}

impl Effort {
    pub const ALL: [Effort; 4] = [Effort::Low, Effort::Medium, Effort::High, Effort::XHigh];
    pub fn label(self) -> &'static str {
        match self {
            Effort::Low => "Low",
            Effort::Medium => "Medium",
            Effort::High => "High",
            Effort::XHigh => "Extra high",
        }
    }
    pub fn codex_value(self) -> &'static str {
        match self {
            Effort::Low => "low",
            Effort::Medium => "medium",
            Effort::High => "high",
            Effort::XHigh => "xhigh",
        }
    }
}

/// The four access levels of the original (runtimeModeConfig-*.js).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum RuntimeMode {
    Supervised,
    AutoAcceptEdits,
    Auto,
    FullAccess,
}

impl RuntimeMode {
    pub const ALL: [RuntimeMode; 4] = [
        RuntimeMode::Supervised,
        RuntimeMode::AutoAcceptEdits,
        RuntimeMode::Auto,
        RuntimeMode::FullAccess,
    ];
    pub fn label(self) -> &'static str {
        match self {
            RuntimeMode::Supervised => "Supervised",
            RuntimeMode::AutoAcceptEdits => "Auto-accept edits",
            RuntimeMode::Auto => "Auto",
            RuntimeMode::FullAccess => "Full access",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            RuntimeMode::Supervised => "Ask before commands and file changes.",
            RuntimeMode::AutoAcceptEdits => "Auto-approve edits, ask before other actions.",
            RuntimeMode::Auto => "Supported providers approve routine actions; others still ask.",
            RuntimeMode::FullAccess => "Allow commands and edits without prompts.",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    User,
    Assistant,
    Tool,
    Thought,
    Error,
    Notice,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Message {
    pub role: Role,
    pub text: String,
    #[serde(default)]
    pub detail: String,
    pub at: i64,
    /// Files and pictures sent with a prompt (absolute paths).
    #[serde(default)]
    pub attachments: Vec<String>,
    /// For prompts: the agent and model it was sent to ("Codex · 6 Astra").
    #[serde(default)]
    pub sent_with: String,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ThreadStatus {
    #[default]
    Idle,
    Working,
    Completed,
    Failed,
}

/// What a turn runs with: agent, model, effort, access level and plan mode.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct TurnConfig {
    pub provider: Provider,
    pub model: String,
    pub effort: Effort,
    pub mode: RuntimeMode,
    #[serde(default)]
    pub plan: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Thread {
    pub id: u64,
    pub project: Option<u64>,
    pub title: String,
    pub created: i64,
    pub updated: i64,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub settled_at: Option<i64>,
    #[serde(default)]
    pub auto_settle_off: bool,
    #[serde(default)]
    pub archived: bool,
    pub cfg: TurnConfig,
    #[serde(default)]
    pub session_id: Option<String>,
    #[serde(default)]
    pub messages: Vec<Message>,
    #[serde(default)]
    pub status: ThreadStatus,
    #[serde(default)]
    pub unread: bool,
    #[serde(default)]
    pub cost_usd: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Script {
    pub name: String,
    pub command: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Project {
    pub id: u64,
    pub name: String,
    pub path: String,
    pub created: i64,
    pub updated: i64,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub scripts: Vec<Script>,
    /// Instructions for every chat in this project (added after the global ones).
    #[serde(default)]
    pub instructions: String,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThemePref {
    System,
    Light,
    Dark,
    /// From apsolut-skills/design: ghibli-design.
    Ghibli,
    /// From apsolut-skills/design: apsolut-instrument-sites, light ("Paper").
    Paper,
    /// From apsolut-skills/design: apsolut-instrument-sites, dark ("Carbon").
    Carbon,
}

/// sendShortcut: enter | mod-enter-multiline | mod-enter (default enter).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum SendShortcut {
    Enter,
    ModEnter,
}

/// sidebarProjectSortOrder / threadSortOrder default "updated_at".
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum SortOrder {
    UpdatedAt,
    CreatedAt,
    Name,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum FollowUp {
    Queue,
    Steer,
}

/// `serde(default)`: settings saved by an older version still load; new fields get defaults.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Settings {
    pub theme: ThemePref,
    pub send_shortcut: SendShortcut,
    pub confirm_delete: bool,
    pub confirm_archive: bool,
    pub auto_settle: bool,
    pub auto_settle_days: u32,
    pub keep_pinned_active: bool,
    pub project_sort: SortOrder,
    pub thread_sort: SortOrder,
    pub follow_up: FollowUp,
    pub default_provider: Provider,
    pub default_codex_model: String,
    pub default_claude_model: String,
    pub default_effort: Effort,
    pub default_mode: RuntimeMode,
    pub claude_command: String,
    pub codex_command: String,
    pub commandcode_command: String,
    pub agy_command: String,
    pub gemini_command: String,
    pub mistral_command: String,
    pub stall_minutes: u32,
    pub chat_width: f32,
    pub show_harness: bool,
    pub terminal_shell: String,
    /// Use `codex exec` instead of the app-server (no live text, no approval prompts).
    pub codex_exec: bool,
    /// Instructions added to every chat (a system prompt), for both agents.
    pub instructions: String,
    /// Flash the taskbar when an agent needs approval and the window isn't in front.
    pub notify_approvals: bool,
    /// Ask the agents to switch off their own usage reporting (set only on the agent process).
    pub quiet_agents: bool,
    /// Where the apsolut-agents clone is (empty: look in the usual places).
    pub harness_repo: String,
    /// Font for the terminal (a file-name keyword such as "CaskaydiaCove Nerd"); empty = the
    /// theme's monospace font.
    pub terminal_font: String,
    /// The first-start welcome was closed ("Start chatting").
    pub welcome_done: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            // Carbon (from apsolut-skills) is the first look new people get; a saved choice stays.
            theme: ThemePref::Carbon,
            send_shortcut: SendShortcut::Enter,
            confirm_delete: true,
            confirm_archive: false,
            auto_settle: true,
            auto_settle_days: 3,
            keep_pinned_active: true,
            project_sort: SortOrder::UpdatedAt,
            thread_sort: SortOrder::UpdatedAt,
            follow_up: FollowUp::Queue,
            default_provider: Provider::Codex,
            default_codex_model: Provider::Codex.default_model().into(),
            default_claude_model: Provider::Claude.default_model().into(),
            default_effort: Effort::Medium,
            default_mode: RuntimeMode::FullAccess,
            claude_command: "claude".into(),
            codex_command: "codex".into(),
            commandcode_command: Provider::CommandCode.default_command().into(),
            agy_command: Provider::Antigravity.default_command().into(),
            gemini_command: Provider::Gemini.default_command().into(),
            mistral_command: Provider::Mistral.default_command().into(),
            stall_minutes: 0,
            chat_width: 736.0,
            show_harness: true,
            terminal_shell: "pwsh".into(),
            codex_exec: false,
            instructions: String::new(),
            notify_approvals: true,
            quiet_agents: true,
            harness_repo: String::new(),
            terminal_font: String::new(),
            welcome_done: false,
        }
    }
}

impl Settings {
    /// The command an agent is started with.
    pub fn command(&self, p: Provider) -> String {
        let c = match p {
            Provider::Codex => &self.codex_command,
            Provider::Claude => &self.claude_command,
            Provider::CommandCode => &self.commandcode_command,
            Provider::Antigravity => &self.agy_command,
            Provider::Gemini => &self.gemini_command,
            Provider::Mistral => &self.mistral_command,
        };
        if c.trim().is_empty() { p.default_command().to_string() } else { c.trim().to_string() }
    }
    pub fn command_mut(&mut self, p: Provider) -> &mut String {
        match p {
            Provider::Codex => &mut self.codex_command,
            Provider::Claude => &mut self.claude_command,
            Provider::CommandCode => &mut self.commandcode_command,
            Provider::Antigravity => &mut self.agy_command,
            Provider::Gemini => &mut self.gemini_command,
            Provider::Mistral => &mut self.mistral_command,
        }
    }
    /// Every agent with its command, for detection.
    pub fn all_commands(&self) -> Vec<(Provider, String)> {
        Provider::ALL.iter().map(|&p| (p, self.command(p))).collect()
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Store {
    pub projects: Vec<Project>,
    pub threads: Vec<Thread>,
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub next_id: u64,
    #[serde(default)]
    pub last_project: Option<u64>,
}

impl Store {
    /// The app's data folder (%APPDATA%\agent-switchyard): saved chats and pasted pictures.
    pub fn data_dir() -> PathBuf {
        dirs::data_dir().unwrap_or_else(std::env::temp_dir).join("agent-switchyard")
    }

    pub fn path() -> PathBuf {
        Self::data_dir().join("state.json")
    }

    /// Before the rename the data lived in %APPDATA%\my-code. On the first start under the new
    /// name, copy it over (chats and pasted pictures, with the pictures' paths updated). The old
    /// folder is left as it was, as a backup.
    fn bring_over_old_data() {
        let old = dirs::data_dir().unwrap_or_else(std::env::temp_dir).join("my-code");
        Self::bring_over(&old, &Self::data_dir());
    }

    fn bring_over(old: &PathBuf, new: &PathBuf) {
        let old_state = old.join("state.json");
        if new.join("state.json").exists() || !old_state.is_file() {
            return;
        }
        let Ok(text) = std::fs::read_to_string(&old_state) else { return };
        if std::fs::create_dir_all(new.join("attachments")).is_err() {
            return;
        }
        if let Ok(rd) = std::fs::read_dir(old.join("attachments")) {
            for e in rd.flatten() {
                if e.path().is_file() {
                    let _ = std::fs::copy(e.path(), new.join("attachments").join(e.file_name()));
                }
            }
        }
        // Paths inside the JSON have their backslashes doubled.
        let esc = |p: &PathBuf| p.join("attachments").display().to_string().replace('\\', "\\\\");
        let text = text.replace(&esc(old), &esc(new));
        let _ = std::fs::write(new.join("state.json"), text);
    }

    pub fn load() -> Store {
        Self::bring_over_old_data();
        let p = Self::path();
        let text = std::fs::read_to_string(&p).ok();
        let mut s: Store = match text.as_deref().map(serde_json::from_str::<Store>) {
            Some(Ok(s)) => s,
            Some(Err(e)) => {
                // Never lose the saved chats: keep the file that didn't load next to it.
                let keep = p.with_extension(format!("json.unreadable-{}", now()));
                let _ = std::fs::copy(&p, &keep);
                eprintln!("Saved data could not be read ({e}); a copy is at {}", keep.display());
                Store::default()
            }
            None => Store::default(),
        };
        // A run that was going when the app closed is not going any more.
        for t in &mut s.threads {
            if t.status == ThreadStatus::Working {
                t.status = ThreadStatus::Failed;
                t.messages.push(Message {
                    role: Role::Notice,
                    text: "The app closed while the agent was working.".into(),
                    detail: String::new(),
                    at: now(),
                    attachments: Vec::new(),
                    sent_with: String::new(),
                });
            }
        }
        if s.next_id == 0 {
            s.next_id = 1 + s
                .projects
                .iter()
                .map(|p| p.id)
                .chain(s.threads.iter().map(|t| t.id))
                .max()
                .unwrap_or(0);
        }
        s
    }

    pub fn save(&self) {
        let p = Self::path();
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let tmp = p.with_extension("json.tmp");
            if std::fs::write(&tmp, text).is_ok() {
                let _ = std::fs::rename(&tmp, &p);
            }
        }
    }

    pub fn new_id(&mut self) -> u64 {
        let id = self.next_id.max(1);
        self.next_id = id + 1;
        id
    }

    pub fn project(&self, id: Option<u64>) -> Option<&Project> {
        id.and_then(|id| self.projects.iter().find(|p| p.id == id))
    }

    pub fn thread(&self, id: u64) -> Option<&Thread> {
        self.threads.iter().find(|t| t.id == id)
    }

    pub fn thread_mut(&mut self, id: u64) -> Option<&mut Thread> {
        self.threads.iter_mut().find(|t| t.id == id)
    }

    pub fn add_project(&mut self, path: &str) -> u64 {
        let norm = path.trim_end_matches(['\\', '/']).to_string();
        if let Some(p) = self
            .projects
            .iter()
            .find(|p| p.path.eq_ignore_ascii_case(&norm))
        {
            return p.id;
        }
        let name = std::path::Path::new(&norm)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| norm.clone());
        let id = self.new_id();
        let t = now();
        self.projects.push(Project {
            id,
            name,
            path: norm,
            created: t,
            updated: t,
            pinned: false,
            scripts: Vec::new(),
            instructions: String::new(),
        });
        id
    }

    /// A thread is settled when someone settled it, or (auto-settle on) it has had no
    /// activity for `auto_settle_days` days. Pinned and running threads stay active.
    pub fn is_settled(&self, t: &Thread) -> bool {
        if t.status == ThreadStatus::Working {
            return false;
        }
        if t.settled_at.is_some() {
            return true;
        }
        if t.pinned && self.settings.keep_pinned_active {
            return false;
        }
        self.settings.auto_settle
            && !t.auto_settle_off
            && now() - t.updated > self.settings.auto_settle_days as i64 * 86400
    }

    pub fn default_cfg(&self) -> TurnConfig {
        let s = &self.settings;
        let provider = s.default_provider;
        let model = match provider {
            Provider::Codex => s.default_codex_model.clone(),
            Provider::Claude => s.default_claude_model.clone(),
            other => other.default_model().to_string(),
        };
        TurnConfig { provider, model, effort: s.default_effort, mode: s.default_mode, plan: false }
    }

    pub fn new_thread(&mut self, project: Option<u64>, cfg: TurnConfig) -> u64 {
        let id = self.new_id();
        let t = now();
        self.threads.push(Thread {
            id,
            project,
            title: "New thread".into(),
            created: t,
            updated: t,
            pinned: false,
            settled_at: None,
            auto_settle_off: false,
            archived: false,
            cfg,
            session_id: None,
            messages: Vec::new(),
            status: ThreadStatus::Idle,
            unread: false,
            cost_usd: 0.0,
        });
        id
    }
}

/// A title from the first message: its first line, a few words (the original asks its
/// text model to "Keep titles to a few words. Lead with the main subject.").
pub fn title_from_prompt(prompt: &str) -> String {
    let line = prompt.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let words: Vec<&str> = line.split_whitespace().take(7).collect();
    let mut t = words.join(" ");
    if t.chars().count() > 48 {
        t = t.chars().take(47).collect::<String>() + "…";
    }
    if t.is_empty() {
        "New thread".into()
    } else {
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_data_is_copied_with_picture_paths_updated() {
        let root = std::env::temp_dir().join(format!("as-rename-test-{}", std::process::id()));
        let (old, new) = (root.join("my-code"), root.join("agent-switchyard"));
        std::fs::create_dir_all(old.join("attachments")).unwrap();
        std::fs::write(old.join("attachments").join("a.png"), b"png").unwrap();
        let pic = old.join("attachments").join("a.png").display().to_string();
        let state = serde_json::json!({"threads": [{"messages": [{"attachments": [pic]}]}]}).to_string();
        std::fs::write(old.join("state.json"), &state).unwrap();
        Store::bring_over(&old, &new);
        let copied = std::fs::read_to_string(new.join("state.json")).unwrap();
        let new_pic = new.join("attachments").join("a.png").display().to_string();
        let ok = copied.contains(&new_pic.replace('\\', "\\\\")) && new.join("attachments").join("a.png").is_file();
        let old_kept = std::fs::read_to_string(old.join("state.json")).unwrap() == state;
        // A second start changes nothing (the new file is there now).
        std::fs::write(new.join("state.json"), "kept").unwrap();
        Store::bring_over(&old, &new);
        let second = std::fs::read_to_string(new.join("state.json")).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        assert!(ok, "copied state: {copied}");
        assert!(old_kept);
        assert_eq!(second, "kept");
    }
}
