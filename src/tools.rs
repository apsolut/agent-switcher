//! Git changes, the terminal drawer's command runner, and "open in editor".

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver};

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn quiet(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.stdin(Stdio::null())
}

/// When the user's ~/.gitconfig is a symbolic link (e.g. into a dotfiles repo), some Git
/// builds fail with "unable to access '.gitconfig': Invalid argument" and every command exits
/// 128. Point Git (and every agent and command this app starts) at the real file instead.
/// Call once at start-up, before any thread starts.
pub fn fix_git_config_link() {
    if std::env::var_os("GIT_CONFIG_GLOBAL").is_some() {
        return;
    }
    let Some(home) = dirs::home_dir() else { return };
    let link = home.join(".gitconfig");
    let Ok(meta) = std::fs::symlink_metadata(&link) else { return };
    if !meta.file_type().is_symlink() {
        return;
    }
    let target = std::fs::read_link(&link).ok().map(|t| if t.is_absolute() { t } else { home.join(t) });
    if let Some(t) = target.filter(|t| t.is_file()) {
        // Safe here: called from main before any other thread exists.
        std::env::set_var("GIT_CONFIG_GLOBAL", t);
    }
}

/// The folder holding `.git` (a folder, or a file for worktrees), searching upwards.
pub fn find_git_root(dir: &str) -> Option<std::path::PathBuf> {
    let mut p = std::path::PathBuf::from(dir);
    loop {
        if p.join(".git").exists() {
            return Some(p);
        }
        if !p.pop() {
            return None;
        }
    }
}

/// The branch from `.git/HEAD`, without running Git.
fn head_branch(root: &std::path::Path) -> String {
    let mut git = root.join(".git");
    if git.is_file() {
        // A worktree: ".git" says "gitdir: <path>".
        if let Ok(t) = std::fs::read_to_string(&git) {
            if let Some(d) = t.trim().strip_prefix("gitdir:") {
                git = std::path::PathBuf::from(crate::harness::msys_to_windows(d.trim()));
            }
        }
    }
    match std::fs::read_to_string(git.join("HEAD")) {
        Ok(h) => h
            .trim()
            .strip_prefix("ref: refs/heads/")
            .map(String::from)
            .unwrap_or_else(|| h.trim().chars().take(8).collect()),
        Err(_) => "(unknown branch)".into(),
    }
}

fn git(dir: &str, args: &[&str]) -> Option<String> {
    let mut c = Command::new("git");
    c.args(args).current_dir(dir);
    let o = quiet(&mut c).output().ok()?;
    o.status
        .success()
        .then(|| String::from_utf8_lossy(&o.stdout).to_string())
}

/// Git Bash, which the harness scripts are written for (POSIX sh). Not WSL's bash.
pub fn git_bash() -> Option<String> {
    let mut c = vec![
        "C:\\Program Files\\Git\\bin\\bash.exe".to_string(),
        "C:\\Program Files (x86)\\Git\\bin\\bash.exe".to_string(),
    ];
    if let Some(l) = std::env::var_os("LOCALAPPDATA") {
        c.push(format!("{}\\Programs\\Git\\bin\\bash.exe", l.to_string_lossy()));
    }
    c.into_iter().find(|p| std::path::Path::new(p).is_file())
}

pub fn machine_name() -> String {
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .map(|n| n.to_lowercase())
        .unwrap_or_else(|_| "this computer".into())
}

#[derive(Clone, Debug, Default)]
pub struct FileChange {
    pub path: String,
    pub status: String,
    pub added: Option<u32>,
    pub removed: Option<u32>,
}

#[derive(Clone, Debug, Default)]
pub struct GitState {
    pub is_repo: bool,
    pub branch: String,
    pub files: Vec<FileChange>,
    pub ahead_behind: String,
    /// Set when it is a repository but Git refused to read it.
    pub error: Option<String>,
}

pub fn git_state(dir: &str) -> GitState {
    let inside = git(dir, &["rev-parse", "--is-inside-work-tree"]).map(|s| s.trim() == "true");
    if inside != Some(true) {
        // Git didn't answer, but a .git folder is there: it is a repository; say why it can't
        // be read instead of offering "Initialize Git".
        return match find_git_root(dir) {
            Some(root) => GitState {
                is_repo: true,
                branch: head_branch(&root),
                files: Vec::new(),
                ahead_behind: String::new(),
                error: Some(git_error(dir)),
            },
            None => GitState::default(),
        };
    }
    let branch = git(dir, &["branch", "--show-current"])
        .map(|b| b.trim().to_string())
        .filter(|b| !b.is_empty())
        .unwrap_or_else(|| "(no branch)".into());
    let mut files: Vec<FileChange> = Vec::new();
    if let Some(st) = git(dir, &["status", "--porcelain=v1", "-uall"]) {
        for l in st.lines() {
            if l.len() < 4 {
                continue;
            }
            let code = l[..2].trim().to_string();
            let path = l[3..].trim_matches('"').to_string();
            let path = path.rsplit(" -> ").next().unwrap_or(&path).to_string();
            files.push(FileChange { path, status: code, added: None, removed: None });
        }
    }
    if let Some(ns) = git(dir, &["diff", "HEAD", "--numstat"]).or_else(|| git(dir, &["diff", "--numstat"])) {
        for l in ns.lines() {
            let f: Vec<&str> = l.split('\t').collect();
            if f.len() == 3 {
                if let Some(fc) = files.iter_mut().find(|x| x.path == f[2]) {
                    fc.added = f[0].parse().ok();
                    fc.removed = f[1].parse().ok();
                }
            }
        }
    }
    let ahead_behind = git(dir, &["rev-list", "--left-right", "--count", "@{u}...HEAD"])
        .map(|t| {
            let p: Vec<&str> = t.split_whitespace().collect();
            if p.len() == 2 {
                format!("↓{} ↑{}", p[0], p[1])
            } else {
                String::new()
            }
        })
        .unwrap_or_default();
    GitState { is_repo: true, branch, files, ahead_behind, error: None }
}

/// Git's own message when it refuses to run here (first line).
fn git_error(dir: &str) -> String {
    let mut c = Command::new("git");
    c.args(["status", "--porcelain"]).current_dir(dir);
    match quiet(&mut c).output() {
        Ok(o) => {
            let e = String::from_utf8_lossy(&o.stderr);
            e.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("Git could not read this repository.").trim().to_string()
        }
        Err(e) => format!("Git could not be started: {e}"),
    }
}

/// The unified diff of one file against HEAD (new files are shown in full).
pub fn file_diff(dir: &str, file: &FileChange) -> String {
    if file.status == "??" {
        let p = std::path::Path::new(dir).join(&file.path);
        return std::fs::read_to_string(p)
            .map(|t| {
                let mut s = format!("+++ {}\n", file.path);
                for l in t.lines().take(2000) {
                    s.push('+');
                    s.push_str(l);
                    s.push('\n');
                }
                s
            })
            .unwrap_or_else(|_| "(binary or unreadable file)".into());
    }
    git(dir, &["diff", "HEAD", "--", &file.path])
        .or_else(|| git(dir, &["diff", "--", &file.path]))
        .unwrap_or_default()
}

pub fn git_init(dir: &str) -> Result<(), String> {
    git(dir, &["init"]).map(|_| ()).ok_or_else(|| "git init failed".into())
}

pub fn open_in_vscode(dir: &str) -> Result<(), String> {
    let mut c = Command::new("cmd");
    c.args(["/D", "/C", "code", dir]);
    quiet(&mut c).spawn().map(|_| ()).map_err(|e| e.to_string())
}

pub fn open_folder(dir: &str) {
    let _ = Command::new(if cfg!(windows) { "explorer" } else { "xdg-open" })
        .arg(dir)
        .spawn();
}

pub enum TermEvent {
    Line(String),
    Exit(Option<i32>),
}

pub struct TermRun {
    pub rx: Receiver<TermEvent>,
    pub pid: u32,
}

/// Runs one command line in the project folder and streams its output (not a full
/// terminal emulator: no colours or interactive programs).
pub fn run_command(
    shell: &str,
    dir: &str,
    line: &str,
    repaint: impl Fn() + Send + Sync + 'static,
) -> Result<TermRun, String> {
    let mut c = match shell {
        s if s.to_lowercase().ends_with("bash.exe") => {
            let mut c = Command::new(s);
            c.args(["-lc", line]);
            c
        }
        "cmd" => {
            let mut c = Command::new("cmd");
            c.args(["/D", "/C", line]);
            c
        }
        "bash" => {
            let mut c = Command::new("bash");
            c.args(["-lc", line]);
            c
        }
        other => {
            let mut c = Command::new(other);
            c.args(["-NoLogo", "-NoProfile", "-Command", line]);
            c
        }
    };
    if std::path::Path::new(dir).is_dir() {
        c.current_dir(dir);
    }
    quiet(&mut c).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = c.spawn().map_err(|e| format!("Could not start {shell}: {e}"))?;
    let pid = child.id();
    let (tx, rx) = channel();
    let repaint = std::sync::Arc::new(repaint);
    if let Some(err) = child.stderr.take() {
        let tx = tx.clone();
        let r = repaint.clone();
        std::thread::spawn(move || {
            for l in BufReader::new(err).lines().map_while(Result::ok) {
                let _ = tx.send(TermEvent::Line(l));
                r();
            }
        });
    }
    let out = child.stdout.take();
    std::thread::spawn(move || {
        if let Some(out) = out {
            for l in BufReader::new(out).lines().map_while(Result::ok) {
                let _ = tx.send(TermEvent::Line(l));
                repaint();
            }
        }
        let code = child.wait().ok().and_then(|s| s.code());
        let _ = tx.send(TermEvent::Exit(code));
        repaint();
    });
    Ok(TermRun { rx, pid })
}

/// Files in a project for the `@` picker (skips build output and dependencies).
pub fn list_files(dir: &str, limit: usize) -> Vec<String> {
    let mut out = Vec::new();
    let root = std::path::PathBuf::from(dir);
    let mut stack = vec![root.clone()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') && name != ".apsolut-agents" {
                continue;
            }
            if matches!(name.as_str(), "node_modules" | "target" | "dist" | "build" | "vendor" | "__pycache__") {
                continue;
            }
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if let Ok(rel) = p.strip_prefix(&root) {
                out.push(rel.to_string_lossy().replace('\\', "/"));
                if out.len() >= limit {
                    return out;
                }
            }
        }
    }
    out.sort();
    out
}
