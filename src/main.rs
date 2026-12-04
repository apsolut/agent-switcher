#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Agent Switchyard: a desktop workspace for coding agents (Codex, Claude Code and agents that
//! speak the Agent Client Protocol), with projects,
//! threads, a changes panel, a terminal drawer and a read-only board for the apsolut-agents
//! harness.

mod agent;
mod app;
mod appicon;
mod install;
mod term;
mod board;
mod chat;
mod harness;
mod icons;
mod model;
mod panels;
mod rich;
mod settings;
mod theme;
mod tools;
mod ui;
mod welcome;

use eframe::egui;

fn main() -> eframe::Result {
    tools::fix_git_config_link();
    let args: Vec<String> = std::env::args().collect();
    let shot = args
        .iter()
        .position(|a| a == "--screenshot")
        .and_then(|i| args.get(i + 1).cloned());
    // `--install [--desktop]`: copy this program into place and add the shortcuts, then exit.
    if args.iter().any(|a| a == "--install") {
        match install::install(args.iter().any(|a| a == "--desktop")) {
            Ok(s) => println!("{s}"),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        return Ok(());
    }

    // `--term-check <shell>`: starts a terminal, types a command and prints the screen.
    if let Some(i) = args.iter().position(|a| a == "--term-check") {
        let shell = args.get(i + 1).cloned().unwrap_or_else(|| "pwsh".into());
        let cwd = std::env::current_dir().map(|d| d.to_string_lossy().to_string()).unwrap_or_default();
        match term::Term::spawn(&shell, &cwd, shell.clone(), || {}) {
            Ok(mut t) => {
                std::thread::sleep(std::time::Duration::from_secs(4));
                let line = args.get(i + 2).cloned().unwrap_or_else(|| if shell == "pwsh" || shell == "powershell" { "Write-Host terminal-check-ok -ForegroundColor Cyan".into() } else { "echo terminal-check-ok".into() });
                t.run_line(&line);
                std::thread::sleep(std::time::Duration::from_secs(args.get(i + 3).and_then(|s| s.parse().ok()).unwrap_or(0)));
                std::thread::sleep(std::time::Duration::from_secs(3));
                println!("ended: {} bytes: {}", t.exited.load(std::sync::atomic::Ordering::SeqCst), t.bytes_read.load(std::sync::atomic::Ordering::SeqCst));
                println!("----\n{}\n----", t.screen_text());
                println!("colours: {}", t.debug_colors());
                t.kill();
            }
            Err(e) => eprintln!("{e}"),
        }
        return Ok(());
    }
    // `--agent-check <claude|codex|commandcode|agy|gemini|vibe> <supervised|edits|full> <cwd>
    // <prompt> [--deny] [--session <id>]`: runs one turn without the window, prints its events
    // and answers approvals with Allow (or Decline with --deny). A diagnostic for this build.
    if let Some(i) = args.iter().position(|a| a == "--agent-check") {
        let get = |n: usize| args.get(i + n).cloned().unwrap_or_default();
        let provider = match get(1).as_str() {
            "claude" => model::Provider::Claude,
            "commandcode" => model::Provider::CommandCode,
            "agy" => model::Provider::Antigravity,
            "gemini" => model::Provider::Gemini,
            "vibe" | "mistral" => model::Provider::Mistral,
            _ => model::Provider::Codex,
        };
        let mode = match get(2).as_str() {
            "full" => model::RuntimeMode::FullAccess,
            "edits" => model::RuntimeMode::AutoAcceptEdits,
            _ => model::RuntimeMode::Supervised,
        };
        let deny = args.iter().any(|a| a == "--deny");
        let session = args.iter().position(|a| a == "--session").and_then(|j| args.get(j + 1).cloned());
        let req = agent::TurnRequest {
            provider,
            command: provider.default_command().into(),
            model: match provider {
                model::Provider::Claude => "claude-haiku-5-5".into(),
                model::Provider::Codex => "gpt-6-luna".into(),
                other => other.default_model().into(),
            },
            effort: model::Effort::Low,
            mode,
            plan: false,
            cwd: Some(get(3)),
            session,
            prompt: get(4),
            images: vec![],
            codex_exec: false,
            instructions: "Answer in one short sentence.".into(),
            quiet: !args.iter().any(|a| a == "--not-quiet"),
        };
        let run = match agent::start(req, || {}) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        };
        let mut deltas = 0;
        let mut said = String::new();
        while let Ok(ev) = run.rx.recv() {
            match &ev {
                agent::AgentEvent::TextDelta { text, .. } => {
                    deltas += 1;
                    said.push_str(text);
                }
                agent::AgentEvent::Approval { id, title, .. } => {
                    println!("APPROVAL: {title} -> {}", if deny { "decline" } else { "allow" });
                    run.respond(id, if deny { agent::Decision::Deny } else { agent::Decision::Allow });
                }
                agent::AgentEvent::Stderr(l) if args.iter().any(|a| a == "--stderr") => println!("stderr: {l}"),
                agent::AgentEvent::Stderr(_) => {}
                other => println!("{other:?}"),
            }
            if matches!(ev, agent::AgentEvent::Exited(_)) {
                break;
            }
        }
        println!("live text pieces: {deltas}");
        println!("said: {}", said.trim());
        return Ok(());
    }

    let icon = egui::IconData { rgba: appicon::icon_rgba(64), width: 64, height: 64 };
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Agent Switchyard")
        .with_icon(std::sync::Arc::new(icon))
        .with_decorations(false)
        .with_resizable(true)
        .with_min_inner_size([760.0, 480.0]);
    if shot.is_some() {
        // Same size as the original's picture; open quietly, behind other windows.
        viewport = viewport.with_inner_size([1912.0, 1024.0]).with_active(false);
        #[cfg(windows)]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    } else {
        viewport = viewport.with_inner_size([1440.0, 900.0]).with_maximized(true);
    }

    #[allow(unused_mut)]
    let mut options = eframe::NativeOptions {
        viewport,
        // The app reads Ctrl+C/X/V itself so it can also paste pictures and copied files.
        clipboard_shortcuts: false,
        ..Default::default()
    };
    #[cfg(target_os = "macos")]
    if shot.is_some() {
        use winit::platform::macos::EventLoopBuilderExtMacOS;
        options.event_loop_builder = Some(Box::new(|b| {
            b.with_activate_ignoring_other_apps(false);
        }));
    }

    eframe::run_native(
        "Agent Switchyard",
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, shot)))),
    )
}
