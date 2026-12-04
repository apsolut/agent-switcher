//! Runs one turn of a coding agent and turns its event stream into simple events for the
//! timeline, with live text and approval requests.
//!
//! * Claude Code: `claude -p --input-format stream-json --output-format stream-json --verbose
//!   --include-partial-messages --permission-prompt-tool stdio`. The prompt goes in as a JSON
//!   user message; text arrives word by word (`stream_event` text deltas); a tool that needs
//!   permission arrives as `control_request` / `can_use_tool` and is answered with a
//!   `control_response` (allow / deny). Verified with Claude Code 2.1.328 on this computer.
//! * Codex: `codex app-server` (JSON-RPC over stdio), as the original does: `initialize`,
//!   `thread/start` or `thread/resume`, `turn/start`; `item/agentMessage/delta` for live text;
//!   `item/commandExecution/requestApproval` and `item/fileChange/requestApproval` answered with
//!   accept / acceptForSession / decline. Verified with codex 0.167 on this computer.
//!   `codex exec --json` stays as a fallback (Settings → Providers).
//!
//! Access levels (runtimeLayer-*.mjs codexRuntimeModeTurnDefaults /
//! permissionModeForClaudeRuntimePolicy): Supervised asks before commands and file changes;
//! Auto-accept edits asks before commands; Auto lets the provider's reviewer decide; Full access
//! never asks.

use crate::model::{Effort, Provider, RuntimeMode};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::process::{ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// How to answer the agent when it asks whether it may go ahead.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Decision {
    Allow,
    AllowForChat,
    Deny,
}

/// Which agent asked, and how to reply to it.
#[derive(Clone, Debug)]
pub enum ApprovalId {
    Claude { request_id: String, input: Value },
    Codex { id: Value, file_change: bool },
    /// An Agent Client Protocol agent: the request id and its offered (option id, kind) pairs.
    Acp { id: Value, options: Vec<(String, String)> },
}

#[derive(Debug, Clone)]
pub enum AgentEvent {
    Session(String),
    /// A piece of a reply being written; `key` identifies the reply.
    TextDelta { key: String, text: String },
    /// A finished reply (replaces what the deltas built).
    Text { key: String, text: String },
    Thought(String),
    Tool { title: String, output: String },
    Approval { id: ApprovalId, tool: String, title: String, detail: String },
    Done { ok: bool, text: Option<String>, cost: Option<f64> },
    Stderr(String),
    Exited(Option<i32>),
    /// Claude says whether its usage analytics are off (from its init message).
    AnalyticsOff(bool),
}

pub struct TurnRequest {
    pub provider: Provider,
    pub command: String,
    pub model: String,
    pub effort: Effort,
    pub mode: RuntimeMode,
    pub plan: bool,
    pub cwd: Option<String>,
    pub session: Option<String>,
    pub prompt: String,
    /// Pictures attached to the prompt (Codex receives them as images; Claude reads the paths).
    pub images: Vec<String>,
    /// Use `codex exec --json` instead of the app-server (no live text, no approvals).
    pub codex_exec: bool,
    /// Extra instructions for the agent (system prompt), empty for none.
    pub instructions: String,
    /// Ask the agent to switch off its own usage reporting.
    pub quiet: bool,
}

pub struct Run {
    pub rx: Receiver<AgentEvent>,
    pub pid: u32,
    pub started: Instant,
    pub last_output: Arc<Mutex<Instant>>,
    pub stopping: bool,
    stdin: Arc<Mutex<Option<ChildStdin>>>,
    provider: Provider,
}

fn send_line(stdin: &Arc<Mutex<Option<ChildStdin>>>, v: &Value) -> bool {
    let mut g = stdin.lock().unwrap();
    if let Some(s) = g.as_mut() {
        let mut line = v.to_string();
        line.push('\n');
        return s.write_all(line.as_bytes()).and_then(|_| s.flush()).is_ok();
    }
    false
}

impl Run {
    /// Ends the agent and everything it started (the whole process tree), as the
    /// containment rule of the apsolut-agents harness.
    pub fn stop(&mut self) {
        self.stopping = true;
        kill_tree(self.pid);
    }

    /// Answers an approval request. Returns false when the agent is gone.
    pub fn respond(&self, id: &ApprovalId, d: Decision) -> bool {
        match id {
            ApprovalId::Claude { request_id, input } => {
                let response = match d {
                    Decision::Allow | Decision::AllowForChat => json!({"behavior": "allow", "updatedInput": input}),
                    Decision::Deny => json!({"behavior": "deny", "message": "Declined in Agent Switchyard."}),
                };
                send_line(
                    &self.stdin,
                    &json!({"type": "control_response", "response": {"subtype": "success", "request_id": request_id, "response": response}}),
                )
            }
            ApprovalId::Codex { id, .. } => {
                let decision = match d {
                    Decision::Allow => "accept",
                    Decision::AllowForChat => "acceptForSession",
                    Decision::Deny => "decline",
                };
                send_line(&self.stdin, &json!({"id": id, "result": {"decision": decision}}))
            }
            ApprovalId::Acp { id, options } => send_line(&self.stdin, &acp_permission_answer(id, options, d)),
        }
    }

    pub fn provider(&self) -> Provider {
        self.provider
    }
}

pub fn kill_tree(pid: u32) {
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill")
            .args(["/T", "/F", "/PID", &pid.to_string()])
            .creation_flags(CREATE_NO_WINDOW)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(not(windows))]
    {
        let _ = Command::new("kill").args(["-TERM", &format!("-{pid}")]).status();
        let _ = Command::new("kill").args(["-TERM", &pid.to_string()]).status();
    }
}

fn claude_permission_mode(req: &TurnRequest) -> &'static str {
    if req.plan {
        return "plan";
    }
    match req.mode {
        RuntimeMode::FullAccess => "bypassPermissions",
        RuntimeMode::AutoAcceptEdits | RuntimeMode::Auto => "acceptEdits",
        RuntimeMode::Supervised => "default",
    }
}

/// (approval policy, sandbox) for Codex. Supervised uses workspace-write so an approved change
/// can really be written (the original pairs "untrusted" with read-only).
fn codex_policy(req: &TurnRequest) -> (&'static str, &'static str) {
    let (a, s) = match req.mode {
        RuntimeMode::Supervised => ("untrusted", "workspace-write"),
        RuntimeMode::AutoAcceptEdits => ("on-request", "workspace-write"),
        RuntimeMode::Auto => ("on-request", "workspace-write"),
        RuntimeMode::FullAccess => ("never", "danger-full-access"),
    };
    if req.plan {
        (a, "read-only")
    } else {
        (a, s)
    }
}

/// Arguments for the agent's command line.
pub fn build_args(req: &TurnRequest) -> Vec<String> {
    let mut a: Vec<String> = vec![req.command.clone()];
    match req.provider {
        Provider::Claude => {
            a.extend(
                [
                    "-p",
                    "--input-format",
                    "stream-json",
                    "--output-format",
                    "stream-json",
                    "--verbose",
                    "--include-partial-messages",
                    "--permission-prompt-tool",
                    "stdio",
                ]
                .map(String::from),
            );
            a.push("--model".into());
            a.push(req.model.clone());
            a.push("--permission-mode".into());
            a.push(claude_permission_mode(req).into());
            if !req.instructions.trim().is_empty() {
                a.push("--append-system-prompt".into());
                a.push(req.instructions.clone());
            }
            if let Some(s) = &req.session {
                a.push("--resume".into());
                a.push(s.clone());
            }
        }
        Provider::Codex if !req.codex_exec => {
            a.push("app-server".into());
            // Off by default for the app server; said explicitly anyway (a recognised key,
            // checked with --strict-config).
            if req.quiet {
                a.push("-c".into());
                a.push("analytics.enabled=false".into());
            }
        }
        Provider::Codex => {
            a.push("exec".into());
            if let Some(s) = &req.session {
                a.push("resume".into());
                a.push(s.clone());
            }
            // Images first: a following flag ends the list, so "-" (stdin) stays the prompt.
            for img in &req.images {
                a.push("--image".into());
                a.push(img.clone());
            }
            a.push("--json".into());
            a.push("--skip-git-repo-check".into());
            if req.quiet {
                a.push("-c".into());
                a.push("analytics.enabled=false".into());
            }
            a.push("-m".into());
            a.push(req.model.clone());
            a.push("-c".into());
            a.push(format!("model_reasoning_effort=\"{}\"", req.effort.codex_value()));
            // `codex exec` refuses "untrusted"; it can't ask anyway.
            let (approval, sandbox) = codex_policy(req);
            let approval = if approval == "untrusted" { "on-request" } else { approval };
            a.push("-c".into());
            a.push(format!("approval_policy=\"{approval}\""));
            a.push("-c".into());
            a.push(format!("sandbox_mode=\"{sandbox}\""));
            if req.mode == RuntimeMode::Auto && !req.plan && req.session.is_none() {
                a.push("--approve-for-me".into());
            }
            a.push("-".into());
        }
        Provider::CommandCode | Provider::Antigravity => a.push("acp".into()),
        // Not installed here, so not tested: the launch lines their documentation gives.
        Provider::Gemini => a.push("--experimental-acp".into()),
        Provider::Mistral => {
            // `vibe` is the chat program; its ACP server is the `vibe-acp` beside it.
            if a[0].eq_ignore_ascii_case("vibe") {
                a[0] = "vibe-acp".into();
            }
        }
    }
    a
}

fn plan_prompt(req: &TurnRequest) -> String {
    let mut p = String::new();
    // Agents without a system-prompt setting get the instructions in the prompt (ACP agents:
    // only when the chat starts, since they keep the conversation).
    let inline = (req.provider == Provider::Codex && req.codex_exec) || (req.provider.is_acp() && req.session.is_none());
    if inline && !req.instructions.trim().is_empty() {
        p.push_str(&format!("Instructions to follow:\n{}\n\n", req.instructions.trim()));
    }
    if req.plan && (req.provider == Provider::Codex || req.provider.is_acp()) {
        p.push_str("Plan only: inspect what you need, then reply with a step-by-step plan. Do not change any files.\n\n");
    }
    p.push_str(&req.prompt);
    p
}

pub fn start(req: TurnRequest, repaint: impl Fn() + Send + Sync + 'static) -> Result<Run, String> {
    let args = build_args(&req);
    // A .cmd/.ps1 shim (npm installs, like codex) needs the shell to start it on Windows; a
    // real .exe (claude) is started directly, so long or multi-line arguments arrive intact.
    let direct = which_exe(&args[0]);
    let mut cmd = match (&direct, cfg!(windows)) {
        (Some(exe), _) => {
            let mut c = Command::new(exe);
            c.args(&args[1..]);
            c
        }
        (None, true) => {
            let mut c = Command::new("cmd");
            c.arg("/D").arg("/C").args(&args);
            c
        }
        (None, false) => {
            let mut c = Command::new(&args[0]);
            c.args(&args[1..]);
            c
        }
    };
    if let Some(dir) = &req.cwd {
        if std::path::Path::new(dir).is_dir() {
            cmd.current_dir(dir);
        }
    }
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    // Only this agent process gets these (terminals and scripts don't).
    if req.quiet && req.provider == Provider::Claude {
        cmd.env("DISABLE_TELEMETRY", "1");
        cmd.env("DISABLE_ERROR_REPORTING", "1");
    }

    let mut child = cmd.spawn().map_err(|e| format!("Could not start {}: {e}", req.provider.label()))?;
    let pid = child.id();
    let stdin = Arc::new(Mutex::new(child.stdin.take()));
    let (tx, rx) = channel();
    let repaint: Arc<dyn Fn() + Send + Sync> = Arc::new(repaint);
    let last_output = Arc::new(Mutex::new(Instant::now()));
    let prompt = plan_prompt(&req);

    // What goes in first.
    match req.provider {
        Provider::Claude => {
            let content = Value::String(prompt.clone());
            send_line(&stdin, &json!({"type": "control_request", "request_id": "init-1", "request": {"subtype": "initialize", "hooks": null}}));
            send_line(&stdin, &json!({"type": "user", "message": {"role": "user", "content": content}}));
        }
        Provider::Codex if !req.codex_exec => {
            send_line(
                &stdin,
                &json!({"id": 1, "method": "initialize", "params": {"clientInfo": {"name": "agent-switchyard", "title": "Agent Switchyard", "version": env!("CARGO_PKG_VERSION")}, "capabilities": null}}),
            );
        }
        p if p.is_acp() => {
            send_line(
                &stdin,
                &json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": 1, "clientCapabilities": {"fs": {"readTextFile": false, "writeTextFile": false}, "terminal": false}, "clientInfo": {"name": "agent-switchyard", "title": "Agent Switchyard", "version": env!("CARGO_PKG_VERSION")}}}),
            );
        }
        _ => {
            // codex exec reads the prompt from stdin, then stdin closes.
            let p = prompt.clone();
            let s = stdin.clone();
            std::thread::spawn(move || {
                if let Some(mut w) = s.lock().unwrap().take() {
                    let _ = w.write_all(p.as_bytes());
                }
            });
        }
    }

    if let Some(err) = child.stderr.take() {
        let tx = tx.clone();
        let r = repaint.clone();
        let lo = last_output.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(err).lines().map_while(Result::ok) {
                *lo.lock().unwrap() = Instant::now();
                let _ = tx.send(AgentEvent::Stderr(line));
                r();
            }
        });
    }

    let out = child.stdout.take();
    let provider = req.provider;
    {
        let tx = tx.clone();
        let r = repaint.clone();
        let lo = last_output.clone();
        let stdin2 = stdin.clone();
        let mut acp = AcpState::new(&req, prompt.clone());
        let mut codex = CodexState::new(&req, prompt);
        let exec = req.codex_exec;
        std::thread::spawn(move || {
            let mut claude = ClaudeState::default();
            if let Some(out) = out {
                for line in BufReader::new(out).lines().map_while(Result::ok) {
                    *lo.lock().unwrap() = Instant::now();
                    let v: Option<Value> = serde_json::from_str(&line).ok();
                    let evs = match (provider, v) {
                        (_, None) => {
                            let l = line.trim();
                            if l.is_empty() { vec![] } else { vec![AgentEvent::Stderr(l.to_string())] }
                        }
                        (Provider::Claude, Some(v)) => claude.on(&v, &stdin2),
                        (Provider::Codex, Some(v)) if exec => parse_codex_exec(&v),
                        (Provider::Codex, Some(v)) => codex.on(&v, &stdin2),
                        (_, Some(v)) => acp.on(&v, &stdin2),
                    };
                    let finished = evs.iter().any(|e| matches!(e, AgentEvent::Done { .. }));
                    for ev in evs {
                        let _ = tx.send(ev);
                    }
                    r();
                    if finished {
                        // The turn is over: let the agent end (Claude), or end the server.
                        stdin2.lock().unwrap().take();
                        if (provider == Provider::Codex && !exec) || provider.is_acp() {
                            kill_tree(pid);
                        }
                    }
                }
            }
            let code = child.wait().ok().and_then(|s| s.code());
            let _ = tx.send(AgentEvent::Exited(code));
            r();
        });
    }
    Ok(Run { rx, pid, started: Instant::now(), last_output, stopping: false, stdin, provider: req.provider })
}

/// `"C:\...\pwsh.exe" -Command 'Set-Content ...'` -> `Set-Content ...` (what a reader cares
/// about); other commands are returned as they are.
pub fn readable_command(cmd: &str) -> String {
    let lower = cmd.to_lowercase();
    for marker in ["-command ", "/c ", "-c "] {
        if let Some(i) = lower.find(marker) {
            let head = &lower[..i];
            if head.contains("pwsh") || head.contains("powershell") || head.contains("cmd.exe") || head.contains("bash") {
                let rest = cmd[i + marker.len()..].trim();
                let rest = rest.strip_prefix('\'').and_then(|r| r.strip_suffix('\'')).unwrap_or(rest);
                let rest = rest.strip_prefix('"').and_then(|r| r.strip_suffix('"')).unwrap_or(rest);
                return rest.to_string();
            }
        }
    }
    cmd.to_string()
}

/// The full path of `name` when it is a real .exe (on PATH or given as a path).
fn which_exe(name: &str) -> Option<std::path::PathBuf> {
    let p = std::path::Path::new(name);
    if p.is_absolute() {
        return (p.extension().map(|e| e.eq_ignore_ascii_case("exe")).unwrap_or(false) && p.is_file()).then(|| p.to_path_buf());
    }
    let file = if name.to_lowercase().ends_with(".exe") { name.to_string() } else { format!("{name}.exe") };
    std::env::var_os("PATH").and_then(|path| std::env::split_paths(&path).map(|d| d.join(&file)).find(|c| c.is_file()))
}

fn s(v: &Value, k: &str) -> String {
    v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string()
}

fn short(text: &str, n: usize) -> String {
    let t: String = text.chars().take(n).collect();
    if text.chars().count() > n {
        t + "…"
    } else {
        t
    }
}

fn tool_title(name: &str, input: &Value) -> String {
    let pick = ["command", "file_path", "path", "pattern", "url", "query", "description"]
        .iter()
        .find_map(|k| input.get(*k).and_then(|x| x.as_str()).map(|x| x.to_string()));
    match pick {
        Some(p) => format!("{name}  {}", short(&p, 120)),
        None => name.to_string(),
    }
}

#[derive(Default)]
struct ClaudeState {
    message_id: String,
}

impl ClaudeState {
    fn on(&mut self, v: &Value, stdin: &Arc<Mutex<Option<ChildStdin>>>) -> Vec<AgentEvent> {
        let mut out = Vec::new();
        match s(v, "type").as_str() {
            "system" => {
                let id = s(v, "session_id");
                if s(v, "subtype") == "init" && !id.is_empty() {
                    out.push(AgentEvent::Session(id));
                    if let Some(off) = v.get("analytics_disabled").and_then(|x| x.as_bool()) {
                        out.push(AgentEvent::AnalyticsOff(off));
                    }
                }
            }
            "stream_event" => {
                let ev = v.get("event").cloned().unwrap_or(Value::Null);
                match s(&ev, "type").as_str() {
                    "message_start" => self.message_id = ev.pointer("/message/id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                    "content_block_delta" => {
                        if ev.pointer("/delta/type").and_then(|x| x.as_str()) == Some("text_delta") {
                            let idx = ev.get("index").and_then(|x| x.as_u64()).unwrap_or(0);
                            let text = ev.pointer("/delta/text").and_then(|x| x.as_str()).unwrap_or("").to_string();
                            out.push(AgentEvent::TextDelta { key: format!("{}:{idx}", self.message_id), text });
                        }
                    }
                    _ => {}
                }
            }
            "assistant" => {
                let mid = v.pointer("/message/id").and_then(|x| x.as_str()).unwrap_or("").to_string();
                if let Some(items) = v.pointer("/message/content").and_then(|c| c.as_array()) {
                    for (i, it) in items.iter().enumerate() {
                        match s(it, "type").as_str() {
                            "text" => {
                                let t = s(it, "text");
                                if !t.trim().is_empty() {
                                    out.push(AgentEvent::Text { key: format!("{mid}:{i}"), text: t });
                                }
                            }
                            "thinking" => {
                                let t = s(it, "thinking");
                                if !t.trim().is_empty() {
                                    out.push(AgentEvent::Thought(t));
                                }
                            }
                            "tool_use" => out.push(AgentEvent::Tool {
                                title: tool_title(&s(it, "name"), it.get("input").unwrap_or(&Value::Null)),
                                output: String::new(),
                            }),
                            _ => {}
                        }
                    }
                }
            }
            "user" => {
                if let Some(items) = v.pointer("/message/content").and_then(|c| c.as_array()) {
                    for it in items {
                        if s(it, "type") == "tool_result" {
                            let text = match it.get("content") {
                                Some(Value::String(t)) => t.clone(),
                                Some(Value::Array(a)) => a.iter().map(|x| s(x, "text")).collect::<Vec<_>>().join("\n"),
                                _ => String::new(),
                            };
                            out.push(AgentEvent::Tool { title: String::new(), output: short(&text, 4000) });
                        }
                    }
                }
            }
            "control_request" => {
                let req = v.get("request").cloned().unwrap_or(Value::Null);
                let rid = s(v, "request_id");
                if s(&req, "subtype") == "can_use_tool" {
                    let tool = s(&req, "tool_name");
                    let input = req.get("input").cloned().unwrap_or(json!({}));
                    let title = match tool.as_str() {
                        "Bash" | "PowerShell" => format!("Run a command: {}", short(&s(&input, "command"), 200)),
                        "Write" => format!("Create or overwrite {}", s(&input, "file_path")),
                        "Edit" | "MultiEdit" | "NotebookEdit" => format!("Edit {}", s(&input, "file_path")),
                        "WebFetch" => format!("Open {}", s(&input, "url")),
                        other => format!("Use {}", if other.is_empty() { "a tool" } else { other }),
                    };
                    let detail = match tool.as_str() {
                        "Write" => short(&s(&input, "content"), 1500),
                        "Edit" => format!("- {}\n+ {}", short(&s(&input, "old_string"), 700), short(&s(&input, "new_string"), 700)),
                        _ => {
                            let d = s(&input, "description");
                            if d.is_empty() { short(&serde_json::to_string_pretty(&input).unwrap_or_default(), 1500) } else { d }
                        }
                    };
                    out.push(AgentEvent::Approval { id: ApprovalId::Claude { request_id: rid, input }, tool, title, detail });
                } else if !rid.is_empty() {
                    // A request this app doesn't handle: answer so the agent doesn't wait.
                    send_line(stdin, &json!({"type": "control_response", "response": {"subtype": "error", "request_id": rid, "error": "not supported by Agent Switchyard"}}));
                }
            }
            "result" => {
                let id = s(v, "session_id");
                if !id.is_empty() {
                    out.push(AgentEvent::Session(id));
                }
                let is_err = v.get("is_error").and_then(|x| x.as_bool()).unwrap_or(false);
                let text = v.get("result").and_then(|x| x.as_str()).map(String::from);
                out.push(AgentEvent::Done { ok: !is_err, text: if is_err { text } else { None }, cost: v.get("total_cost_usd").and_then(|x| x.as_f64()) });
            }
            _ => {}
        }
        out
    }
}

/// The Codex app-server conversation for one turn.
struct CodexState {
    model: String,
    effort: String,
    cwd: Option<String>,
    approval: String,
    sandbox: String,
    reviewer: Option<String>,
    resume: Option<String>,
    instructions: String,
    prompt: String,
    images: Vec<String>,
    thread_id: String,
    file_changes: HashMap<String, String>,
}

impl CodexState {
    fn new(req: &TurnRequest, prompt: String) -> Self {
        let (a, sb) = codex_policy(req);
        CodexState {
            model: req.model.clone(),
            effort: req.effort.codex_value().into(),
            cwd: req.cwd.clone(),
            approval: a.into(),
            sandbox: sb.into(),
            reviewer: (req.mode == RuntimeMode::Auto && !req.plan).then(|| "auto_review".to_string()),
            resume: req.session.clone(),
            instructions: req.instructions.clone(),
            prompt,
            images: req.images.clone(),
            thread_id: String::new(),
            file_changes: HashMap::new(),
        }
    }

    fn thread_params(&self) -> Value {
        let mut p = json!({"model": self.model, "approvalPolicy": self.approval, "sandbox": self.sandbox});
        if let Some(c) = &self.cwd {
            p["cwd"] = json!(c);
        }
        if let Some(r) = &self.reviewer {
            p["approvalsReviewer"] = json!(r);
        }
        if !self.instructions.trim().is_empty() {
            p["developerInstructions"] = json!(self.instructions);
        }
        p
    }

    fn start_turn(&self, stdin: &Arc<Mutex<Option<ChildStdin>>>) {
        let mut input = vec![json!({"type": "text", "text": self.prompt, "text_elements": []})];
        for img in &self.images {
            input.push(json!({"type": "localImage", "path": img}));
        }
        send_line(
            stdin,
            &json!({"id": 3, "method": "turn/start", "params": {"threadId": self.thread_id, "input": input, "effort": self.effort, "model": self.model}}),
        );
    }

    fn on(&mut self, v: &Value, stdin: &Arc<Mutex<Option<ChildStdin>>>) -> Vec<AgentEvent> {
        let mut out = Vec::new();
        let method = s(v, "method");
        let has_id = v.get("id").map(|x| !x.is_null()).unwrap_or(false);

        // Replies to our requests.
        if method.is_empty() && has_id {
            let id = v.get("id").and_then(|x| x.as_i64()).unwrap_or(-1);
            if let Some(err) = v.get("error") {
                let msg = err.get("message").and_then(|x| x.as_str()).unwrap_or("Codex refused the request").to_string();
                if id == 2 && self.resume.is_some() {
                    // The saved conversation can't be resumed: start a new one.
                    out.push(AgentEvent::Stderr(format!("Could not resume the Codex conversation ({msg}); starting a new one.")));
                    self.resume = None;
                    send_line(stdin, &json!({"id": 4, "method": "thread/start", "params": self.thread_params()}));
                } else {
                    out.push(AgentEvent::Done { ok: false, text: Some(msg), cost: None });
                }
                return out;
            }
            match id {
                1 => {
                    send_line(stdin, &json!({"method": "initialized"}));
                    match &self.resume {
                        Some(t) => {
                            let mut p = self.thread_params();
                            p["threadId"] = json!(t);
                            p["excludeTurns"] = json!(true);
                            send_line(stdin, &json!({"id": 2, "method": "thread/resume", "params": p}));
                        }
                        None => {
                            send_line(stdin, &json!({"id": 2, "method": "thread/start", "params": self.thread_params()}));
                        }
                    }
                }
                2 | 4 => {
                    self.thread_id = v.pointer("/result/thread/id").and_then(|x| x.as_str()).unwrap_or("").to_string();
                    if !self.thread_id.is_empty() {
                        out.push(AgentEvent::Session(self.thread_id.clone()));
                    }
                    self.start_turn(stdin);
                }
                _ => {}
            }
            return out;
        }

        // Requests from Codex: approvals.
        if has_id && !method.is_empty() {
            let id = v.get("id").cloned().unwrap_or(Value::Null);
            let p = v.get("params").cloned().unwrap_or(Value::Null);
            match method.as_str() {
                "item/commandExecution/requestApproval" | "execCommandApproval" => {
                    let cmd = p.get("command").and_then(|c| c.as_str().map(String::from).or_else(|| c.as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(" ")))).unwrap_or_default();
                    let mut detail = s(&p, "reason");
                    let cwd = s(&p, "cwd");
                    if !cwd.is_empty() {
                        detail = if detail.is_empty() { format!("in {cwd}") } else { format!("{detail}\nin {cwd}") };
                    }
                    out.push(AgentEvent::Approval {
                        id: ApprovalId::Codex { id, file_change: false },
                        tool: "command".into(),
                        title: format!("Run a command: {}", short(&readable_command(&cmd), 220)),
                        detail,
                    });
                }
                "item/fileChange/requestApproval" | "applyPatchApproval" => {
                    let item = s(&p, "itemId");
                    let files = self.file_changes.get(&item).cloned().unwrap_or_default();
                    let reason = s(&p, "reason");
                    out.push(AgentEvent::Approval {
                        id: ApprovalId::Codex { id, file_change: true },
                        tool: "files".into(),
                        title: if files.is_empty() { "Change files".into() } else { format!("Change {}", short(&files.replace('\n', ", "), 200)) },
                        detail: reason,
                    });
                }
                _ => {
                    // Not handled here: say so, so the turn doesn't hang.
                    send_line(stdin, &json!({"id": id, "error": {"code": -32601, "message": "not supported by Agent Switchyard"}}));
                }
            }
            return out;
        }

        let p = v.get("params").cloned().unwrap_or(Value::Null);
        match method.as_str() {
            "item/agentMessage/delta" => out.push(AgentEvent::TextDelta { key: s(&p, "itemId"), text: s(&p, "delta") }),
            "item/started" => {
                let item = p.get("item").cloned().unwrap_or(Value::Null);
                if s(&item, "type") == "fileChange" {
                    let files = item.get("changes").and_then(|c| c.as_array()).map(|a| a.iter().map(|c| s(c, "path")).collect::<Vec<_>>().join("\n")).unwrap_or_default();
                    self.file_changes.insert(s(&item, "id"), files);
                }
            }
            "item/completed" => {
                let item = p.get("item").cloned().unwrap_or(Value::Null);
                match s(&item, "type").as_str() {
                    "agentMessage" => out.push(AgentEvent::Text { key: s(&item, "id"), text: s(&item, "text") }),
                    "reasoning" => {
                        let t = item.get("summary").and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join("\n")).unwrap_or_default();
                        if !t.trim().is_empty() {
                            out.push(AgentEvent::Thought(t));
                        }
                    }
                    "commandExecution" => {
                        let code = item.get("exitCode").and_then(|x| x.as_i64());
                        let mut title = format!("Ran  {}", short(&readable_command(&s(&item, "command")), 140));
                        if let Some(c) = code {
                            if c != 0 {
                                title.push_str(&format!("  (exit {c})"));
                            }
                        }
                        if s(&item, "status") == "declined" {
                            title.push_str("  (declined)");
                        }
                        out.push(AgentEvent::Tool { title, output: short(&s(&item, "aggregatedOutput"), 4000) });
                    }
                    "fileChange" => {
                        let files = item
                            .get("changes")
                            .and_then(|c| c.as_array())
                            .map(|a| a.iter().map(|c| format!("{} {}\n{}", s(c, "kind"), s(c, "path"), short(&s(c, "diff"), 1500))).collect::<Vec<_>>().join("\n"))
                            .unwrap_or_default();
                        out.push(AgentEvent::Tool { title: "Edited files".into(), output: files });
                    }
                    "webSearch" => out.push(AgentEvent::Tool { title: format!("Searched the web  {}", s(&item, "query")), output: String::new() }),
                    "mcpToolCall" => out.push(AgentEvent::Tool { title: format!("{}  {}", s(&item, "server"), s(&item, "tool")), output: String::new() }),
                    _ => {}
                }
            }
            "turn/completed" => {
                let status = p.pointer("/turn/status").and_then(|x| x.as_str()).unwrap_or("completed").to_string();
                let err = p.pointer("/turn/error/message").and_then(|x| x.as_str()).map(String::from);
                out.push(AgentEvent::Done { ok: status == "completed", text: err.or((status != "completed").then(|| format!("The turn ended: {status}"))), cost: None });
            }
            "error" => {
                let msg = p.pointer("/error/message").and_then(|x| x.as_str()).unwrap_or("").to_string();
                let retry = p.get("willRetry").and_then(|x| x.as_bool()).unwrap_or(false);
                if !msg.is_empty() {
                    out.push(AgentEvent::Stderr(if retry { format!("{msg} (retrying)") } else { msg }));
                }
            }
            _ => {}
        }
        out
    }
}

// ---- Agent Client Protocol (Command Code, Antigravity, Gemini CLI, Mistral Vibe) ----------
//
// JSON-RPC 2.0, one message per line. Verified on this computer with Command Code 1.94 and
// Antigravity 1.5 (`<cmd> acp`): `initialize`; `session/new {cwd, mcpServers}` (or
// `session/resume {sessionId, cwd, mcpServers}`, which doesn't replay old messages; or
// `session/load`, which does, so updates are ignored until it answers); `session/set_mode`
// with one of the mode ids the agent offers; `session/prompt`. Live text arrives as
// `session/update` agent_message_chunk; tools as tool_call / tool_call_update; approvals as
// `session/request_permission` with options answered by kind (allow_once, allow_always,
// reject_once). The prompt's reply carries the stopReason that ends the turn.

/// The reply to a permission request: the option whose kind matches the decision.
fn acp_permission_answer(id: &Value, options: &[(String, String)], d: Decision) -> Value {
    let wanted: &[&str] = match d {
        Decision::Allow => &["allow_once", "allow_always"],
        Decision::AllowForChat => &["allow_always", "allow_once"],
        Decision::Deny => &["reject_once", "reject_always"],
    };
    let pick = wanted.iter().find_map(|k| options.iter().find(|(_, kind)| kind == k)).map(|(o, _)| o.clone());
    match pick {
        Some(o) => json!({"jsonrpc": "2.0", "id": id, "result": {"outcome": {"outcome": "selected", "optionId": o}}}),
        // No option to decline with: cancelling is the protocol's way to say no.
        None => json!({"jsonrpc": "2.0", "id": id, "result": {"outcome": {"outcome": "cancelled"}}}),
    }
}

/// Which of the agent's mode ids fits the access level (None: leave the agent's own default).
fn acp_mode_for(req: &TurnRequest, modes: &[String]) -> Option<String> {
    let find = |names: &[&str]| names.iter().find_map(|n| modes.iter().find(|m| m.eq_ignore_ascii_case(n)).cloned());
    if req.plan {
        return find(&["plan"]);
    }
    match req.mode {
        RuntimeMode::Supervised => find(&["default"]),
        RuntimeMode::AutoAcceptEdits => find(&["accept-edits", "auto-accept", "acceptEdits", "auto_edit", "autoEdit"]),
        RuntimeMode::Auto => find(&["auto", "dont-ask"]),
        RuntimeMode::FullAccess => find(&["bypass", "bypassPermissions", "yolo", "dont-ask", "auto"]),
    }
}

fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

fn image_mime(path: &str) -> &'static str {
    match std::path::Path::new(path).extension().and_then(|e| e.to_str()).map(|e| e.to_lowercase()).as_deref() {
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("bmp") => "image/bmp",
        _ => "image/png",
    }
}

struct AcpState {
    provider: Provider,
    label: &'static str,
    cwd: String,
    resume: Option<String>,
    model: String,
    prompt: String,
    images: Vec<String>,
    /// The mode wanted for this turn, decided once the agent lists its modes.
    full_access: bool,
    req_mode: TurnRequest,
    session: String,
    images_ok: bool,
    can_resume: bool,
    can_load: bool,
    /// While `session/load` replays the old conversation: ignore its updates.
    loading: bool,
    /// Text pieces go to one reply; a tool call starts the next one.
    reply_no: u32,
    thought: String,
    tools: HashMap<String, String>,
    done_tools: std::collections::HashSet<String>,
}

const ACP_INIT: i64 = 1;
const ACP_SESSION: i64 = 2;
const ACP_NEW_AFTER_FAIL: i64 = 3;
const ACP_SET_MODE: i64 = 4;
const ACP_SET_MODEL: i64 = 5;
const ACP_PROMPT: i64 = 6;

impl AcpState {
    fn new(req: &TurnRequest, prompt: String) -> Self {
        AcpState {
            provider: req.provider,
            label: req.provider.label(),
            cwd: req.cwd.clone().filter(|c| std::path::Path::new(c).is_dir()).unwrap_or_else(|| std::env::current_dir().map(|d| d.display().to_string()).unwrap_or_default()),
            resume: req.session.clone(),
            model: req.model.clone(),
            prompt,
            images: req.images.clone(),
            full_access: req.mode == RuntimeMode::FullAccess && !req.plan,
            req_mode: TurnRequest {
                provider: req.provider,
                command: String::new(),
                model: String::new(),
                effort: req.effort,
                mode: req.mode,
                plan: req.plan,
                cwd: None,
                session: None,
                prompt: String::new(),
                images: Vec::new(),
                codex_exec: false,
                instructions: String::new(),
                quiet: false,
            },
            session: String::new(),
            images_ok: false,
            can_resume: false,
            can_load: false,
            loading: false,
            reply_no: 0,
            thought: String::new(),
            tools: HashMap::new(),
            done_tools: Default::default(),
        }
    }

    fn rpc(id: i64, method: &str, params: Value) -> Value {
        json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
    }

    fn new_session(&self, stdin: &Arc<Mutex<Option<ChildStdin>>>, id: i64) {
        send_line(stdin, &Self::rpc(id, "session/new", json!({"cwd": self.cwd, "mcpServers": []})));
    }

    fn flush_thought(&mut self, out: &mut Vec<AgentEvent>) {
        let t = std::mem::take(&mut self.thought);
        if !t.trim().is_empty() {
            out.push(AgentEvent::Thought(t.trim().to_string()));
        }
    }

    /// After the session exists: the mode, then the model, then the prompt.
    fn after_session(&mut self, result: &Value, stdin: &Arc<Mutex<Option<ChildStdin>>>, out: &mut Vec<AgentEvent>) {
        let modes: Vec<String> = result
            .pointer("/modes/availableModes")
            .and_then(|m| m.as_array())
            .map(|a| a.iter().map(|m| s(m, "id")).filter(|x| !x.is_empty()).collect())
            .unwrap_or_default();
        let current = result.pointer("/modes/currentModeId").and_then(|x| x.as_str()).unwrap_or("").to_string();
        let wanted = acp_mode_for(&self.req_mode, &modes);
        match &wanted {
            Some(m) if *m != current => {
                send_line(stdin, &Self::rpc(ACP_SET_MODE, "session/set_mode", json!({"sessionId": self.session, "modeId": m})));
                return;
            }
            None if !modes.is_empty() && self.req_mode.mode != RuntimeMode::Supervised => {
                out.push(AgentEvent::Stderr(format!("{} has no mode for this access level; it will ask as usual.", self.label)));
            }
            _ => {}
        }
        self.set_model(stdin);
    }

    fn set_model(&mut self, stdin: &Arc<Mutex<Option<ChildStdin>>>) {
        if self.model.is_empty() || self.model == "default" {
            self.send_prompt(stdin);
        } else {
            send_line(stdin, &Self::rpc(ACP_SET_MODEL, "session/set_config_option", json!({"sessionId": self.session, "configId": "model", "value": self.model})));
        }
    }

    fn send_prompt(&mut self, stdin: &Arc<Mutex<Option<ChildStdin>>>) {
        let mut parts = vec![json!({"type": "text", "text": self.prompt})];
        for img in &self.images {
            match std::fs::read(img) {
                Ok(bytes) if self.images_ok => parts.push(json!({"type": "image", "mimeType": image_mime(img), "data": base64(&bytes)})),
                _ => parts[0] = json!({"type": "text", "text": format!("{}\n\nAttached file: {img}", s(&parts[0], "text"))}),
            }
        }
        send_line(stdin, &Self::rpc(ACP_PROMPT, "session/prompt", json!({"sessionId": self.session, "prompt": parts})));
    }

    fn content_text(content: &Value) -> String {
        // tool_call content: [{type:"content", content:{type:"text", text}}, {type:"diff", path, newText}, ...]
        let Some(arr) = content.as_array() else { return String::new() };
        arr.iter()
            .map(|c| match s(c, "type").as_str() {
                "content" => c.pointer("/content/text").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                "diff" => format!("{}\n{}", s(c, "path"), short(c.get("newText").and_then(|x| x.as_str()).unwrap_or(""), 1500)),
                _ => String::new(),
            })
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn on(&mut self, v: &Value, stdin: &Arc<Mutex<Option<ChildStdin>>>) -> Vec<AgentEvent> {
        let mut out = Vec::new();
        let method = s(v, "method");
        let id = v.get("id").cloned().unwrap_or(Value::Null);
        let has_id = !id.is_null();

        // Replies to our requests.
        if method.is_empty() && has_id {
            let n = id.as_i64().unwrap_or(-1);
            if let Some(err) = v.get("error") {
                let msg = err.get("message").and_then(|x| x.as_str()).unwrap_or("refused").to_string();
                match n {
                    ACP_SESSION if self.resume.is_some() => {
                        out.push(AgentEvent::Stderr(format!("Could not continue the {} conversation ({msg}); starting a new one.", self.label)));
                        self.resume = None;
                        self.loading = false;
                        self.new_session(stdin, ACP_NEW_AFTER_FAIL);
                    }
                    ACP_SET_MODE => {
                        out.push(AgentEvent::Stderr(format!("{} didn't switch mode ({msg}).", self.label)));
                        self.set_model(stdin);
                    }
                    ACP_SET_MODEL => {
                        out.push(AgentEvent::Stderr(format!("{} didn't switch to model {} ({msg}); using its default.", self.label, self.model)));
                        self.send_prompt(stdin);
                    }
                    _ => {
                        let lower = msg.to_lowercase();
                        let text = if lower.contains("auth") || lower.contains("login") || lower.contains("sign in") {
                            format!("{} needs you to sign in first: run `{}` once in a terminal. ({msg})", self.label, self.provider.default_command())
                        } else {
                            format!("{}: {msg}", self.label)
                        };
                        out.push(AgentEvent::Done { ok: false, text: Some(text), cost: None });
                    }
                }
                return out;
            }
            let result = v.get("result").cloned().unwrap_or(Value::Null);
            match n {
                ACP_INIT => {
                    let caps = result.get("agentCapabilities").cloned().unwrap_or(Value::Null);
                    self.images_ok = caps.pointer("/promptCapabilities/image").and_then(|x| x.as_bool()).unwrap_or(false);
                    self.can_resume = caps.pointer("/sessionCapabilities/resume").is_some();
                    self.can_load = caps.get("loadSession").and_then(|x| x.as_bool()).unwrap_or(false);
                    match self.resume.clone() {
                        Some(sid) if self.can_resume || self.can_load => {
                            self.session = sid.clone();
                            let method = if self.can_resume { "session/resume" } else { "session/load" };
                            self.loading = !self.can_resume;
                            send_line(stdin, &Self::rpc(ACP_SESSION, method, json!({"sessionId": sid, "cwd": self.cwd, "mcpServers": []})));
                        }
                        _ => {
                            self.resume = None;
                            self.new_session(stdin, ACP_SESSION);
                        }
                    }
                }
                ACP_SESSION | ACP_NEW_AFTER_FAIL => {
                    self.loading = false;
                    if let Some(sid) = result.get("sessionId").and_then(|x| x.as_str()) {
                        self.session = sid.to_string();
                    }
                    if !self.session.is_empty() {
                        out.push(AgentEvent::Session(self.session.clone()));
                    }
                    self.after_session(&result, stdin, &mut out);
                }
                ACP_SET_MODE => self.set_model(stdin),
                ACP_SET_MODEL => self.send_prompt(stdin),
                ACP_PROMPT => {
                    self.flush_thought(&mut out);
                    let reason = s(&result, "stopReason");
                    let (ok, text) = match reason.as_str() {
                        "end_turn" | "" => (true, None),
                        "cancelled" => (false, Some("Stopped.".to_string())),
                        "refusal" => (false, Some(format!("{} refused to continue.", self.label))),
                        "max_tokens" | "max_turn_requests" => (true, Some(format!("{} stopped early ({reason}).", self.label))),
                        other => (true, Some(format!("{} stopped: {other}", self.label))),
                    };
                    out.push(AgentEvent::Done { ok, text, cost: None });
                }
                _ => {}
            }
            return out;
        }

        // Requests from the agent.
        if has_id && !method.is_empty() {
            let p = v.get("params").cloned().unwrap_or(Value::Null);
            if method == "session/request_permission" {
                let options: Vec<(String, String)> = p
                    .get("options")
                    .and_then(|o| o.as_array())
                    .map(|a| a.iter().map(|o| (s(o, "optionId"), s(o, "kind"))).collect())
                    .unwrap_or_default();
                if self.full_access {
                    // Full access: the agent had no mode that never asks, so the answer is yes.
                    send_line(stdin, &acp_permission_answer(&id, &options, Decision::Allow));
                    return out;
                }
                let tc = p.get("toolCall").cloned().unwrap_or(Value::Null);
                let mut title = s(&tc, "title");
                if title.is_empty() {
                    title = self.tools.get(&s(&tc, "toolCallId")).cloned().unwrap_or_else(|| "Use a tool".into());
                }
                let kind = s(&tc, "kind");
                let detail = tc.get("rawInput").and_then(|r| r.get("command").or_else(|| r.get("content"))).and_then(|x| x.as_str()).map(|x| short(x, 600)).unwrap_or_default();
                self.flush_thought(&mut out);
                out.push(AgentEvent::Approval { id: ApprovalId::Acp { id, options }, tool: if kind.is_empty() { "tool".into() } else { kind }, title: short(&title, 220), detail });
            } else {
                // Files and terminals stay with the agent (not offered in initialize).
                send_line(stdin, &json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": "not supported by Agent Switchyard"}}));
            }
            return out;
        }

        if method != "session/update" || self.loading {
            return out;
        }
        let u = v.pointer("/params/update").cloned().unwrap_or(Value::Null);
        match s(&u, "sessionUpdate").as_str() {
            "agent_message_chunk" => {
                let t = u.pointer("/content/text").and_then(|x| x.as_str()).unwrap_or("");
                if !t.is_empty() {
                    self.flush_thought(&mut out);
                    out.push(AgentEvent::TextDelta { key: format!("acp-{}-{}", self.session, self.reply_no), text: t.to_string() });
                }
            }
            "agent_thought_chunk" => {
                self.thought.push_str(u.pointer("/content/text").and_then(|x| x.as_str()).unwrap_or(""));
            }
            "tool_call" | "tool_call_update" => {
                let tid = s(&u, "toolCallId");
                let title = s(&u, "title");
                if !title.is_empty() {
                    self.tools.insert(tid.clone(), title);
                }
                let status = s(&u, "status");
                if (status == "completed" || status == "failed") && !self.done_tools.contains(&tid) {
                    self.done_tools.insert(tid.clone());
                    self.flush_thought(&mut out);
                    let mut title = self.tools.get(&tid).cloned().unwrap_or_else(|| "Tool".into());
                    if status == "failed" {
                        title.push_str("  (failed)");
                    }
                    let output = u.get("content").map(Self::content_text).unwrap_or_default();
                    out.push(AgentEvent::Tool { title: short(&title, 200), output: short(&output, 4000) });
                    self.reply_no += 1;
                }
            }
            _ => {}
        }
        out
    }
}

/// `codex exec --json` events (the fallback).
fn parse_codex_exec(v: &Value) -> Vec<AgentEvent> {
    let mut out = Vec::new();
    match s(v, "type").as_str() {
        "thread.started" => {
            let id = s(v, "thread_id");
            if !id.is_empty() {
                out.push(AgentEvent::Session(id));
            }
        }
        "item.completed" => {
            let item = v.get("item").cloned().unwrap_or(Value::Null);
            match s(&item, "type").as_str() {
                "agent_message" => out.push(AgentEvent::Text { key: s(&item, "id"), text: s(&item, "text") }),
                "reasoning" => {
                    let t = s(&item, "text");
                    if !t.trim().is_empty() {
                        out.push(AgentEvent::Thought(t));
                    }
                }
                "command_execution" => {
                    let code = item.get("exit_code").and_then(|x| x.as_i64());
                    let mut title = format!("Ran  {}", short(&s(&item, "command"), 140));
                    if let Some(c) = code {
                        if c != 0 {
                            title.push_str(&format!("  (exit {c})"));
                        }
                    }
                    out.push(AgentEvent::Tool { title, output: short(&s(&item, "aggregated_output"), 4000) });
                }
                "file_change" => {
                    let files = item
                        .get("changes")
                        .and_then(|c| c.as_array())
                        .map(|a| a.iter().map(|c| format!("{} {}", s(c, "kind"), s(c, "path"))).collect::<Vec<_>>().join("\n"))
                        .unwrap_or_default();
                    out.push(AgentEvent::Tool { title: "Edited files".into(), output: files });
                }
                "web_search" => out.push(AgentEvent::Tool { title: format!("Searched the web  {}", s(&item, "query")), output: String::new() }),
                "mcp_tool_call" => out.push(AgentEvent::Tool { title: format!("{}  {}", s(&item, "server"), s(&item, "tool")), output: String::new() }),
                "error" => out.push(AgentEvent::Stderr(s(&item, "message"))),
                _ => {}
            }
        }
        "turn.completed" => out.push(AgentEvent::Done { ok: true, text: None, cost: None }),
        "turn.failed" => out.push(AgentEvent::Done { ok: false, text: v.pointer("/error/message").and_then(|x| x.as_str()).map(String::from), cost: None }),
        "error" => out.push(AgentEvent::Stderr(s(v, "message"))),
        _ => {}
    }
    out
}

/// "claude 2.1.3" — what `--version` says, or None when it isn't installed.
pub fn version(command: &str) -> Option<String> {
    let mut c = if cfg!(windows) {
        let mut c = Command::new("cmd");
        c.args(["/D", "/C", command, "--version"]);
        c
    } else {
        let mut c = Command::new(command);
        c.arg("--version");
        c
    };
    #[cfg(windows)]
    c.creation_flags(CREATE_NO_WINDOW);
    let mut child = c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    // A program that waits instead of printing its version is given up on after 15 seconds.
    let out = child.stdout.take();
    let reader = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(mut o) = out {
            let _ = std::io::Read::read_to_string(&mut o, &mut s);
        }
        s
    });
    let deadline = Instant::now() + std::time::Duration::from_secs(15);
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break Some(st),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(std::time::Duration::from_millis(50)),
            _ => {
                kill_tree(child.id());
                let _ = child.wait();
                break None;
            }
        }
    };
    if !status?.success() {
        return None;
    }
    let t = reader.join().ok()?.trim().to_string();
    // "Command Code v1.94.0" or "1.94.0": the first line that says something.
    t.lines().map(str::trim).find(|l| !l.is_empty()).map(String::from)
}

/// Asks every agent for its version at once (one slow program doesn't hold up the others).
pub fn spawn_versions(cmds: Vec<(Provider, String)>, tx: Sender<(Provider, Option<String>)>) {
    for (p, c) in cmds {
        let tx = tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send((p, version(&c)));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(mode: RuntimeMode, plan: bool) -> TurnRequest {
        TurnRequest {
            provider: Provider::CommandCode,
            command: String::new(),
            model: String::new(),
            effort: Effort::Low,
            mode,
            plan,
            cwd: None,
            session: None,
            prompt: String::new(),
            images: vec![],
            codex_exec: false,
            instructions: String::new(),
            quiet: false,
        }
    }

    #[test]
    fn modes_follow_what_each_agent_offers() {
        // Command Code 1.94 and Antigravity 1.5, as they listed their modes.
        let cc: Vec<String> = ["default", "auto-accept", "plan", "dont-ask", "bypass"].map(String::from).to_vec();
        let agy: Vec<String> = ["default", "accept-edits", "auto", "plan"].map(String::from).to_vec();
        assert_eq!(acp_mode_for(&req(RuntimeMode::Supervised, false), &cc).as_deref(), Some("default"));
        assert_eq!(acp_mode_for(&req(RuntimeMode::AutoAcceptEdits, false), &cc).as_deref(), Some("auto-accept"));
        assert_eq!(acp_mode_for(&req(RuntimeMode::AutoAcceptEdits, false), &agy).as_deref(), Some("accept-edits"));
        assert_eq!(acp_mode_for(&req(RuntimeMode::FullAccess, false), &cc).as_deref(), Some("bypass"));
        // agy has no never-ask mode: "auto", and the app answers its questions with yes.
        assert_eq!(acp_mode_for(&req(RuntimeMode::FullAccess, false), &agy).as_deref(), Some("auto"));
        assert_eq!(acp_mode_for(&req(RuntimeMode::FullAccess, true), &agy).as_deref(), Some("plan"));
    }

    #[test]
    fn permission_answers_pick_by_kind() {
        let opts: Vec<(String, String)> = [("a1", "allow_once"), ("a2", "allow_always"), ("r1", "reject_once")].iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        let id = json!(7);
        assert_eq!(acp_permission_answer(&id, &opts, Decision::Allow).pointer("/result/outcome/optionId"), Some(&json!("a1")));
        assert_eq!(acp_permission_answer(&id, &opts, Decision::AllowForChat).pointer("/result/outcome/optionId"), Some(&json!("a2")));
        assert_eq!(acp_permission_answer(&id, &opts, Decision::Deny).pointer("/result/outcome/optionId"), Some(&json!("r1")));
        let no_reject = vec![("a1".to_string(), "allow_once".to_string())];
        assert_eq!(acp_permission_answer(&id, &no_reject, Decision::Deny).pointer("/result/outcome/outcome"), Some(&json!("cancelled")));
    }

    #[test]
    fn base64_matches_the_standard() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }
}
