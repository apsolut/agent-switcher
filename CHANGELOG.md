# Agent Switchyard — changes

Called "Agent Desk" before 0.9.0.

Versions follow `major.minor.patch`. Before 1.0 the middle number goes up with each round of
new features, the last one for fixes only. The number lives in one place (Cargo.toml) and the
app, the .exe's file details and this list all read it.

## 0.12.0 — 2026-12-04
- Carbon is the default theme for new installs (a theme you already picked stays).
- A welcome screen on first start: which agents were found, Add a project folder, and
  apsolut-agents. It goes away once a project is added, or with Start chatting.
- **Get apsolut-agents**: downloads apsolut-agents 0.14.0 (the version the board understands)
  with git, in a terminal tab, into Agent Switchyard's own folder, so **Set up here** works in
  every project. **Update apsolut-agents** fetches the newest version later. On the welcome
  screen, every board without the harness, and Settings → Harness board.
- Folders on screen are written as %LOCALAPPDATA%\… so pictures don't show your user name.
- README opens like apsolut-agents: badges, the agents it works with, a one-line promise,
  a caution, status, pictures (Carbon chat, welcome, agents), what you get and a quickstart.

## 0.11.1 — 2026-12-04
- Ready to publish: the full licence texts of every library (and of the built-in Hack font)
  are now in the program, under Settings → About → Credits and licences → Licence texts,
  generated with `cargo about` for both the local and the GitHub build.
- The licence names the author: Aleksandar Perisic (apsolut).

## 0.11.0 — 2026-12-04
- README opens with pictures of the app (a chat in Carbon and Light, and the agents page),
  kept in `docs/screenshots/`, plus a Download section.
- A GitHub release job (`.github/workflows/release.yml`): pushing a version tag (`v0.11.0`)
  asks GitHub's Windows machine to test and build `agent-switchyard.exe` and put it, a .zip
  and their checksums in a draft release. Not run on GitHub yet; its packaging step was tried
  here, and it builds with MSVC, which hasn't been tested locally.
- Screenshots made with `--screenshot` show "my-computer" instead of this computer's name.

## 0.10.0 — 2026-12-04
- Four more agents, found automatically: Command Code, Antigravity (agy), Gemini CLI and
  Mistral Vibe, each with its version in Settings → Providers and in the model picker once
  installed.
- They chat through the Agent Client Protocol: live replies, tool steps, approval prompts,
  access levels mapped to each agent's own modes, and follow-ups that remember the chat.
  Tested with Command Code (approve, decline, follow-up, full access) and agy (connects; its
  account asked for verification). Gemini CLI and Mistral Vibe aren't installed here, so only
  their detection is tested.
- Version checks run side by side and give up after 15 seconds, so one slow tool can't hold
  up the rest.

## 0.9.0 — 2026-12-04
- New name: **Agent Switchyard** (window, program file, Start menu, install folder, readme,
  notice and credits).
- Your chats, settings and pasted pictures are copied to the new name's data folder on first
  start; the old folder stays as a backup.
- Settings → About offers to remove a copy still installed under the old name.

## 0.8.3 — 2026-12-04
- Settings → About shows the folder the app was built from, with an Open folder button.

## 0.8.2 — 2026-12-04
- README "What goes online": which files a repository needs and which must never go up.
- .gitignore also blocks programs, debug symbols, logs, dumps, saved data and secret files.

## 0.8.1 — 2026-12-04
- README explains where the code, the built program, the installed copy and your data live.

## 0.8.0 — 2026-12-04
- Preparing to publish: LICENSE (MIT), NOTICE.md crediting T3 Code with its MIT notice and an
  "unofficial" statement, THIRD-PARTY-LICENSES.md, README.md and .gitignore. Still to do before
  going public: a new name, and an own default theme and wording (T3 Code's look isn't covered
  by its licence).
- Settings → About shows the credits and licences.
- Personal folder paths removed from the code; the MinGW folder comes from a setting or a
  standard place (.cargo/config.toml.example shows how).
- Provider and app icons are neutral shapes instead of logo look-alikes.

## 0.7.0 — 2026-12-04
- Board explains itself: what each tool does, a note under every section, status meanings on hover.
- Start a night: pick the agent, then Run here (its own terminal tab) or Copy command.
- Set up apsolut-agents in any project from Settings → Harness board, using your local copy.
- Boards made with a newer harness version ask before they're read ("Read it anyway").
- Help page: fonts, icons and a styled prompt for PowerShell and Git Bash; Terminal font setting.

## 0.6.0 — 2026-12-04
- Three themes from apsolut-skills: Ghibli, Paper and Carbon (fonts used when installed).

## 0.5.0 — 2026-12-04
- Privacy page; the agents' own usage reporting is switched off by default.
- The clickable-link library removed: the app itself contains no networking code.

## 0.4.0 — 2026-11-20
- Live replies, word by word, for Claude and Codex.
- Approval prompts in Supervised mode (Allow / Allow for this chat / Decline).
- A real terminal with tabs, colours and interactive programs.
- Install to the Start menu with its own icon; Instructions for every chat and per project.

## 0.3.0 — 2026-11-20
- Prompts panel (what you sent, to which model) before Changes; a full queue: edit in place,
  send now, move up and down.
- Shift+Enter for a new line; lists continue as you type; "-" then Tab starts a list.
- Every project shows in the sidebar; Git works with a linked .gitconfig.

## 0.2.0 — 2026-11-19
- Paste text, pictures and copied files; drag and drop; formatting while typing.
- Claude Fable 5.2 and Sonnet 5.5, plus a box for any model name.
- Board guide and buttons for the harness scripts.

## 0.1.0 — 2026-11-19
- First version: projects and chats, Codex and Claude Code, model and access pickers,
  changes and terminal panels, settings, and the read-only harness board.
