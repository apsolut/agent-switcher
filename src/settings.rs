//! Settings (General, Chat, Sidebar, Providers, Harness, About) and the Usage page.

use crate::app::{Action, App, Route, SettingsSection};
use crate::model::*;
use crate::theme;
use eframe::egui::{self, vec2, Align, Color32, Frame, Layout, Margin, RichText, Sense};

impl App {
    fn setting_row(&self, ui: &mut egui::Ui, title: &str, desc: &str, control: impl FnOnce(&mut egui::Ui)) {
        let p = self.palette;
        Frame::new().inner_margin(Margin::symmetric(0, 10)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_width((ui.available_width() - 240.0).max(200.0));
                    ui.label(RichText::new(title).size(14.0).color(p.text));
                    if !desc.is_empty() {
                        ui.add(egui::Label::new(RichText::new(desc).size(12.5).color(p.muted)).wrap());
                    }
                });
                ui.with_layout(Layout::right_to_left(Align::Center), control);
            });
        });
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
        ui.painter().line_segment([r.left_center(), r.right_center()], egui::Stroke::new(1.0, p.sidebar_border));
    }

    pub fn settings_view(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let p = self.palette;
        let area = ui.max_rect();
        let nav_w = 200.0;
        let content_w = 640.0_f32.min(area.width() - nav_w - 60.0);
        ui.horizontal_top(|ui| {
            ui.add_space(((area.width() - nav_w - content_w - 40.0) / 2.0).max(16.0));
            ui.vertical(|ui| {
                ui.set_width(nav_w);
                ui.add_space(24.0);
                if ui.add(egui::Button::new(RichText::new("← Back to chat").color(p.muted)).fill(Color32::TRANSPARENT)).clicked() {
                    actions.push(Action::Back);
                }
                ui.add_space(10.0);
                for (s, label) in [
                    (SettingsSection::General, "General"),
                    (SettingsSection::Chat, "Chat"),
                    (SettingsSection::Sidebar, "Sidebar"),
                    (SettingsSection::Providers, "Providers"),
                    (SettingsSection::Instructions, "Instructions"),
                    (SettingsSection::Privacy, "Privacy"),
                    (SettingsSection::Harness, "Harness board"),
                    (SettingsSection::Help, "Help"),
                    (SettingsSection::About, "About"),
                ] {
                    let on = self.settings_section == s;
                    let b = egui::Button::new(RichText::new(label).size(14.0).color(if on { p.heading } else { p.text }))
                        .fill(if on { p.selected } else { Color32::TRANSPARENT })
                        .min_size(vec2(nav_w - 10.0, 30.0));
                    if ui.add(b).clicked() {
                        self.settings_section = s;
                    }
                }
            });
            ui.add_space(40.0);
            ui.vertical(|ui| {
                ui.set_width(content_w);
                egui::ScrollArea::vertical().id_salt("settings").auto_shrink([false, false]).show(ui, |ui| {
                    ui.set_width(content_w);
                    ui.add_space(24.0);
                    let before = self.store.settings.clone();
                    match self.settings_section {
                        SettingsSection::General => self.settings_general(ui),
                        SettingsSection::Chat => self.settings_chat(ui, actions),
                        SettingsSection::Sidebar => self.settings_sidebar(ui),
                        SettingsSection::Providers => self.settings_providers(ui),
                        SettingsSection::Instructions => self.settings_instructions(ui),
                        SettingsSection::Privacy => self.settings_privacy(ui),
                        SettingsSection::Harness => self.settings_harness(ui, actions),
                        SettingsSection::Help => self.settings_help(ui, actions),
                        SettingsSection::About => self.settings_about(ui, actions),
                    }
                    if format!("{:?}", before) != format!("{:?}", self.store.settings) {
                        self.dirty = true;
                    }
                    ui.add_space(40.0);
                });
            });
        });
    }

    fn heading(&self, ui: &mut egui::Ui, t: &str) {
        ui.label(RichText::new(t).font(theme::semibold(22.0)).color(self.palette.heading));
        ui.add_space(8.0);
    }

    fn settings_general(&mut self, ui: &mut egui::Ui) {
        self.heading(ui, "General");
        let mut s = self.store.settings.clone();
        self.setting_row(
            ui,
            "Theme",
            "Light, dark, the system's choice, or one of the three designs from your apsolut-skills: Ghibli, Paper and Carbon.",
            |ui| {
                egui::ComboBox::from_id_salt("theme")
                    .selected_text(format!("{:?}", s.theme))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut s.theme, ThemePref::System, "System");
                        ui.selectable_value(&mut s.theme, ThemePref::Light, "Light");
                        ui.selectable_value(&mut s.theme, ThemePref::Dark, "Dark");
                        ui.separator();
                        ui.selectable_value(&mut s.theme, ThemePref::Ghibli, "Ghibli — cornflower blue, soft and rounded");
                        ui.selectable_value(&mut s.theme, ThemePref::Paper, "Paper — Swiss editorial, vermilion signal");
                        ui.selectable_value(&mut s.theme, ThemePref::Carbon, "Carbon — Paper's dark instrument mode");
                    });
            },
        );
        // Which of the theme's own fonts are installed (none are downloaded).
        let p = self.palette;
        if !p.sans_fonts.is_empty() || !p.mono_fonts.is_empty() {
            let wanted = match p.name {
                "Ghibli" => "Figtree",
                _ => "Plus Jakarta Sans and Geist Mono",
            };
            ui.label(
                RichText::new(format!(
                    "{} uses {wanted} when they are installed on this computer; until then it uses Segoe UI and Consolas. Fonts are never downloaded.",
                    p.name
                ))
                .size(12.0)
                .color(p.muted),
            );
        }
        self.setting_row(ui, "Send shortcut", "Choose when Enter sends a prompt or inserts a new line.", |ui| {
            egui::ComboBox::from_id_salt("send")
                .selected_text(if s.send_shortcut == SendShortcut::Enter { "Enter" } else { "Ctrl+Enter" })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut s.send_shortcut, SendShortcut::Enter, "Enter");
                    ui.selectable_value(&mut s.send_shortcut, SendShortcut::ModEnter, "Ctrl+Enter");
                });
        });
        self.setting_row(ui, "Confirm thread deletion", "Ask before deleting a thread and its chat history.", |ui| {
            ui.checkbox(&mut s.confirm_delete, "");
        });
        self.setting_row(ui, "Chat width", "How wide the conversation column is, in points.", |ui| {
            ui.add(egui::Slider::new(&mut s.chat_width, 560.0..=1100.0).step_by(16.0));
        });
        self.setting_row(ui, "Terminal shell", "Used by the terminal drawer and project scripts.", |ui| {
            egui::ComboBox::from_id_salt("shell").selected_text(s.terminal_shell.clone()).show_ui(ui, |ui| {
                for sh in ["pwsh", "powershell", "cmd", "bash"] {
                    ui.selectable_value(&mut s.terminal_shell, sh.to_string(), sh);
                }
            });
        });
        self.store.settings = s;
    }

    fn settings_chat(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        self.heading(ui, "Chat");
        let mut s = self.store.settings.clone();
        self.setting_row(ui, "Default agent", "Used for new threads.", |ui| {
            egui::ComboBox::from_id_salt("defprov").selected_text(s.default_provider.label()).show_ui(ui, |ui| {
                for prov in Provider::ALL {
                    ui.selectable_value(&mut s.default_provider, prov, prov.label());
                }
            });
        });
        self.setting_row(ui, "Default Codex model", "", |ui| {
            egui::ComboBox::from_id_salt("defcodex").selected_text(model_chip_name(Provider::Codex, &s.default_codex_model)).show_ui(ui, |ui| {
                for (slug, name) in Provider::Codex.models() {
                    ui.selectable_value(&mut s.default_codex_model, slug.to_string(), *name);
                }
            });
        });
        self.setting_row(ui, "Default Claude model", "", |ui| {
            egui::ComboBox::from_id_salt("defclaude").selected_text(model_chip_name(Provider::Claude, &s.default_claude_model)).show_ui(ui, |ui| {
                for (slug, name) in Provider::Claude.models() {
                    ui.selectable_value(&mut s.default_claude_model, slug.to_string(), *name);
                }
            });
        });
        self.setting_row(ui, "Default effort", "", |ui| {
            egui::ComboBox::from_id_salt("defeffort").selected_text(s.default_effort.label()).show_ui(ui, |ui| {
                for e in Effort::ALL {
                    ui.selectable_value(&mut s.default_effort, e, e.label());
                }
            });
        });
        self.setting_row(ui, "Default access", "What new threads may do without asking.", |ui| {
            egui::ComboBox::from_id_salt("defmode").selected_text(s.default_mode.label()).show_ui(ui, |ui| {
                for m in RuntimeMode::ALL {
                    ui.selectable_value(&mut s.default_mode, m, m.label());
                }
            });
        });
        self.setting_row(ui, "Follow-up behavior", "Queue follow-ups while the agent runs, or steer: stop the current run and send yours now.", |ui| {
            egui::ComboBox::from_id_salt("follow").selected_text(if s.follow_up == FollowUp::Queue { "Queue" } else { "Steer" }).show_ui(ui, |ui| {
                ui.selectable_value(&mut s.follow_up, FollowUp::Queue, "Queue");
                ui.selectable_value(&mut s.follow_up, FollowUp::Steer, "Steer");
            });
        });
        self.setting_row(
            ui,
            "Stop a quiet agent",
            "End a run (and everything it started) when it prints nothing for this many minutes. 0 is off.",
            |ui| {
                ui.add(egui::DragValue::new(&mut s.stall_minutes).range(0..=240).suffix(" min"));
            },
        );
        self.store.settings = s;

        ui.add_space(18.0);
        ui.label(RichText::new("Archived threads").font(theme::semibold(16.0)));
        let archived: Vec<(u64, String)> = self.store.threads.iter().filter(|t| t.archived).map(|t| (t.id, t.title.clone())).collect();
        if archived.is_empty() {
            ui.label(RichText::new("Nothing archived.").color(self.palette.muted));
        }
        for (id, title) in archived {
            ui.horizontal(|ui| {
                ui.label(title);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Delete").clicked() {
                        actions.push(Action::AskDelete(id));
                    }
                    if ui.button("Restore").clicked() {
                        if let Some(t) = self.store.thread_mut(id) {
                            t.archived = false;
                            t.settled_at = None;
                            t.updated = now();
                        }
                        self.dirty = true;
                    }
                });
            });
        }
    }

    fn settings_sidebar(&mut self, ui: &mut egui::Ui) {
        self.heading(ui, "Sidebar");
        let mut s = self.store.settings.clone();
        self.setting_row(ui, "Auto-settle inactive threads", "Sidebar threads with no activity for this long settle automatically. Any new activity un-settles a thread.", |ui| {
            ui.checkbox(&mut s.auto_settle, "");
        });
        self.setting_row(ui, "Days of inactivity before auto-settle", "From 1 to 90 days.", |ui| {
            ui.add(egui::DragValue::new(&mut s.auto_settle_days).range(1..=90).suffix(" days"));
        });
        self.setting_row(ui, "Keep pinned threads active", "Pinned threads never auto-settle.", |ui| {
            ui.checkbox(&mut s.keep_pinned_active, "");
        });
        let sort_label = |o: SortOrder| match o {
            SortOrder::UpdatedAt => "Last updated",
            SortOrder::CreatedAt => "Created",
            SortOrder::Name => "Name",
        };
        self.setting_row(ui, "Project order", "Order of projects in the sidebar and project picker.", |ui| {
            egui::ComboBox::from_id_salt("psort").selected_text(sort_label(s.project_sort)).show_ui(ui, |ui| {
                for o in [SortOrder::UpdatedAt, SortOrder::CreatedAt, SortOrder::Name] {
                    ui.selectable_value(&mut s.project_sort, o, sort_label(o));
                }
            });
        });
        self.setting_row(ui, "Thread order", "", |ui| {
            egui::ComboBox::from_id_salt("tsort").selected_text(sort_label(s.thread_sort)).show_ui(ui, |ui| {
                for o in [SortOrder::UpdatedAt, SortOrder::CreatedAt, SortOrder::Name] {
                    ui.selectable_value(&mut s.thread_sort, o, sort_label(o));
                }
            });
        });
        self.store.settings = s;
    }

    fn settings_providers(&mut self, ui: &mut egui::Ui) {
        self.heading(ui, "Providers");
        let p = self.palette;
        ui.add(egui::Label::new(RichText::new("Agent Switchyard runs each agent's own command line on this computer, with your existing sign-in. The prompt is sent through standard input.").color(p.muted)).wrap());
        ui.add_space(8.0);
        let mut s = self.store.settings.clone();
        for prov in Provider::ALL {
            let mut status = match self.versions.get(&prov) {
                Some(Some(v)) => format!("Installed · {v}"),
                Some(None) => "Not found".into(),
                None => "Checking…".into(),
            };
            if prov.is_acp() {
                status.push_str(" · connects through the Agent Client Protocol");
                if !prov.chat_tested() {
                    status.push_str(" (chat not tested yet)");
                }
                if prov == Provider::Mistral {
                    status.push_str("; chats start vibe-acp");
                }
            }
            let cmd = s.command_mut(prov);
            self.setting_row(ui, prov.label(), &status, |ui| {
                ui.add(egui::TextEdit::singleline(cmd).desired_width(200.0).font(egui::TextStyle::Monospace));
            });
        }
        self.setting_row(
            ui,
            "Codex connection",
            "App server (default): live replies and approval prompts. Quick mode (codex exec): no live text and no asking.",
            |ui| {
                egui::ComboBox::from_id_salt("codex_conn").selected_text(if s.codex_exec { "Quick mode" } else { "App server" }).show_ui(ui, |ui| {
                    ui.selectable_value(&mut s.codex_exec, false, "App server");
                    ui.selectable_value(&mut s.codex_exec, true, "Quick mode");
                });
            },
        );
        self.setting_row(ui, "Flash the taskbar for approvals", "When an agent is waiting for you and Agent Switchyard isn't in front.", |ui| {
            ui.checkbox(&mut s.notify_approvals, "");
        });
        self.store.settings = s;
        ui.add_space(8.0);
        if ui.button("Check again").clicked() {
            let (tx, rx) = std::sync::mpsc::channel();
            self.versions.clear();
            crate::agent::spawn_versions(self.store.settings.all_commands(), tx);
            self.ver_rx = Some(rx);
        }
    }

    fn settings_harness(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        self.heading(ui, "Harness board");
        let p = self.palette;
        ui.add(
            egui::Label::new(
                RichText::new(format!(
                    "Projects with an .apsolut-agents folder get a read-only board: cards, lanes, the trail and spend, refreshed every 2 seconds. The board never writes a protocol file, and refuses workspaces newer than protocol {}.",
                    crate::harness::PROTOCOL_PIN
                ))
                .color(p.muted),
            )
            .wrap(),
        );
        ui.add_space(8.0);
        let mut s = self.store.settings.clone();
        self.setting_row(ui, "Show boards in the sidebar", "With waiting-on-you counts, running lanes and a red dot when the Andon is raised.", |ui| {
            ui.checkbox(&mut s.show_harness, "");
        });
        let clone = crate::harness::find_clone(&s.harness_repo, &self.store.projects);
        let found = clone.as_ref().map(|c| format!("Using {}", crate::harness::shown_path(c))).unwrap_or_else(|| "Not found yet: press Get apsolut-agents below.".into());
        self.setting_row(ui, "Your apsolut-agents folder", &format!("The local copy used to set up projects without going online. Leave empty to use the downloaded copy or look in the usual places. {found}"), |ui| {
            ui.add(egui::TextEdit::singleline(&mut s.harness_repo).hint_text("C:\\path\\to\\apsolut-agents").desired_width(220.0));
        });
        self.store.settings = s;
        ui.add_space(6.0);
        match &clone {
            None => self.harness_get_row(ui, actions),
            Some(c) if *c == crate::harness::own_copy_dir() => self.harness_update_row(ui, actions),
            Some(_) => {}
        }

        // Boards: what they are and how to make one.
        ui.add_space(14.0);
        ui.label(RichText::new("Boards").font(theme::semibold(16.0)));
        ui.add(
            egui::Label::new(
                RichText::new(
                    "A board is the harness's view of one project. Every project that has a .apsolut-agents folder gets one, listed under Boards in the sidebar. To make a new one: add the project (folder icon in the sidebar), then press Set up below; the board appears a few seconds later.",
                )
                .size(13.0)
                .color(p.text),
            )
            .wrap(),
        );
        ui.add_space(6.0);
        let projects: Vec<(u64, String, String)> = self.store.projects.iter().map(|pr| (pr.id, pr.name.clone(), pr.path.clone())).collect();
        if projects.is_empty() {
            ui.label(RichText::new("No projects yet. Add one with the folder icon in the sidebar.").color(p.muted));
        }
        egui::Grid::new("boards_list").num_columns(3).spacing(vec2(14.0, 8.0)).show(ui, |ui| {
            for (id, name, path) in projects {
                let has = crate::harness::workspace_for(&path).is_some();
                ui.label(RichText::new(&name).strong()).on_hover_text(&path);
                ui.label(RichText::new(if has { "has a board" } else { "no harness yet" }).size(12.5).color(if has { p.success } else { p.muted }));
                if has {
                    if ui.button("Open board").clicked() {
                        actions.push(Action::Go(crate::app::Route::Board(id)));
                    }
                } else if ui.button("Set up…").on_hover_text("Opens the board page, which shows exactly what setup will run").clicked() {
                    actions.push(Action::Go(crate::app::Route::Board(id)));
                }
                ui.end_row();
            }
        });
        ui.add_space(14.0);
        ui.label(RichText::new("How to use it").font(theme::semibold(16.0)));
        ui.add_space(6.0);
        self.harness_guide(ui, true);
    }

    fn settings_help(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        self.heading(ui, "Help");
        let p = self.palette;
        let para = |ui: &mut egui::Ui, text: &str| {
            ui.add(egui::Label::new(RichText::new(text).size(13.5).color(p.text)).wrap());
            ui.add_space(4.0);
        };
        let cmd = |ui: &mut egui::Ui, actions: &mut Vec<Action>, c: &str, note: &str| {
            ui.horizontal(|ui| {
                if ui.small_button("Copy").clicked() {
                    actions.push(Action::CopyText(c.to_string()));
                }
                ui.label(RichText::new(c).monospace().size(12.0).color(p.text));
            });
            if !note.is_empty() {
                ui.label(RichText::new(note).size(12.0).color(p.muted));
            }
            ui.add_space(4.0);
        };
        let h = |ui: &mut egui::Ui, t: &str| {
            ui.add_space(10.0);
            ui.label(RichText::new(t).font(theme::semibold(16.0)).color(p.heading));
            ui.add_space(4.0);
        };

        para(ui, "How to give the terminal at the bottom (and Windows Terminal) nice fonts, icons and a styled prompt, for PowerShell and Git Bash. You run these yourself; they download from the internet when you do. Agent Switchyard never downloads anything.");

        h(ui, "1. A font with icons (Nerd Font)");
        para(ui, "Prompt themes and file icons need a \"Nerd Font\": a coding font with thousands of icons added. Cascadia Code's Nerd version (CaskaydiaCove) or JetBrains Mono's are good choices. Install one for your user, then type its name in the box below.");
        cmd(ui, actions, "winget search \"Nerd Font\"", "Lists the Nerd Fonts winget can install (then: winget install --id <the id it shows>). Or download from nerdfonts.com, open the .ttf file and press Install.");
        let mut s = self.store.settings.clone();
        let found = if s.terminal_font.trim().is_empty() {
            "Empty: the terminal uses the theme's monospace font.".to_string()
        } else if crate::theme::font_installed(&s.terminal_font) {
            "Found: the terminal uses it.".to_string()
        } else {
            "Not found among installed fonts yet (restart Agent Switchyard after installing).".to_string()
        };
        self.setting_row(ui, "Terminal font", &format!("Part of the font's file name, e.g. JetBrainsMonoNerd or CaskaydiaCove. {found}"), |ui| {
            ui.add(egui::TextEdit::singleline(&mut s.terminal_font).hint_text("JetBrainsMonoNerd").desired_width(200.0));
        });
        if s.terminal_font != self.store.settings.terminal_font {
            self.fonts_dirty = true;
        }
        self.store.settings = s;

        h(ui, "2. A styled prompt for PowerShell (Oh My Posh)");
        para(ui, "Oh My Posh draws a coloured prompt with the folder, git branch and status. Install it, then add one line to your PowerShell profile.");
        cmd(ui, actions, "winget install JanDeDobbeleer.OhMyPosh -s winget", "");
        cmd(ui, actions, "notepad $PROFILE", "Opens your profile (create it if asked). Add the next line, save, and open a new terminal tab:");
        cmd(ui, actions, "oh-my-posh init pwsh | Invoke-Expression", "Pick a look with: Get-PoshThemes");

        h(ui, "3. File icons in PowerShell listings (Terminal-Icons)");
        cmd(ui, actions, "Install-Module -Name Terminal-Icons -Repository PSGallery -Scope CurrentUser", "Then add to your profile: Import-Module Terminal-Icons");

        h(ui, "4. Git Bash: the same prompt (Starship or Oh My Posh)");
        para(ui, "Starship works in Git Bash and PowerShell alike. Install it, then add one line to ~/.bashrc (and the PowerShell line to your profile if you want it there too).");
        cmd(ui, actions, "winget install --id Starship.Starship -e", "");
        cmd(ui, actions, "echo 'eval \"$(starship init bash)\"' >> ~/.bashrc", "Run this inside Git Bash. For PowerShell: Invoke-Expression (&starship init powershell)");

        h(ui, "5. Use it in Agent Switchyard");
        para(ui, "Open a new terminal tab (+ in the terminal bar; right-click + for Git Bash or cmd). The prompt and icons appear once the shell loads your profile. Pick the default shell in Settings → General → Terminal shell.");
        h(ui, "Something looks wrong?");
        para(ui, "Boxes or question marks instead of icons mean the terminal font isn't a Nerd Font: check the Terminal font box above. A plain prompt means the profile line isn't loaded: open a new tab after saving the profile.");
    }

    fn settings_about(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        self.heading(ui, "About");
        let p = self.palette;
        ui.label(
            RichText::new(format!("Agent Switchyard {}{}", env!("CARGO_PKG_VERSION"), if cfg!(debug_assertions) { " (development build)" } else { "" }))
                .font(theme::semibold(15.0))
                .color(p.heading),
        );
        let installed_v = crate::install::installed_version();
        if let Some(v) = &installed_v {
            if v != env!("CARGO_PKG_VERSION") && !crate::install::running_installed_copy() {
                ui.label(RichText::new(format!("The Start-menu copy is {v}; Install below updates it to this version.")).size(12.5).color(p.warning));
            }
        }
        // The folder this copy was built from (everything the app is made of), when it's on
        // this computer: a copy built elsewhere doesn't show it.
        let src = env!("CARGO_MANIFEST_DIR");
        if std::path::Path::new(src).join("Cargo.toml").is_file() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("Source code: {src}")).color(p.muted).size(12.5));
                if ui.small_button("Open folder").clicked() {
                    crate::tools::open_folder(src);
                }
            });
        }
        egui::CollapsingHeader::new(RichText::new("What's new").size(13.5).color(p.muted)).id_salt("whats_new").default_open(false).show(ui, |ui| {
            crate::chat::markdown(ui, include_str!("../CHANGELOG.md"), &p);
        });
        ui.add(
            egui::Label::new(
                RichText::new("Unofficial; not affiliated with T3 Tools, Inc. Its design and some of its wording come from T3 Code (MIT licence) — see Credits.")
                    .size(12.5)
                    .color(p.muted),
            )
            .wrap(),
        );
        egui::CollapsingHeader::new(RichText::new("Credits and licences").size(13.5).color(p.muted)).id_salt("credits").default_open(self.credits_open).show(ui, |ui| {
            crate::chat::markdown(ui, include_str!("../NOTICE.md"), &p);
            ui.add_space(8.0);
            ui.label(RichText::new("This app's own licence").font(theme::semibold(14.0)).color(p.heading));
            crate::chat::markdown(ui, concat!("```\n", include_str!("../LICENSE"), "```\n"), &p);
            ui.add_space(8.0);
            egui::CollapsingHeader::new(RichText::new("Libraries this app is built from").size(13.0).color(p.muted)).id_salt("third_party").show(ui, |ui| {
                crate::chat::markdown(ui, include_str!("../THIRD-PARTY-LICENSES.md"), &p);
                egui::CollapsingHeader::new(RichText::new("Licence texts").size(13.0).color(p.muted)).id_salt("license_texts").default_open(false).show(ui, |ui| {
                    crate::chat::markdown(ui, include_str!("../resources/licenses.md"), &p);
                });
            });
        });
        ui.label(RichText::new(format!("Saved data: {}", Store::path().display())).color(p.muted).size(12.5));
        ui.label(
            RichText::new(format!(
                "Running from: {}",
                std::env::current_exe().map(|e| e.display().to_string()).unwrap_or_default()
            ))
            .color(p.muted)
            .size(12.5),
        );
        ui.add_space(14.0);
        ui.label(RichText::new("Install").font(theme::semibold(16.0)));
        ui.add(
            egui::Label::new(
                RichText::new(
                    "Copies this program to your Programs folder and adds Agent Switchyard to the Start menu, for your user only. Open it from there and rebuilding the project never collides with the running app.",
                )
                .color(p.muted),
            )
            .wrap(),
        );
        if cfg!(debug_assertions) {
            ui.label(RichText::new("This is the slower development build. Install from the release build for full speed.").size(12.5).color(p.warning));
        }
        ui.add_space(6.0);
        let installed = crate::install::is_installed();
        ui.label(
            RichText::new(if crate::install::running_installed_copy() {
                "You're running the installed copy.".to_string()
            } else if installed {
                format!("Installed at {}", crate::install::installed_exe().display())
            } else {
                "Not installed yet.".to_string()
            })
            .size(13.0),
        );
        ui.checkbox(&mut self.install_desktop, "Also add a desktop shortcut");
        ui.horizontal(|ui| {
            let label = if installed { "Update the installed copy" } else { "Install Agent Switchyard" };
            if ui.add(egui::Button::new(RichText::new(label).color(p.on_primary)).fill(p.primary)).clicked() {
                actions.push(Action::Install(self.install_desktop));
            }
            if installed && ui.add(egui::Button::new("Uninstall").fill(p.hover)).clicked() {
                actions.push(Action::Uninstall);
            }
        });
        if crate::install::old_copy_present() {
            ui.add_space(8.0);
            ui.add(
                egui::Label::new(
                    RichText::new("A copy from before the rename (\"Agent Desk\") is still installed. Your chats were copied over; that copy can go.")
                        .size(12.5)
                        .color(p.muted),
                )
                .wrap(),
            );
            if ui.add(egui::Button::new("Remove the old Agent Desk copy").fill(p.hover)).clicked() {
                actions.push(Action::RemoveOldCopy);
            }
        }
        if !self.install_note.is_empty() {
            ui.add(egui::Label::new(RichText::new(&self.install_note).size(12.5).color(p.text)).wrap());
        }
    }

    fn settings_privacy(&mut self, ui: &mut egui::Ui) {
        self.heading(ui, "Privacy");
        let p = self.palette;
        let para = |ui: &mut egui::Ui, title: &str, body: &str| {
            ui.label(RichText::new(title).font(theme::semibold(14.5)).color(p.heading));
            ui.add(egui::Label::new(RichText::new(body).size(13.5).color(p.text)).wrap());
            ui.add_space(10.0);
        };
        para(
            ui,
            "Agent Switchyard itself sends nothing",
            "No telemetry, no crash reports, no update checks, no accounts. The program contains no networking code and never opens a web page on its own. Chats, projects and settings stay in a file on this computer.",
        );
        ui.label(RichText::new(format!("Saved at {}", Store::path().display())).size(12.0).color(p.muted));
        ui.add_space(12.0);
        para(
            ui,
            "What the agents send (this is how they work)",
            "When you send a prompt, Claude Code or Codex sends it to Anthropic or OpenAI under your own sign-in, together with your attachments and pasted pictures and the files the agent reads. Each turn also starts the MCP servers and hooks from your own Claude and Codex setup, which may contact their own services. Codex is told the client name \"agent-switchyard\". The terminal and project scripts run whatever you type, and the Board's buttons run your own harness scripts. A night started with Run here runs agents with the harness's own settings (HEARTBEAT.md), outside the switch below and outside the access level you pick for chats.",
        );
        let mut s = self.store.settings.clone();
        self.setting_row(
            ui,
            "Turn off the agents' own usage reporting",
            "Claude Code gets DISABLE_TELEMETRY and DISABLE_ERROR_REPORTING; Codex gets analytics.enabled=false. Set only for the agents this app starts, not for your terminals.",
            |ui| {
                ui.checkbox(&mut s.quiet_agents, "");
            },
        );
        self.store.settings = s;
        ui.add_space(6.0);
        let claude = match self.claude_analytics_off {
            Some(true) => "Claude's last turn reported its analytics as off.",
            Some(false) => "Claude's last turn reported its analytics as ON.",
            None => "Claude hasn't run yet in this session, so there's no report yet.",
        };
        ui.label(RichText::new(claude).size(12.5).color(if self.claude_analytics_off == Some(false) { p.warning } else { p.muted }));
        ui.label(RichText::new("Codex's app server keeps analytics off unless you opt in; the setting above also says so explicitly.").size(12.5).color(p.muted));
        ui.add_space(12.0);
        para(
            ui,
            "Command Code, Antigravity, Gemini CLI and Mistral Vibe",
            "These send your prompts, pictures and the files they read to their own services under your own sign-in, like the others, and are told the client name \"agent-switchyard\". The switch above doesn't reach them: no setting to turn off their usage reporting was found and checked, so it is whatever you have set in each one.",
        );
    }

    fn settings_instructions(&mut self, ui: &mut egui::Ui) {
        self.heading(ui, "Instructions");
        let p = self.palette;
        ui.add(
            egui::Label::new(
                RichText::new(
                    "Standing instructions sent to the agent with every turn, on top of the project's own CLAUDE.md or AGENTS.md. Claude gets them as an appended system prompt, Codex as developer instructions, and the others (Command Code, Antigravity, Gemini CLI, Mistral Vibe) at the start of each new chat's first message.",
                )
                .color(p.muted),
            )
            .wrap(),
        );
        ui.add_space(10.0);
        ui.label(RichText::new("For every chat").font(theme::semibold(14.0)));
        ui.add(
            egui::TextEdit::multiline(&mut self.store.settings.instructions)
                .hint_text("e.g. Use pnpm. Never push. Keep answers short.")
                .desired_rows(5)
                .desired_width(f32::INFINITY),
        );
        ui.add_space(14.0);
        ui.label(RichText::new("For one project").font(theme::semibold(14.0)));
        if self.store.projects.is_empty() {
            ui.label(RichText::new("Add a project first.").color(p.muted));
            return;
        }
        let current = self.instructions_project.filter(|id| self.store.projects.iter().any(|p| p.id == *id)).unwrap_or(self.store.projects[0].id);
        self.instructions_project = Some(current);
        let name = self.store.project(Some(current)).map(|p| p.name.clone()).unwrap_or_default();
        let projects: Vec<(u64, String)> = self.store.projects.iter().map(|p| (p.id, p.name.clone())).collect();
        egui::ComboBox::from_id_salt("instr_proj").selected_text(name).show_ui(ui, |ui| {
            for (id, n) in projects {
                if ui.selectable_label(id == current, n).clicked() {
                    self.instructions_project = Some(id);
                }
            }
        });
        if let Some(pr) = self.store.projects.iter_mut().find(|p| p.id == current) {
            ui.add(
                egui::TextEdit::multiline(&mut pr.instructions)
                    .hint_text("e.g. This is a Rust workspace; run cargo test before you finish.")
                    .desired_rows(5)
                    .desired_width(f32::INFINITY),
            );
        }
        let preview = self.instructions_for(Some(current));
        ui.add_space(10.0);
        egui::CollapsingHeader::new(RichText::new("What the agent receives").size(13.0).color(p.muted)).id_salt("instr_prev").show(ui, |ui| {
            ui.add(
                egui::Label::new(RichText::new(if preview.is_empty() { "(nothing extra)".to_string() } else { preview }).monospace().size(12.0))
                    .wrap(),
            );
        });
        self.dirty = true;
    }

    pub fn usage_view(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let p = self.palette;
        let area = ui.max_rect();
        let w = 720.0_f32.min(area.width() - 48.0);
        ui.horizontal_top(|ui| {
            ui.add_space(((area.width() - w) / 2.0).max(16.0));
            ui.vertical(|ui| {
                ui.set_width(w);
                ui.add_space(24.0);
                self.heading(ui, "Usage");
                let total: f64 = self.store.threads.iter().map(|t| t.cost_usd).sum();
                let turns: usize = self.store.threads.iter().map(|t| t.messages.iter().filter(|m| m.role == Role::User).count()).sum();
                ui.label(RichText::new(format!("{} threads · {} prompts · ${:.2} reported cost", self.store.threads.len(), turns, total)).color(p.muted));
                ui.label(RichText::new("Cost is what the agent reports; Codex doesn't report one.").size(12.0).color(p.faint));
                ui.add_space(12.0);
                let mut rows: Vec<&Thread> = self.store.threads.iter().collect();
                rows.sort_by(|a, b| b.cost_usd.partial_cmp(&a.cost_usd).unwrap_or(std::cmp::Ordering::Equal).then(b.updated.cmp(&a.updated)));
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    egui::Grid::new("usage").striped(true).num_columns(5).spacing(vec2(18.0, 8.0)).show(ui, |ui| {
                        for h in ["Thread", "Agent", "Prompts", "Cost", "Updated"] {
                            ui.label(RichText::new(h).size(12.5).color(p.muted));
                        }
                        ui.end_row();
                        for t in rows {
                            if ui.link(&t.title).clicked() {
                                actions.push(Action::Go(Route::Thread(t.id)));
                            }
                            ui.label(model_chip_name(t.cfg.provider, &t.cfg.model));
                            ui.label(t.messages.iter().filter(|m| m.role == Role::User).count().to_string());
                            ui.label(if t.cost_usd > 0.0 { format!("${:.2}", t.cost_usd) } else { "—".into() });
                            ui.label(ago(t.updated));
                            ui.end_row();
                        }
                    });
                });
            });
        });
    }
}
