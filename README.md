# Agent Switchyard

[![Release build](https://github.com/apsolut/agent-switcher/actions/workflows/release.yml/badge.svg)](https://github.com/apsolut/agent-switcher/actions/workflows/release.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Windows 10 and 11](https://img.shields.io/badge/Windows-10%20%7C%2011-informational)

**Works with:** Claude Code · Codex · Command Code · Antigravity (`agy`) · Gemini CLI · Mistral Vibe

**All your coding agents in one window: pick the agent per chat, approve what it does, queue what's next.**

Agent Switchyard is a small native Windows program (Rust, egui) that starts the coding agents
already on your computer, under your own sign-in, one project at a time. It shows their replies
live, asks you before they act, and keeps a terminal beside them. No server, no account, no
telemetry of its own.

> [!CAUTION]
> Agents can run commands and change files. Start in **Supervised** (asks first) until you
> trust an agent with a project; **Full access** lets it act without asking.

> **Unofficial.** Agent Switchyard is an independent project inspired by
> [T3 Code](https://github.com/pingdotgg/t3code). It is not affiliated with, endorsed by or
> maintained by T3 Tools, Inc. Its design and some of its interface wording come from T3 Code,
> which is MIT-licensed; see [NOTICE.md](NOTICE.md) for exactly what, and T3 Code's licence.

**Status: early.** Used daily by its author on Windows 11. Chat is tested with Claude Code,
Codex and Command Code; agy connects; Gemini CLI and Mistral Vibe are found but chatting with
them hasn't been tested yet. Expect rough edges, and please say so in an issue.

![A chat in Agent Switchyard (Carbon theme): the agent's steps, its answer, and two queued prompts](docs/screenshots/chat-carbon.png)

| First start | Agents it finds |
| --- | --- |
| ![The welcome screen: your agents, add a project, get apsolut-agents](docs/screenshots/welcome.png) | ![Settings → Providers listing Codex, Claude, Command Code, Antigravity, Gemini CLI and Mistral Vibe](docs/screenshots/providers.png) |

## What you get

- **One window, six agents.** Choose the agent and model per chat; follow-ups remember the conversation.
- **You stay in charge.** Four access levels, from Supervised (asks before every command and edit) to Full access, and Allow / Allow for this chat / Decline when an agent asks.
- **A prompt queue.** Line up the next prompts while the agent works; edit, reorder or send one now.
- **Rich input.** Paste text, pictures and files; drag and drop; Shift+Enter for a new line.
- **A real terminal** with tabs (PowerShell, Git Bash, cmd), and a changes panel per project.
- **apsolut-agents boards.** Write task cards in the evening, review verified branches in the morning: a read-only board for projects that use [apsolut-agents](https://github.com/apsolut/apsolut-agents), which the app can download and set up for you.
- **Themes:** Carbon (the default), Paper, Ghibli, Light, Dark.

## Quickstart

1. Install at least one agent and sign in to it, following its own instructions (Claude Code, Codex, Command Code, agy, Gemini CLI or Mistral Vibe).
2. Download `agent-switchyard-<version>-windows-x64.exe` from [Releases](../../releases) and run it.
3. The welcome screen shows which agents it found. Press **Add a project folder**.
4. Ask something. Optional: press **Get apsolut-agents**, then **Set up here** on a project's board.

## Download

Get `agent-switchyard-<version>-windows-x64.exe` (or the .zip) from the
[Releases](../../releases) page. It's one program with nothing to set up: run it, and
Settings → About → Install adds it to the Start menu if you want.

- Windows 10 or 11, 64-bit, with at least one agent installed and signed in.
- The program isn't code-signed yet, so Windows SmartScreen may say it doesn't recognise it:
  choose **More info**, then **Run anyway**. `SHA256SUMS.txt` beside it lists each file's
  checksum (`Get-FileHash <file>` in PowerShell shows yours).

## Privacy

Agent Switchyard contains no networking code and sends nothing anywhere. The agents it starts
talk to their own services under your own sign-in. By default Agent Switchyard asks Claude Code
and Codex to turn off their usage reporting; for the other agents no such switch has been
checked, so their own settings apply. See Settings → Privacy.

**Get apsolut-agents** runs `git clone` of the public apsolut-agents repository (the version the
board understands) in a terminal tab you can watch, into
`%LOCALAPPDATA%\Programs\AgentSwitchyard\apsolut-agents`. git does the downloading, and only
when you press it; **Update apsolut-agents** fetches its newest version the same way.

## Where things are

| What | Where |
| --- | --- |
| All source code | `src/` (Rust; `main.rs` starts the app, `app.rs` holds its state, one file per part: `chat.rs`, `welcome.rs`, `board.rs`, `term.rs`, `settings.rs`, `agent.rs`...) |
| Build settings and libraries | `Cargo.toml` (name, version, dependencies), `build.rs` (puts the icon and version into the .exe) |
| The built program | `target/release/agent-switchyard.exe` after a build (not kept in git) |
| The installed copy | `%LOCALAPPDATA%\Programs\AgentSwitchyard\AgentSwitchyard.exe`, plus a Start-menu shortcut |
| The downloaded apsolut-agents | `%LOCALAPPDATA%\Programs\AgentSwitchyard\apsolut-agents` (after Get apsolut-agents) |
| Your chats, projects and settings | `%APPDATA%\agent-switchyard\state.json` (never in this folder) |

You build from this folder (the one with `Cargo.toml`); everything the app is made of is in it.

## What goes online

Everything needed to rebuild and keep working on Agent Switchyard, and nothing else.

**In the repository**

| File | Why |
| --- | --- |
| `src/` | All the code. |
| `Cargo.toml`, `Cargo.lock` | The name, version and libraries, pinned to the exact versions that built this release. |
| `build.rs` | Puts the icon and version into the .exe. |
| `.cargo/config.toml.example` | How to point a GNU build at MinGW (fill in your own folder). |
| `.github/workflows/release.yml` | Lets GitHub build and release the .exe (see "Making a release"). |
| `docs/screenshots/` | The pictures at the top of this page (made with `--screenshot`, sample data only). |
| `about.toml`, `about.hbs.md`, `resources/licenses.md` | The libraries' full licence texts, built into the program, and how `cargo about` makes them. |
| `README.md`, `CHANGELOG.md` | How to build, what changed. |
| `LICENSE`, `NOTICE.md`, `THIRD-PARTY-LICENSES.md` | The licence and the credits; they must travel with the code. |
| `.gitignore` | Keeps everything below out. |

**Never in the repository** (`.gitignore` already blocks these)

- **Build output:** `target/`, any `.exe`, `.pdb` or `.dll`. Anyone can rebuild them; releases go on GitHub's Releases page instead.
- **Your machine's settings:** `.cargo/config.toml` (it holds your own folder paths).
- **Your data:** chats, projects and settings live in `%APPDATA%\agent-switchyard\state.json`, outside this folder. Never copy it in: chats can contain code, paths and anything you pasted.
- **Logs and dumps:** `*.log`, `*.dmp`. Agent Switchyard writes no log files itself.
- **Secrets:** `.env` files, keys and certificates (`*.pem`, `*.key`, `*.pfx`), tokens. Agent Switchyard stores no passwords or API keys: each agent keeps its own sign-in in your user profile.
- **Working notes from the rebuild:** `shots/` (screenshots, one of T3 Code), `research/` (probes and downloaded files), `MECHANICS.md`, `mechanics.json`.

Before the first push, run `git status` and read the list; if something unexpected shows up, add it to `.gitignore` first. Once a secret is pushed, treat it as leaked and change it, even if you delete the file afterwards.

## Build

You need Rust (https://rustup.rs) and at least one of the agents installed and signed in.

**MSVC toolchain** (what GitHub's release job uses):

```
cargo build --release
```

**GNU toolchain:** install MinGW-w64 (for example WinLibs), copy
`.cargo/config.toml.example` to `.cargo/config.toml` and fill in its bin folder. For the icon,
set `AGENT_SWITCHYARD_MINGW_BIN` to the same folder if it isn't in
`%LOCALAPPDATA%\Programs\winlibs-mingw\mingw64\bin`.

The program is `target/release/agent-switchyard.exe`. Settings → About → Install adds it to the Start
menu (or run it with `--install`).

## Making a release

GitHub builds the program for you; no .exe is ever committed. Release the .exe GitHub builds,
not one built on your computer: a local build carries the folder it was built in (Settings →
About shows it), which includes your Windows user name.

1. Raise `version` in `Cargo.toml` and add a section for it at the top of `CHANGELOG.md`.
2. Commit and push.
3. Tag that version and push the tag:
   ```
   git tag -s v0.12.0 -m "Agent Switchyard 0.12.0"
   git push origin v0.12.0
   ```
4. On GitHub's Actions tab the **Release** job tests and builds the program on a Windows
   machine (a few minutes), then makes a **draft** release with the .exe, a .zip (program plus
   readme and licences) and `SHA256SUMS.txt`, with that version's CHANGELOG section as notes.
5. Open Releases, read the draft, press **Publish**.

The job stops if the tag and `Cargo.toml` disagree. Actions → Release → **Run workflow** builds
the same files without releasing (download them from the run's Artifacts).

New pictures for this page (built-in sample data, never your chats), run from an empty folder:
`agent-switchyard.exe --screenshot docs/screenshots/chat-carbon.png --view thread`, and
`--view welcome` or `--view providers` for the others (`--theme light` for the Light theme).

## Licence

MIT — see [LICENSE](LICENSE). Credits: [NOTICE.md](NOTICE.md). Libraries:
[THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).
