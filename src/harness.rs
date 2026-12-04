//! A read-only view of an apsolut-agents workspace (`.apsolut-agents/`), following the
//! parsing rules of the harness's own scripts: it never writes a protocol file.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The newest protocol release this board understands (the version this reader was written against).
pub const PROTOCOL_PIN: &str = "0.14.0";

#[derive(Clone, Debug, Default)]
pub struct Card {
    pub id: String,
    pub status: String,
    pub owner: String,
    pub title: String,
    pub risk: String,
    pub verified: String,
    pub after: String,
    pub needs: String,
    pub branch: String,
    pub updated: String,
    pub claimed: bool,
    pub path: PathBuf,
}

#[derive(Clone, Debug, Default)]
pub struct Lane {
    pub agent: String,
    pub running: bool,
    pub last_tick: String,
    pub ended: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct TrailRow {
    pub ts: String,
    pub lane: String,
    pub phase: String,
    pub decision: String,
    pub result: String,
}

#[derive(Clone, Debug, Default)]
pub struct Board {
    pub root: PathBuf,
    pub version: String,
    pub version_too_new: bool,
    pub cards: Vec<Card>,
    pub lanes: Vec<Lane>,
    pub trail: Vec<TrailRow>,
    pub andon: Option<String>,
    pub night: Option<String>,
    pub spend_today: Option<String>,
    pub goal: Option<String>,
    /// Agents the night can run, from the `cmd_<agent>:` lines in HEARTBEAT.md.
    pub agents: Vec<String>,
}

impl Board {
    pub fn waiting_on_you(&self) -> Vec<&Card> {
        self.cards
            .iter()
            .filter(|c| {
                matches!(c.status.as_str(), "review" | "need-feedback" | "hold" | "blocked")
                    || c.needs.contains("human")
            })
            .collect()
    }
}

/// The workspace folder for a project, following `.primary` like the scripts do (R-M1-4).
pub fn workspace_for(project_path: &str) -> Option<PathBuf> {
    let ws = Path::new(project_path).join(".apsolut-agents");
    if !ws.is_dir() {
        return None;
    }
    let primary = ws.join(".primary");
    if let Ok(t) = std::fs::read_to_string(&primary) {
        let t = t.trim_end_matches(['\r', '\n']).trim();
        if !t.is_empty() {
            let p = PathBuf::from(msys_to_windows(t));
            let p = if p.ends_with(".apsolut-agents") { p } else { p.join(".apsolut-agents") };
            if p.is_dir() {
                return Some(p);
            }
        }
    }
    Some(ws)
}

/// A local clone of apsolut-agents (has install.sh and template/): the given path, or the
/// usual places, or near the projects already added (people keep their code together).
/// Installing from it needs no internet.
pub fn find_clone(setting: &str, projects: &[crate::model::Project]) -> Option<PathBuf> {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<HashMap<String, Option<PathBuf>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let key = format!("{setting}|{}", projects.iter().map(|p| p.path.as_str()).collect::<Vec<_>>().join("|"));
    if let Some(hit) = cache.lock().unwrap().get(&key) {
        return hit.clone();
    }
    let is_clone = |p: &Path| p.join("install.sh").is_file() && p.join("template").is_dir();
    let found = if !setting.trim().is_empty() {
        Some(PathBuf::from(setting.trim())).filter(|p| is_clone(p))
    } else {
        // Common places people keep code, searched a few folders deep for "apsolut-agents".
        let mut roots: Vec<PathBuf> = Vec::new();
        if let Some(h) = dirs::home_dir() {
            for sub in ["", "src", "code", "git", "dev", "projects", "repos", "source\\repos", "Documents\\GitHub"] {
                roots.push(if sub.is_empty() { h.clone() } else { h.join(sub) });
            }
        }
        for r in ["C:\\src", "C:\\code", "C:\\git", "C:\\dev", "C:\\projects", "C:\\repos"] {
            roots.push(PathBuf::from(r));
        }
        // Each added project folder and the two folders above it (…\code\owner\project),
        // never a drive's root.
        for pr in projects {
            for up in Path::new(&pr.path).ancestors().take(3) {
                if up.parent().is_some() && !roots.iter().any(|r| r == up) {
                    roots.push(up.to_path_buf());
                }
            }
        }
        fn walk(dir: &Path, depth: u32, is_clone: &dyn Fn(&Path) -> bool) -> Option<PathBuf> {
            let rd = std::fs::read_dir(dir).ok()?;
            let mut subdirs = Vec::new();
            for e in rd.flatten() {
                let p = e.path();
                if !p.is_dir() {
                    continue;
                }
                let name = e.file_name().to_string_lossy().to_lowercase();
                if name == "apsolut-agents" && is_clone(&p) {
                    return Some(p);
                }
                if depth > 0 && !name.starts_with('.') && name != "node_modules" && name != "target" {
                    subdirs.push(p);
                }
            }
            subdirs.into_iter().find_map(|d| walk(&d, depth - 1, is_clone))
        }
        roots.iter().filter(|r| r.is_dir()).find_map(|r| walk(r, 2, &is_clone))
    };
    cache.lock().unwrap().insert(key, found.clone());
    found
}

/// A Windows path written the way Git Bash accepts it, quoted: 'C:/a b/c'.
pub fn bash_path(p: &Path) -> String {
    format!("'{}'", p.to_string_lossy().replace('\\', "/").replace('\'', "'\\''"))
}

/// `/c/sites/x` (Git Bash) -> `C:/sites/x`.
pub fn msys_to_windows(p: &str) -> String {
    let b = p.as_bytes();
    if cfg!(windows) && b.len() >= 3 && b[0] == b'/' && b[2] == b'/' && b[1].is_ascii_alphabetic() {
        format!("{}:{}", (b[1] as char).to_ascii_uppercase(), &p[2..])
    } else {
        p.to_string()
    }
}

/// HEARTBEAT.md / GOAL.md rule: first line matching `^key:` wins; leading whitespace after
/// the colon is dropped; a trailing carriage return is dropped; nothing else is.
pub fn config_value(text: &str, key: &str) -> Option<String> {
    let prefix = format!("{key}:");
    text.split('\n').find(|l| l.starts_with(&prefix)).map(|l| {
        let v = &l[prefix.len()..];
        let v = v.trim_start_matches([' ', '\t']);
        v.strip_suffix('\r').unwrap_or(v).to_string()
    })
}

/// Card frontmatter rule: only between the first two `---` lines; the key must start the
/// line; first match wins; everything from the first `#` (with the whitespace before it)
/// to the end of the line is dropped; a trailing carriage return is dropped.
pub fn frontmatter(text: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let mut fences = 0;
    for raw in text.split('\n') {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        if line == "---" {
            fences += 1;
            if fences == 2 {
                break;
            }
            continue;
        }
        if fences != 1 {
            continue;
        }
        let Some(colon) = line.find(':') else { continue };
        let key = &line[..colon];
        if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
            continue;
        }
        if map.contains_key(key) {
            continue;
        }
        let mut v = &line[colon + 1..];
        if let Some(h) = v.find('#') {
            v = v[..h].trim_end_matches([' ', '\t']);
        }
        let v = v.trim_start_matches([' ', '\t']);
        map.insert(key.to_string(), v.to_string());
    }
    map
}

fn read(p: &Path) -> Option<String> {
    std::fs::read_to_string(p).ok()
}

pub fn load(ws: &Path) -> Board {
    let mut b = Board {
        root: ws.to_path_buf(),
        ..Default::default()
    };
    b.version = read(&ws.join("VERSION")).map(|v| v.trim().to_string()).unwrap_or_default();
    b.version_too_new = version_newer(&b.version, PROTOCOL_PIN);
    b.andon = read(&ws.join("ANDON")).map(|t| {
        let t = t.trim();
        if t.is_empty() { "raised".to_string() } else { t.lines().next().unwrap_or("").to_string() }
    });
    b.night = read(&ws.join("runs").join(".night-current"))
        .map(|t| t.split_whitespace().next().unwrap_or("").to_string())
        .filter(|t| !t.is_empty());
    b.goal = read(&ws.join("GOAL.md")).and_then(|t| config_value(&t, "goal"));
    // Same rule as the scripts: the key starts the line.
    if let Some(hb) = read(&ws.join("HEARTBEAT.md")) {
        for line in hb.split('\n') {
            if let Some(rest) = line.strip_prefix("cmd_") {
                if let Some(colon) = rest.find(':') {
                    let name = &rest[..colon];
                    if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') && !b.agents.iter().any(|a| a == name) {
                        b.agents.push(name.to_string());
                    }
                }
            }
        }
    }

    // Cards: the file name is the id; _TEMPLATE.md is not a card.
    let claims = ws.join("claims");
    if let Ok(rd) = std::fs::read_dir(ws.join("work")) {
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if !name.ends_with(".md") || name == "_TEMPLATE.md" {
                continue;
            }
            let id = name.trim_end_matches(".md").to_string();
            let fm = read(&p).map(|t| frontmatter(&t)).unwrap_or_default();
            let g = |k: &str| fm.get(k).cloned().unwrap_or_default();
            b.cards.push(Card {
                claimed: claims.join(&id).join("pid").is_file(),
                id,
                status: g("status"),
                owner: g("owner"),
                title: g("title"),
                risk: g("risk"),
                verified: g("verified"),
                after: g("after"),
                needs: g("needs"),
                branch: g("branch"),
                updated: g("updated"),
                path: p,
            });
        }
    }
    b.cards.sort_by(|a, c| natural_key(&a.id).cmp(&natural_key(&c.id)));

    // Lanes: claim markers, lane-end files and the TICK lines in agent-log.md.
    let mut lanes: BTreeMap<String, Lane> = BTreeMap::new();
    if let Ok(rd) = std::fs::read_dir(&claims) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if let Some(agent) = n.strip_prefix(".lane-") {
                let l = lanes.entry(agent.to_string()).or_default();
                l.agent = agent.to_string();
                l.running = e.path().join("pid").is_file();
            }
        }
    }
    if let Some(log) = read(&ws.join("agent-log.md")) {
        for line in log.lines() {
            if let Some(rest) = line.strip_prefix("TICK: ") {
                let agent = rest.split_whitespace().next().unwrap_or("").to_string();
                if agent.is_empty() {
                    continue;
                }
                let l = lanes.entry(agent.clone()).or_default();
                l.agent = agent.clone();
                l.last_tick = rest[agent.len()..].trim().to_string();
            }
        }
    }
    if let Some(night) = &b.night {
        for l in lanes.values_mut() {
            let f = ws.join("runs").join(format!(".lane-end-{night}-{}", l.agent));
            l.ended = read(&f).map(|t| t.trim().to_string());
        }
        b.spend_today = read(&ws.join("runs").join(format!(".spend-{night}")))
            .map(|t| t.trim().to_string());
    }
    b.lanes = lanes.into_values().collect();

    // Trail: the newest runs/trail-<date>.tsv, last rows.
    if let Ok(rd) = std::fs::read_dir(ws.join("runs")) {
        let mut trails: Vec<PathBuf> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                let n = p.file_name().unwrap_or_default().to_string_lossy().to_string();
                n.starts_with("trail-") && n.ends_with(".tsv")
            })
            .collect();
        trails.sort();
        if let Some(last) = trails.last() {
            if let Some(t) = read(last) {
                let rows: Vec<TrailRow> = t
                    .lines()
                    .skip(1)
                    .filter_map(|l| {
                        let f: Vec<&str> = l.split('\t').collect();
                        (f.len() >= 4).then(|| TrailRow {
                            ts: f[0].to_string(),
                            lane: f[1].to_string(),
                            phase: f[2].to_string(),
                            decision: f[3].to_string(),
                            result: f.get(6).unwrap_or(&"").to_string(),
                        })
                    })
                    .collect();
                let n = rows.len();
                b.trail = rows.into_iter().skip(n.saturating_sub(40)).collect();
            }
        }
    }
    b
}

fn natural_key(id: &str) -> (String, u64) {
    let digits: String = id.chars().rev().take_while(|c| c.is_ascii_digit()).collect();
    let n: u64 = digits.chars().rev().collect::<String>().parse().unwrap_or(0);
    (id.trim_end_matches(|c: char| c.is_ascii_digit()).to_string(), n)
}

fn version_newer(v: &str, pin: &str) -> bool {
    let parse = |s: &str| -> Vec<u64> { s.split('.').map(|x| x.parse().unwrap_or(0)).collect() };
    !v.is_empty() && parse(v) > parse(pin)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clone_found_near_an_added_project() {
        let root = std::env::temp_dir().join(format!("ad-clone-test-{}", std::process::id()));
        let clone = root.join("git").join("owner").join("apsolut-agents");
        std::fs::create_dir_all(clone.join("template")).unwrap();
        std::fs::write(clone.join("install.sh"), "").unwrap();
        let pr = crate::model::Project {
            id: 1,
            name: "p".into(),
            path: root.display().to_string(),
            created: 0,
            updated: 0,
            pinned: false,
            scripts: vec![],
            instructions: String::new(),
        };
        let found = find_clone("", &[pr]);
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(found, Some(clone));
    }
    #[test]
    fn frontmatter_follows_the_scripts() {
        let t = "---\r\nid: T-01   # comment\r\nstatus: review\r\nstatus: done\r\n  owner: x\r\n---\r\nstatus: late\n";
        let m = frontmatter(t);
        assert_eq!(m["id"], "T-01");
        assert_eq!(m["status"], "review");
        assert!(!m.contains_key("owner"));
    }
    #[test]
    fn config_keeps_hash() {
        assert_eq!(config_value("a: 1 # x\r\na: 2", "a").unwrap(), "1 # x");
    }
}
