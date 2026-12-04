//! The harness board for one project: waiting on you, lanes, cards and the trail tail
//! (the four regions of the apsolut-agents board). Read-only.

use crate::app::{Action, App};
use crate::harness::{Board, PROTOCOL_PIN};
use crate::icons;
use crate::theme;
use eframe::egui::{self, vec2, Align, Color32, Frame, Layout, Margin, RichText, Sense, Stroke};

impl App {
    fn status_color(&self, status: &str) -> Color32 {
        let p = self.palette;
        match status {
            "done" => p.success,
            "review" | "need-feedback" | "hold" => p.warning,
            "blocked" | "abandoned" => p.error,
            "writing" => p.primary,
            _ => p.muted,
        }
    }

    /// "Set up apsolut-agents here": runs the user's own install.sh from their local clone in
    /// a Git Bash tab (no internet), or shows the online one-liner when no clone is found.
    pub fn setup_card(&mut self, ui: &mut egui::Ui, pr: &crate::model::Project, w: f32, actions: &mut Vec<Action>) {
        let p = self.palette;
        let clone = crate::harness::find_clone(&self.store.settings.harness_repo, &self.store.projects);
        Frame::new()
            .fill(p.hover.gamma_multiply(0.6))
            .stroke(Stroke::new(1.0, p.sidebar_border))
            .corner_radius(p.cr(10))
            .inner_margin(Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.set_width(w - 28.0);
                ui.label(RichText::new(format!("Set up apsolut-agents in {}", pr.name)).font(theme::semibold(14.5)).color(p.heading));
                match &clone {
                    Some(c) => {
                        ui.add(
                            egui::Label::new(
                                RichText::new(format!(
                                    "Runs your harness's own installer from {} in a terminal tab. It adds a .apsolut-agents folder to this project and changes nothing else (it refuses if one is already there). The board appears a few seconds later.",
                                    c.display()
                                ))
                                .size(12.5)
                                .color(p.text),
                            )
                            .wrap(),
                        );
                        let v = std::fs::read_to_string(c.join("VERSION")).map(|s| s.trim().to_string()).unwrap_or_default();
                        if !v.is_empty() && v.trim_start_matches('v') != PROTOCOL_PIN {
                            ui.label(
                                RichText::new(format!(
                                    "Your copy is version {v}; this board was made for {PROTOCOL_PIN}, so it will ask before reading the new workspace."
                                ))
                                .size(12.0)
                                .color(p.warning),
                            );
                        }
                        ui.checkbox(&mut self.harness_wire, "Also add the harness note to this project's CLAUDE.md / AGENTS.md (--wire; appends, never rewrites)");
                        let cmd = format!(
                            "sh {} {}{}",
                            crate::harness::bash_path(&c.join("install.sh")),
                            crate::harness::bash_path(std::path::Path::new(&pr.path)),
                            if self.harness_wire { " --wire" } else { "" }
                        );
                        ui.horizontal(|ui| {
                            if ui.add(egui::Button::new(RichText::new("Set up here").color(p.on_primary)).fill(p.primary).corner_radius(p.cr(7))).clicked() {
                                actions.push(Action::RunHarness(cmd.clone()));
                                self.board_summary_at = None;
                            }
                            ui.label(RichText::new(&cmd).monospace().size(11.0).color(p.faint));
                        });
                        if *c == crate::harness::own_copy_dir() {
                            self.harness_update_row(ui, actions);
                        }
                    }
                    None => {
                        ui.add(
                            egui::Label::new(
                                RichText::new(format!(
                                    "apsolut-agents isn't on this computer yet. Get it downloads version {PROTOCOL_PIN} (the one this board understands) with git, in a terminal tab, into Agent Switchyard's own folder. After that, Set up here works in every project without going online."
                                ))
                                .size(12.5)
                                .color(p.text),
                            )
                            .wrap(),
                        );
                        self.harness_get_row(ui, actions);
                        ui.add_space(4.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new("Already have a copy? Set its folder in Settings → Harness board. Or install it straight into this project with its online installer, run in the project folder yourself:")
                                    .size(12.0)
                                    .color(p.muted),
                            )
                            .wrap(),
                        );
                        let cmd = "curl -fsSL https://raw.githubusercontent.com/apsolut/apsolut-agents/main/install.sh | sh -s -- . --wire";
                        ui.horizontal(|ui| {
                            if ui.button("Copy command").clicked() {
                                actions.push(Action::CopyText(cmd.into()));
                            }
                            ui.label(RichText::new(cmd).monospace().size(11.0).color(p.faint));
                        });
                    }
                }
            });
    }

    /// "Get apsolut-agents": downloads the harness (git clone of the pinned version) into
    /// Agent Switchyard's own folder, in a Git Bash tab so the person can watch it.
    pub fn harness_get_row(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let p = self.palette;
        let cmd = crate::harness::get_command(&crate::harness::own_copy_dir());
        ui.horizontal(|ui| {
            if ui.add(egui::Button::new(RichText::new("Get apsolut-agents").color(p.on_primary)).fill(p.primary).corner_radius(p.cr(7))).on_hover_text(&cmd).clicked() {
                actions.push(Action::RunHarness(cmd.clone()));
            }
            ui.label(RichText::new(format!("into {}", crate::harness::shown_path(&crate::harness::own_copy_dir()))).size(11.5).color(p.faint));
        });
    }

    /// "Update": moves the downloaded copy to the newest published version.
    pub fn harness_update_row(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let p = self.palette;
        let dir = crate::harness::own_copy_dir();
        let v = std::fs::read_to_string(dir.join("VERSION")).map(|s| s.trim().trim_start_matches('v').to_string()).unwrap_or_default();
        ui.horizontal(|ui| {
            let cmd = crate::harness::update_command(&dir);
            if ui.button("Update apsolut-agents").on_hover_text(&cmd).clicked() {
                actions.push(Action::RunHarness(cmd));
            }
            ui.label(
                RichText::new(format!(
                    "Downloaded copy{}. Update fetches the newest version; a version newer than {PROTOCOL_PIN} makes boards ask before they're read.",
                    if v.is_empty() { String::new() } else { format!(", version {v}") }
                ))
                .size(11.5)
                .color(p.faint),
            );
        });
    }

    /// A section heading with a one-line explanation under it.
    fn section_title(&self, ui: &mut egui::Ui, title: &str, explain: &str) {
        let p = self.palette;
        ui.label(RichText::new(title).font(theme::semibold(15.0)).color(p.heading));
        ui.add(egui::Label::new(RichText::new(explain).size(12.0).color(p.muted)).wrap());
        ui.add_space(6.0);
    }

    /// A clickable tool: name, what it does, and the exact command it runs.
    fn tool_tile(&self, ui: &mut egui::Ui, w: f32, title: &str, explain: &str, cmd: &str) -> egui::Response {
        let p = self.palette;
        let r = Frame::new()
            .fill(if p.dark { p.composer } else { Color32::WHITE.gamma_multiply(0.8) })
            .stroke(Stroke::new(1.0, p.sidebar_border))
            .corner_radius(p.cr(10))
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.set_width(w - 24.0);
                ui.set_min_height(92.0);
                ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(13.0, 13.0), Sense::hover());
                    icons::draw(ui.painter(), r, icons::Icon::Play, p.primary);
                    ui.label(RichText::new(title).font(theme::semibold(14.0)).color(p.heading));
                });
                ui.add(egui::Label::new(RichText::new(explain).size(12.5).color(p.text)).wrap());
                ui.label(RichText::new(cmd.trim_start_matches("sh .apsolut-agents/scripts/")).monospace().size(11.0).color(p.faint));
                });
            })
            .response
            .interact(Sense::click());
        if r.hovered() {
            ui.painter().rect_stroke(r.rect, p.r(10.0), Stroke::new(1.0, p.primary), egui::StrokeKind::Inside);
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        r.on_hover_text(format!("Runs in a terminal tab at the bottom:\n{cmd}"))
    }

    /// What a card status means (the card template's list).
    pub fn status_help(status: &str) -> &'static str {
        match status {
            "waiting" => "waiting: ready to be picked up (once the cards it comes after are done)",
            "writing" => "writing: an agent is working on it now",
            "review" => "review: finished and checked; waiting for you to merge or reject",
            "need-feedback" => "need-feedback: the agent has a question for you (see the card's notes)",
            "hold" => "hold: parked until you read it and set it to waiting",
            "blocked" => "blocked: it couldn't go on; the card says why",
            "done" => "done: merged",
            "abandoned" => "abandoned: dropped on purpose",
            _ => "a status this board doesn't know",
        }
    }

    fn chip(&self, ui: &mut egui::Ui, text: &str, color: Color32) -> egui::Response {
        Frame::new()
            .fill(color.gamma_multiply(0.14))
            .corner_radius(self.palette.cr(6))
            .inner_margin(Margin::symmetric(7, 2))
            .show(ui, |ui| {
                ui.label(RichText::new(text).size(12.0).color(color));
            })
            .response
    }

    fn card_frame(&self) -> Frame {
        let p = self.palette;
        Frame::new()
            .fill(if p.dark { p.composer } else { Color32::WHITE.gamma_multiply(0.7) })
            .stroke(Stroke::new(1.0, p.sidebar_border))
            .corner_radius(p.cr(12))
            .inner_margin(Margin::symmetric(14, 12))
    }

    /// The evening → night → morning loop from the harness docs, in plain steps.
    pub fn harness_guide(&self, ui: &mut egui::Ui, setup: bool) {
        let p = self.palette;
        let step = |ui: &mut egui::Ui, n: &str, title: &str, body: &str, cmd: &str| {
            ui.horizontal_top(|ui| {
                ui.label(RichText::new(n).font(theme::semibold(13.5)).color(p.primary));
                ui.vertical(|ui| {
                    ui.label(RichText::new(title).font(theme::semibold(13.5)).color(p.heading));
                    ui.add(egui::Label::new(RichText::new(body).size(13.0).color(p.muted)).wrap());
                    if !cmd.is_empty() {
                        ui.label(RichText::new(cmd).monospace().size(12.5).color(p.text).background_color(p.code_bg));
                    }
                });
            });
            ui.add_space(6.0);
        };
        if setup {
            step(ui, "0", "Set it up in a project", "Add the project (folder icon in the sidebar), open its board (Settings → Harness board lists every project) and press Set up here. That runs your harness's own install.sh; the board then appears under Boards.", "");
        }
        step(ui, "1", "Evening: write cards", "One file per task in .apsolut-agents/work/<id>.md from _TEMPLATE.md, each with a check: that fails now. Or ask an agent in a thread to write them.", "");
        step(ui, "2", "Check the setup", "Doctor checks tools, settings and the card rules for free (the Doctor button). Add an agent name to also test that agent's CLI with one tiny call.", "sh .apsolut-agents/scripts/doctor.sh <agent>");
        step(ui, "3", "Night: start a lane", "Run it in your own terminal (it lives there). This board shows its progress live: lanes, ticks, spend.", "sh .apsolut-agents/scripts/nightshift.sh <agent>");
        step(ui, "4", "Morning: review", "Cards in review wait in Waiting on you. Right-click one to see its changes, then copy the merge or reject command and run it yourself.", "sh .apsolut-agents/scripts/worktree.sh done <id> --merge");
        step(ui, "!", "If something goes wrong", "Any lane can raise the Andon; the board turns red. Only you clear it.", "sh .apsolut-agents/scripts/andon.sh clear");
    }

    pub fn board_view(&mut self, ui: &mut egui::Ui, pid: u64, actions: &mut Vec<Action>) {
        let p = self.palette;
        let area = ui.max_rect();
        let w = 1000.0_f32.min(area.width() - 48.0);
        let project = self.store.project(Some(pid)).cloned();
        let board: Option<Board> = self.board.as_ref().filter(|(id, _, _)| *id == pid).map(|(_, b, _)| b.clone());
        egui::ScrollArea::vertical().id_salt("board").auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.add_space(((area.width() - w) / 2.0).max(16.0));
                ui.vertical(|ui| {
                    ui.set_width(w);
                    ui.add_space(20.0);
                    let Some(pr) = project else { return };
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("Board · {}", pr.name)).font(theme::semibold(22.0)).color(p.heading));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(egui::Button::new(RichText::new("New chat in this project").color(p.on_primary)).fill(p.primary).corner_radius(p.cr(8)))
                                .clicked()
                            {
                                actions.push(Action::NewThreadIn(Some(pr.id)));
                            }
                            ui.label(RichText::new("read-only · updates every 2 s").size(12.0).color(p.faint));
                        });
                    });
                    let Some(b) = board else {
                        ui.label(RichText::new("This project doesn't have the apsolut-agents harness yet.").color(p.muted));
                        ui.add_space(8.0);
                        self.setup_card(ui, &pr, w, actions);
                        ui.add_space(12.0);
                        self.harness_guide(ui, true);
                        return;
                    };
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(format!("protocol {}", if b.version.is_empty() { "?" } else { &b.version })).size(12.5).color(p.muted));
                        if let Some(n) = &b.night {
                            ui.label(RichText::new(format!("· night {n}")).size(12.5).color(p.muted));
                        }
                        if let Some(s) = &b.spend_today {
                            ui.label(RichText::new(format!("· spend ${s}")).size(12.5).color(p.muted));
                        }
                        if let Some(g) = &b.goal {
                            ui.label(RichText::new(format!("· goal: {g}")).size(12.5).color(p.muted));
                        }
                        if ui.link(RichText::new("open workspace").size(12.5)).clicked() {
                            actions.push(Action::OpenVsCode(b.root.to_string_lossy().to_string()));
                        }
                    });
                    ui.add_space(4.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(
                                "This is your apsolut-agents harness for this project. The board only reads its files (cards, lanes, the log); it never changes them. The tools below run the harness's own scripts in a terminal tab at the bottom, where you see their output.",
                            )
                            .size(13.0)
                            .color(p.muted),
                        )
                        .wrap(),
                    );
                    ui.add_space(8.0);
                    // The harness's own scripts. Merging, rejecting and clearing the Andon stay
                    // yours (copy-only): human gates stay human, as the harness rules say.
                    let tile_w = ((w - 3.0 * 10.0) / 4.0).max(180.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
                        for (label, cmd, explain) in [
                            ("Status", "sh .apsolut-agents/scripts/status.sh", "Summary of all cards, worktrees and warnings. Also refreshes STATUS.md from git."),
                            ("Doctor", "sh .apsolut-agents/scripts/doctor.sh", "Checks the setup before a night: tools, settings, card rules, and runs the project's own green check (can take a while). Calls no agent unless you name one."),
                            ("Review all", "sh .apsolut-agents/scripts/worktree.sh review", "Shows what each finished card changed on its branch, so you can decide what to merge. Changes nothing."),
                            ("Delegations", "sh .apsolut-agents/scripts/delegate.sh status", "Cards one agent handed to another agent's CLI: which are running and what they spent."),
                        ] {
                            let resp = self.tool_tile(ui, tile_w, label, explain, cmd);
                            if resp.clicked() {
                                actions.push(Action::RunHarness(cmd.to_string()));
                            }
                        }
                    });
                    ui.add_space(10.0);
                    // Start a night: pick the agent, then run it here or copy it.
                    let agents: Vec<String> = if b.agents.is_empty() { b.lanes.iter().map(|l| l.agent.clone()).collect() } else { b.agents.clone() };
                    if !agents.iter().any(|a| *a == self.night_agent) {
                        self.night_agent = b.lanes.first().map(|l| l.agent.clone()).filter(|a| agents.contains(a)).or_else(|| agents.first().cloned()).unwrap_or_else(|| "claude".into());
                    }
                    let night = format!("sh .apsolut-agents/scripts/nightshift.sh {}", self.night_agent);
                    Frame::new()
                        .fill(p.hover.gamma_multiply(0.6))
                        .stroke(Stroke::new(1.0, p.sidebar_border))
                        .corner_radius(p.cr(10))
                        .inner_margin(Margin::symmetric(14, 10))
                        .show(ui, |ui| {
                            ui.set_width(w - 28.0);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Start a night").font(theme::semibold(14.5)).color(p.heading));
                                ui.label(RichText::new("with").color(p.muted));
                                egui::ComboBox::from_id_salt("night_agent").selected_text(self.night_agent.clone()).show_ui(ui, |ui| {
                                    for a in &agents {
                                        ui.selectable_value(&mut self.night_agent, a.clone(), a);
                                    }
                                });
                                ui.add_space(8.0);
                                if ui
                                    .add(egui::Button::new(RichText::new("Run here").color(p.on_primary)).fill(p.primary).corner_radius(p.cr(7)))
                                    .on_hover_text("In a terminal tab inside Agent Switchyard. It stops if you close the app.")
                                    .clicked()
                                {
                                    actions.push(Action::RunNight(night.clone()));
                                }
                                if ui
                                    .add(egui::Button::new("Copy command").fill(p.hover).corner_radius(p.cr(7)))
                                    .on_hover_text("Paste it into your own terminal; it keeps running when Agent Switchyard is closed.")
                                    .clicked()
                                {
                                    actions.push(Action::CopyText(night.clone()));
                                }
                            });
                            ui.add(
                                egui::Label::new(
                                    RichText::new(
                                        "A night is the agent working through your waiting cards by itself, one at a time, each in its own branch, checked by a second model. Finished cards wait in “Waiting on you” for your merge. A night can run for hours, so the safest place is your own terminal (Copy command); Run here is handy for a short one.",
                                    )
                                    .size(12.5)
                                    .color(p.muted),
                                )
                                .wrap(),
                            );
                            ui.label(RichText::new(&night).monospace().size(12.0).color(p.faint));
                        });
                    ui.add_space(6.0);
                    egui::CollapsingHeader::new(RichText::new("How to use the harness").size(13.5).color(p.muted))
                        .id_salt("harness_help")
                        .default_open(false)
                        .show(ui, |ui| self.harness_guide(ui, false));
                    ui.add_space(10.0);
                    if b.version_too_new {
                        // Your plan's rule (R-M1-7): don't read a newer protocol silently. The
                        // person can still choose to, knowing a file format may have changed.
                        let anyway = self.read_anyway.contains(&pid);
                        Frame::new().fill(p.warning.gamma_multiply(0.15)).corner_radius(p.cr(10)).inner_margin(12).show(ui, |ui| {
                            ui.set_width(w - 24.0);
                            ui.label(RichText::new(format!(
                                "This workspace uses protocol {}, newer than the {} this board was made for. Something it reads may have changed, so what it shows could be incomplete.",
                                b.version, PROTOCOL_PIN
                            )).color(p.text));
                            if !anyway && ui.button("Read it anyway").clicked() {
                                self.read_anyway.insert(pid);
                            }
                        });
                        if !anyway {
                            return;
                        }
                        ui.add_space(10.0);
                    }
                    if let Some(a) = &b.andon {
                        Frame::new().fill(p.error.gamma_multiply(0.12)).stroke(Stroke::new(1.0, p.error.gamma_multiply(0.4))).corner_radius(p.cr(10)).inner_margin(12).show(ui, |ui| {
                            ui.set_width(w - 24.0);
                            ui.label(RichText::new(format!("Andon raised: {a}")).color(p.error).strong());
                            ui.label(RichText::new("Only you can clear it, with andon.sh clear.").size(12.5).color(p.muted));
                        });
                        ui.add_space(10.0);
                    }

                    let half = (w - 14.0) / 2.0;
                    ui.horizontal_top(|ui| {
                        // Waiting on you.
                        ui.vertical(|ui| {
                            ui.set_width(half);
                            self.card_frame().show(ui, |ui| {
                                ui.set_width(half - 28.0);
                                let waiting = b.waiting_on_you();
                                self.section_title(
                                    ui,
                                    &format!("Waiting on you · {}", waiting.len()),
                                    "Cards that need your decision. review: done and checked; right-click to see the changes and copy the merge or reject command. blocked, hold, need-feedback: read the card's notes.",
                                );
                                if waiting.is_empty() {
                                    ui.label(RichText::new("Nothing needs you right now.").color(p.muted));
                                }
                                for c in waiting {
                                    let id = c.id.clone();
                                    let resp = ui.horizontal(|ui| {
                                        self.chip(ui, &c.status, self.status_color(&c.status)).on_hover_text(Self::status_help(&c.status));
                                        if ui.link(RichText::new(&c.id).strong()).on_hover_text("Open the card").clicked() {
                                            actions.push(Action::OpenVsCode(c.path.to_string_lossy().to_string()));
                                        }
                                        ui.add(egui::Label::new(RichText::new(&c.title).color(p.text)).truncate());
                                    })
                                    .response
                                    .interact(Sense::click())
                                    .on_hover_text("Right-click for review, merge and reject");
                                    let review = c.status == "review";
                                    resp.context_menu(|ui| {
                                        if ui.button("Review its changes").clicked() {
                                            actions.push(Action::RunHarness(format!("sh .apsolut-agents/scripts/worktree.sh review {id}")));
                                            ui.close();
                                        }
                                        if review {
                                            if ui.button("Copy merge command").on_hover_text("Merging is yours to run").clicked() {
                                                actions.push(Action::CopyText(format!("sh .apsolut-agents/scripts/worktree.sh done {id} --merge")));
                                                ui.close();
                                            }
                                            if ui.button("Copy reject command").clicked() {
                                                actions.push(Action::CopyText(format!("sh .apsolut-agents/scripts/worktree.sh done {id} --reject \"<why>\"")));
                                                ui.close();
                                            }
                                        }
                                        if ui.button("Open the card").clicked() {
                                            actions.push(Action::OpenVsCode(c.path.to_string_lossy().to_string()));
                                            ui.close();
                                        }
                                    });
                                }
                            });
                        });
                        ui.add_space(14.0);
                        // Lanes.
                        ui.vertical(|ui| {
                            ui.set_width(half);
                            self.card_frame().show(ui, |ui| {
                                ui.set_width(half - 28.0);
                                self.section_title(
                                    ui,
                                    &format!("Lanes · {}", b.lanes.len()),
                                    "A lane is one agent's night run. working: running now. done: the night ended (the reason is shown). idle: hasn't run this night. blocked: the Andon stopped it.",
                                );
                                if b.lanes.is_empty() {
                                    ui.label(RichText::new("No lane has run yet.").color(p.muted));
                                }
                                for l in &b.lanes {
                                    ui.horizontal(|ui| {
                                        let (label, col) = if b.andon.is_some() && l.running {
                                            ("blocked", p.error)
                                        } else if l.running {
                                            ("working", p.primary)
                                        } else if l.ended.is_some() {
                                            ("done", p.success)
                                        } else {
                                            ("idle", p.muted)
                                        };
                                        if l.running {
                                            let (r, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                                            icons::spinner(ui.painter(), r.center(), 4.5, ui.input(|i| i.time), col);
                                        }
                                        ui.label(RichText::new(&l.agent).strong());
                                        self.chip(ui, label, col);
                                    });
                                    if !l.last_tick.is_empty() {
                                        ui.add(egui::Label::new(RichText::new(&l.last_tick).size(12.5).color(p.muted)).truncate());
                                    }
                                    if let Some(e) = &l.ended {
                                        ui.add(egui::Label::new(RichText::new(e).size(12.0).color(p.faint)).truncate());
                                    }
                                    ui.add_space(4.0);
                                }
                            });
                        });
                    });
                    ui.add_space(14.0);

                    // Cards.
                    self.card_frame().show(ui, |ui| {
                        ui.set_width(w - 28.0);
                        self.section_title(
                            ui,
                            &format!("Cards · {}", b.cards.len()),
                            "Every task file in .apsolut-agents/work. Click an id to open the card. A coloured id is being worked on right now. Hover a status to see what it means.",
                        );
                        egui::Grid::new("cards").num_columns(6).spacing(vec2(14.0, 7.0)).striped(true).show(ui, |ui| {
                            for h in ["Card", "Status", "Owner", "Risk", "Verified", "Title"] {
                                ui.label(RichText::new(h).size(12.0).color(p.muted));
                            }
                            ui.end_row();
                            for c in &b.cards {
                                let mut id = RichText::new(&c.id).strong();
                                if c.claimed {
                                    id = id.color(p.primary);
                                }
                                if ui.link(id).on_hover_text(if c.claimed { "Claimed by a lane" } else { "Open the card" }).clicked() {
                                    actions.push(Action::OpenVsCode(c.path.to_string_lossy().to_string()));
                                }
                                self.chip(ui, if c.status.is_empty() { "?" } else { &c.status }, self.status_color(&c.status)).on_hover_text(Self::status_help(&c.status));
                                ui.label(RichText::new(&c.owner).size(13.0));
                                ui.label(RichText::new(c.risk.trim_matches(['[', ']'])).size(12.5).color(p.muted));
                                ui.label(RichText::new(if c.verified == "null" { "" } else { &c.verified }).size(12.5).color(p.muted));
                                ui.add(egui::Label::new(RichText::new(&c.title).size(13.0)).truncate());
                                ui.end_row();
                            }
                        });
                    });
                    ui.add_space(14.0);

                    // Trail tail.
                    self.card_frame().show(ui, |ui| {
                        ui.set_width(w - 28.0);
                        self.section_title(
                            ui,
                            "Trail",
                            "The latest night's decision log (runs/trail-<date>.tsv), newest first: what each lane decided, why, and the result.",
                        );
                        if b.trail.is_empty() {
                            ui.label(RichText::new("No trail yet.").color(p.muted));
                        }
                        egui::Grid::new("trail").num_columns(5).spacing(vec2(12.0, 5.0)).show(ui, |ui| {
                            for r in b.trail.iter().rev() {
                                let time = r.ts.get(11..16).unwrap_or(&r.ts).to_string();
                                ui.label(RichText::new(time).monospace().size(12.0).color(p.faint));
                                ui.label(RichText::new(&r.lane).size(12.5));
                                ui.label(RichText::new(&r.phase).size(12.5).color(p.muted));
                                ui.add(egui::Label::new(RichText::new(&r.decision).size(12.5)).truncate());
                                let col = if r.result.starts_with("green") { p.success } else if r.result.starts_with("red") { p.error } else { p.muted };
                                ui.add(egui::Label::new(RichText::new(&r.result).size(12.0).color(col)).truncate());
                                ui.end_row();
                            }
                        });
                    });
                    ui.add_space(30.0);
                });
            });
        });
    }
}
