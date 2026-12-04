# Notice and credits

## T3 Code

Agent Switchyard is an **unofficial** project. It is **not affiliated with, endorsed by, or maintained by T3 Tools, Inc.** "T3 Code" and "T3" are trademarks of T3 Tools, Inc.; Agent Switchyard does not use their name, wordmark, logos or icons as its own.

Agent Switchyard was made by studying T3 Code (https://github.com/pingdotgg/t3code), a desktop app for running coding agents. No T3 Code source file is included: Agent Switchyard is written from scratch in Rust. What it does take from T3 Code:

- **Interaction design and layout:** the sidebar of projects and chats with a "Settled" shelf, the start screen with a centred message box, the model and access pickers, the three panel toggles, the project details card. The "Light" theme's colours were measured from T3 Code's window (it was the default before 0.12.0; the default is now Carbon, from the author's own designs).
- **Interface wording**, some of it word for word: the start-screen question and its placeholder, the names and descriptions of the four access levels (Supervised, Auto-accept edits, Auto, Full access), and several settings labels and descriptions.
- **Rules and defaults** read from T3 Code's application files: how each access level maps to Codex and Claude settings, the default models, auto-settle after 3 days (1–90), sorting by last update, Enter to send.

Because of that, and because its licence asks for it, T3 Code's MIT licence is reproduced here:

```
MIT License

Copyright (c) 2026 T3 Tools Inc.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

T3 Code's trademark policy (TRADEMARK.md in its repository) says the MIT licence covers only its source code, not its name, logos, icons or visual trade dress, and asks derivative projects to use their own branding and say clearly that they are unofficial.

## Other credits

- **Claude Code** (Anthropic) and **Codex** (OpenAI) are separate programs that Agent Switchyard starts on your computer under your own sign-in. Their names belong to their owners; Agent Switchyard is not affiliated with either. The Codex app-server protocol was read from the schema that `codex app-server generate-ts` prints; no Codex code is included.
- **Command Code**, **Antigravity** (Google), **Gemini CLI** (Google) and **Mistral Vibe** (Mistral AI) are likewise separate programs, started under your own sign-in and reached through the open Agent Client Protocol. Their names belong to their owners; Agent Switchyard is not affiliated with any of them and includes none of their code.
- **apsolut-agents** and the **Ghibli, Paper and Carbon** themes come from the author's own projects (apsolut-agents and apsolut-skills).
- The Rust libraries Agent Switchyard is built from are listed, with their licences, in [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).

This notice describes where things came from; it isn't legal advice.
