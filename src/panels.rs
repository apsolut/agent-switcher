//! The project details card (top right), the Changes panel and the Terminal drawer.

use crate::app::{Action, App, Popup, RightTab};
use crate::icons::{self, Icon};
use crate::theme;
use crate::ui::trunc;
use eframe::egui::{self, pos2, vec2, Align, Align2, FontId, Frame, Id, Key, Layout, Margin, Rect, RichText, Sense, Stroke};

impl App {
    pub fn details_popover(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let p = self.palette;
        let screen = ctx.content_rect();
        let w = 280.0;
        let right_edge = if self.show_changes { screen.right() - 10.0 } else { screen.right() - 10.0 };
        let pos = pos2(right_edge - w, screen.top() + 52.0);
        let project = self.current_project().cloned();
        let git = self.git.clone();
        let frame = Frame::new()
            .fill(p.popover)
            .stroke(Stroke::new(1.0, p.popover_border))
            .corner_radius(p.cr(12))
            .inner_margin(Margin::symmetric(6, 6));
        egui::Area::new(Id::new("details"))
            .order(egui::Order::Middle)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                frame.show(ui, |ui| {
                    ui.set_width(w - 12.0);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    let rw = w - 12.0;
                    // Machine row with "open folder".
                    let (r, _) = ui.allocate_exact_size(vec2(rw, 32.0), Sense::hover());
                    let c = r.center().y;
                    icons::draw(ui.painter(), Rect::from_center_size(pos2(r.left() + 20.0, c), vec2(16.0, 16.0)), Icon::Server, p.muted);
                    ui.painter().text(pos2(r.left() + 40.0, c), Align2::LEFT_CENTER, &self.machine, FontId::proportional(14.0), p.text);
                    if let Some(pr) = &project {
                        let fr = Rect::from_center_size(pos2(r.right() - 52.0, c), vec2(24.0, 24.0));
                        if crate::ui::icon_at(ui, fr, Id::new("dt_folder"), Icon::Folder, &p, false).on_hover_text(&pr.path).clicked() {
                            actions.push(Action::OpenFolder(pr.path.clone()));
                        }
                    }
                    icons::draw(ui.painter(), Rect::from_center_size(pos2(r.right() - 18.0, c), vec2(13.0, 13.0)), Icon::ChevronDown, p.muted);

                    match &project {
                        None => {
                            let (r, _) = ui.allocate_exact_size(vec2(rw, 32.0), Sense::hover());
                            ui.painter().text(pos2(r.left() + 14.0, r.center().y), Align2::LEFT_CENTER, "Choose a project to see its tools", FontId::proportional(13.0), p.muted);
                        }
                        Some(pr) => {
                            if self.menu_row(ui, Some(Icon::Code), "Open in VS Code", "", false, rw).clicked() {
                                actions.push(Action::OpenVsCode(pr.path.clone()));
                            }
                            for (i, s) in pr.scripts.iter().enumerate() {
                                let resp = self.menu_row(ui, Some(Icon::Play), &s.name, "", false, rw).on_hover_text(&s.command);
                                if resp.clicked() {
                                    actions.push(Action::RunInTerminal(s.command.clone()));
                                }
                                resp.context_menu(|ui| {
                                    if ui.button("Remove script").clicked() {
                                        actions.push(Action::RemoveScript(i));
                                        ui.close();
                                    }
                                });
                            }
                            let ar = self.menu_row(ui, Some(Icon::Plus), "Add project script", "", false, rw);
                            if ar.clicked() {
                                actions.push(Action::OpenPopup(Popup::AddScript, pos2(ar.rect.right(), ar.rect.bottom() + 4.0)));
                            }
                            ui.add_space(6.0);
                            let (lr, _) = ui.allocate_exact_size(vec2(rw, 1.0), Sense::hover());
                            ui.painter().line_segment([lr.left_center(), lr.right_center()], Stroke::new(1.0, p.popover_border));
                            ui.add_space(6.0);
                            let repo = git.as_ref().filter(|(d, _)| *d == pr.path).map(|(_, g)| g.clone());
                            match repo {
                                Some(g) if g.is_repo => {
                                    let label = format!("{}  ·  {} changed", g.branch, g.files.len());
                                    if self.menu_row(ui, Some(Icon::Branch), &label, &g.ahead_behind, false, rw).on_hover_text("Show changes").clicked() {
                                        self.show_changes = true;
                                        actions.push(Action::RefreshGit);
                                    }
                                }
                                Some(_) => {
                                    if self.menu_row(ui, Some(Icon::GitInit), "Initialize Git", "", false, rw).clicked() {
                                        actions.push(Action::GitInit(pr.path.clone()));
                                    }
                                }
                                None => {
                                    if self.git_rx.is_none() && self.git.as_ref().map(|(d, _)| *d != pr.path).unwrap_or(true) {
                                        actions.push(Action::RefreshGit);
                                    }
                                    if self.menu_row(ui, Some(Icon::GitInit), "Initialize Git", "", false, rw).clicked() {
                                        actions.push(Action::GitInit(pr.path.clone()));
                                    }
                                }
                            }
                        }
                    }
                });
            });
    }

    /// The right panel: "Prompts" (what was sent, and the queue) before "Changes".
    pub fn side_panel(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let p = self.palette;
        ui.add_space(8.0);
        let queued = match self.route {
            crate::app::Route::Thread(id) => self.queued.get(&id).map(|q| q.len()).unwrap_or(0),
            _ => 0,
        };
        let changed = self.git.as_ref().map(|(_, g)| g.files.len()).unwrap_or(0);
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            for (tab, label) in [
                (RightTab::Prompts, if queued > 0 { format!("Prompts · {queued} queued") } else { "Prompts".to_string() }),
                (RightTab::Changes, if changed > 0 { format!("Changes · {changed}") } else { "Changes".to_string() }),
            ] {
                let on = self.right_tab == tab;
                let b = egui::Button::new(RichText::new(label).font(if on { theme::semibold(14.0) } else { FontId::proportional(14.0) }).color(if on { p.heading } else { p.muted }))
                    .fill(if on { p.selected } else { egui::Color32::TRANSPARENT })
                    .corner_radius(p.cr(8));
                if ui.add(b).clicked() {
                    self.right_tab = tab;
                    if tab == RightTab::Changes {
                        actions.push(Action::RefreshGit);
                    }
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(8.0);
                if icons::button(ui, Icon::Close, 26.0, p.muted, p.hover, None).on_hover_text("Close").clicked() {
                    self.show_changes = false;
                }
            });
        });
        ui.add_space(2.0);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
        ui.painter().line_segment([r.left_center(), r.right_center()], Stroke::new(1.0, p.sidebar_border));
        match self.right_tab {
            RightTab::Prompts => self.prompts_tab(ui, actions),
            RightTab::Changes => self.changes_panel(ui, actions),
        }
    }

    /// The prompts sent in this thread (newest first, with the model they went to), the queue,
    /// or, with no thread open, recent prompts across the project's threads.
    fn prompts_tab(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let p = self.palette;
        let thread_id = match self.route {
            crate::app::Route::Thread(id) => Some(id),
            _ => None,
        };
        // (thread id, thread title, message index, message)
        let mut rows: Vec<(u64, String, usize, crate::model::Message)> = Vec::new();
        match thread_id {
            Some(id) => {
                if let Some(t) = self.store.thread(id) {
                    for (i, m) in t.messages.iter().enumerate().rev() {
                        if m.role == crate::model::Role::User {
                            rows.push((id, t.title.clone(), i, m.clone()));
                        }
                    }
                }
            }
            None => {
                let pid = self.current_project().map(|pr| pr.id);
                for t in self.store.threads.iter().filter(|t| !t.archived && (pid.is_none() || t.project == pid)) {
                    for (i, m) in t.messages.iter().enumerate() {
                        if m.role == crate::model::Role::User {
                            rows.push((t.id, t.title.clone(), i, m.clone()));
                        }
                    }
                }
                rows.sort_by(|a, b| b.3.at.cmp(&a.3.at));
                rows.truncate(50);
            }
        }
        egui::ScrollArea::vertical().id_salt("prompts").auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(6.0);
            if let Some(id) = thread_id {
                let n = self.queued.get(&id).map(|q| q.len()).unwrap_or(0);
                if n > 0 {
                    ui.horizontal(|ui| {
                        ui.add_space(12.0);
                        let what = if self.is_running(id) { "sent in order when the agent finishes" } else { "the agent is idle — send one now" };
                        ui.label(RichText::new(format!("Queued · {n}")).font(theme::semibold(13.5)).color(p.heading));
                        ui.label(RichText::new(what).size(12.0).color(p.faint));
                    });
                    Frame::new().inner_margin(Margin { left: 6, right: 8, top: 2, bottom: 6 }).show(ui, |ui| {
                        self.queue_rows(ui, id, "panel", actions);
                    });
                    ui.add_space(4.0);
                }
            }
            ui.horizontal(|ui| {
                ui.add_space(12.0);
                let title = if thread_id.is_some() { "Sent in this thread" } else { "Recent prompts" };
                ui.label(RichText::new(format!("{title} · {}", rows.len())).font(theme::semibold(13.5)).color(p.heading));
            });
            ui.add_space(4.0);
            if rows.is_empty() {
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    ui.label(RichText::new("Nothing sent yet.").color(p.muted));
                });
            }
            for (tid, title, idx, m) in rows {
                Frame::new().inner_margin(Margin { left: 6, right: 8, top: 0, bottom: 0 }).show(ui, |ui| {
                    let w = ui.available_width();
                    let resp = Frame::new()
                        .corner_radius(p.cr(8))
                        .inner_margin(Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            ui.set_width(w - 16.0);
                            let mut job = egui::text::LayoutJob::single_section(
                                if m.text.trim().is_empty() { "(attachments only)".to_string() } else { m.text.replace("**", "").replace('`', "") },
                                egui::TextFormat { font_id: FontId::proportional(13.5), color: p.text, ..Default::default() },
                            );
                            job.wrap.max_width = w - 16.0;
                            job.wrap.max_rows = 3;
                            job.wrap.overflow_character = Some('…');
                            ui.label(job);
                            let mut meta = Vec::new();
                            if thread_id.is_none() {
                                meta.push(format!("→ {title}"));
                            }
                            if !m.sent_with.is_empty() {
                                meta.push(if thread_id.is_none() { m.sent_with.clone() } else { format!("→ {}", m.sent_with) });
                            }
                            if !m.attachments.is_empty() {
                                meta.push(format!("{} attached", m.attachments.len()));
                            }
                            meta.push(crate::model::ago(m.at));
                            ui.label(RichText::new(meta.join("  ·  ")).size(11.5).color(p.faint));
                        })
                        .response
                        .interact(Sense::click());
                    if resp.hovered() {
                        ui.painter().rect_filled(resp.rect, p.r(8.0), p.hover.gamma_multiply(0.6));
                    }
                    let resp = resp.on_hover_text("Click to find it in the conversation · right-click for more");
                    if resp.clicked() {
                        actions.push(Action::ScrollTo(tid, idx));
                    }
                    let (text, atts) = (m.text.clone(), m.attachments.clone());
                    resp.context_menu(|ui| {
                        if ui.button("Reuse in the message box").clicked() {
                            actions.push(Action::ReusePrompt(text.clone(), atts.clone()));
                            ui.close();
                        }
                        if ui.button("Send again").clicked() {
                            actions.push(Action::SendAgain(tid, text.clone(), atts.clone()));
                            ui.close();
                        }
                        if ui.button("Copy text").clicked() {
                            actions.push(Action::CopyText(text.clone()));
                            ui.close();
                        }
                        if ui.button("Show in conversation").clicked() {
                            actions.push(Action::ScrollTo(tid, idx));
                            ui.close();
                        }
                    });
                });
            }
            ui.add_space(12.0);
        });
    }

    pub fn changes_panel(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let p = self.palette;
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            ui.label(RichText::new("Changes").font(theme::semibold(15.0)).color(p.heading));
            if let Some((_, g)) = &self.git {
                if g.is_repo {
                    ui.label(RichText::new(&g.branch).size(12.5).color(p.muted));
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(8.0);
                if icons::button(ui, Icon::Refresh, 26.0, p.muted, p.hover, None).on_hover_text("Refresh").clicked() {
                    actions.push(Action::RefreshGit);
                }
                if self.git_rx.is_some() {
                    let (r, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                    icons::spinner(ui.painter(), r.center(), 5.0, ui.input(|i| i.time), p.primary);
                }
            });
        });
        ui.add_space(6.0);
        let project = self.current_project().cloned();
        let Some(pr) = project else {
            ui.horizontal(|ui| {
                ui.add_space(12.0);
                ui.label(RichText::new("Choose a project to see its changes.").color(p.muted));
            });
            return;
        };
        let g = match &self.git {
            Some((d, g)) if *d == pr.path => g.clone(),
            _ => {
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    ui.label(RichText::new("Reading Git status…").color(p.muted));
                });
                return;
            }
        };
        if !g.is_repo {
            ui.horizontal(|ui| {
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("This project isn't a Git repository.").color(p.muted));
                    ui.add_space(6.0);
                    if ui.add(egui::Button::new("Initialize Git").fill(p.hover)).clicked() {
                        actions.push(Action::GitInit(pr.path.clone()));
                    }
                });
            });
            return;
        }
        if let Some(e) = &g.error {
            ui.horizontal(|ui| {
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new(format!("Git repository on {}, but Git couldn't read it:", g.branch)).color(p.muted));
                    ui.add(egui::Label::new(RichText::new(e).monospace().size(12.0).color(p.error)).wrap());
                });
            });
            return;
        }
        if g.files.is_empty() {
            ui.horizontal(|ui| {
                ui.add_space(12.0);
                ui.label(RichText::new("No changes. The working tree is clean.").color(p.muted));
            });
            return;
        }
        let total_add: u32 = g.files.iter().filter_map(|f| f.added).sum();
        let total_del: u32 = g.files.iter().filter_map(|f| f.removed).sum();
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            ui.label(RichText::new(format!("{} files", g.files.len())).size(12.5).color(p.muted));
            ui.label(RichText::new(format!("+{total_add}")).size(12.5).color(p.success));
            ui.label(RichText::new(format!("−{total_del}")).size(12.5).color(p.error));
        });
        ui.add_space(4.0);
        egui::ScrollArea::vertical().id_salt("changes").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (i, f) in g.files.iter().enumerate() {
                let (outer, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
                let r = outer.shrink2(vec2(6.0, 1.0));
                let sel = self.diff_sel == Some(i);
                if sel {
                    ui.painter().rect_filled(r, p.r(6.0), p.selected);
                } else if resp.hovered() {
                    ui.painter().rect_filled(r, p.r(6.0), p.hover);
                }
                let c = r.center().y;
                let st_col = match f.status.as_str() {
                    "??" | "A" => p.success,
                    "D" => p.error,
                    _ => p.warning,
                };
                ui.painter().text(pos2(r.left() + 8.0, c), Align2::LEFT_CENTER, if f.status == "??" { "U" } else { &f.status }, FontId::monospace(11.5), st_col);
                let mut right = r.right() - 8.0;
                if let Some(d) = f.removed {
                    let g2 = ui.painter().layout_no_wrap(format!("−{d}"), FontId::proportional(12.0), p.error);
                    right -= g2.size().x;
                    ui.painter().galley(pos2(right, c - g2.size().y / 2.0), g2, p.error);
                    right -= 6.0;
                }
                if let Some(a) = f.added {
                    let g2 = ui.painter().layout_no_wrap(format!("+{a}"), FontId::proportional(12.0), p.success);
                    right -= g2.size().x;
                    ui.painter().galley(pos2(right, c - g2.size().y / 2.0), g2, p.success);
                }
                let tg = trunc(ui, &f.path, FontId::proportional(13.0), p.text, right - r.left() - 40.0);
                ui.painter().galley(pos2(r.left() + 30.0, c - tg.size().y / 2.0), tg, p.text);
                if resp.clicked() {
                    actions.push(Action::SelectDiff(i));
                }
                if sel && !self.diff_text.is_empty() {
                    ui.add_space(4.0);
                    self.diff_view(ui);
                    ui.add_space(6.0);
                }
            }
        });
    }

    fn diff_view(&self, ui: &mut egui::Ui) {
        let p = self.palette;
        Frame::new()
            .fill(p.code_bg)
            .corner_radius(p.cr(8))
            .inner_margin(Margin::symmetric(0, 6))
            .outer_margin(Margin::symmetric(8, 0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 0.0;
                egui::ScrollArea::horizontal().id_salt("diffh").show(ui, |ui| {
                    ui.vertical(|ui| {
                        for line in self.diff_text.lines().take(3000) {
                            if line.starts_with("diff --git") || line.starts_with("index ") || line.starts_with("--- ") {
                                continue;
                            }
                            let (bg, fg) = if line.starts_with("+++") || line.starts_with("@@") {
                                (egui::Color32::TRANSPARENT, p.muted)
                            } else if line.starts_with('+') {
                                (p.add_bg, p.text)
                            } else if line.starts_with('-') {
                                (p.del_bg, p.text)
                            } else {
                                (egui::Color32::TRANSPARENT, p.text)
                            };
                            let g = ui.painter().layout_no_wrap(line.replace('\t', "    "), FontId::monospace(12.0), fg);
                            let w = (g.size().x + 20.0).max(ui.available_width());
                            let (r, _) = ui.allocate_exact_size(vec2(w, 17.0), Sense::hover());
                            if bg != egui::Color32::TRANSPARENT {
                                ui.painter().rect_filled(r, 0.0, bg);
                            }
                            ui.painter().galley(pos2(r.left() + 10.0, r.center().y - g.size().y / 2.0), g, fg);
                        }
                    });
                });
            });
    }

    pub fn terminal_panel(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let p = self.palette;
        let dir = self
            .current_project()
            .map(|pr| pr.path.clone())
            .unwrap_or_else(|| dirs::home_dir().map(|h| h.to_string_lossy().to_string()).unwrap_or_default());
        // Keep the drawer at its full height (a panel otherwise shrinks to what it drew).
        ui.set_min_height(ui.available_height());
        // Open the first tab when the drawer opens empty.
        if self.terms.is_empty() {
            actions.push(Action::TerminalNew(None));
        }
        ui.add_space(5.0);
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
            icons::draw(ui.painter(), r, Icon::Terminal, p.muted);
            ui.spacing_mut().item_spacing.x = 4.0;
            let mut close = None;
            for (i, t) in self.terms.iter().enumerate() {
                let on = i == self.active_term;
                let ended = t.exited.load(std::sync::atomic::Ordering::SeqCst);
                let label = if ended { format!("{} (ended)", t.title) } else { t.title.clone() };
                let b = egui::Button::new(RichText::new(label).size(12.5).color(if on { p.heading } else { p.muted }))
                    .fill(if on { p.selected } else { egui::Color32::TRANSPARENT })
                    .corner_radius(7);
                let resp = ui.add(b).on_hover_text(&t.cwd);
                if resp.clicked() {
                    actions.push(Action::TerminalSelect(i));
                }
                if resp.middle_clicked() {
                    close = Some(i);
                }
                if on && icons::button(ui, Icon::Close, 18.0, p.muted, p.hover, None).on_hover_text("Close this terminal").clicked() {
                    close = Some(i);
                }
            }
            if let Some(i) = close {
                actions.push(Action::TerminalClose(i));
            }
            let plus = icons::button(ui, Icon::Plus, 22.0, p.muted, p.hover, None).on_hover_text(format!("New terminal in {dir}"));
            if plus.clicked() {
                actions.push(Action::TerminalNew(None));
            }
            plus.context_menu(|ui| {
                for sh in ["pwsh", "powershell", "cmd", "bash"] {
                    if ui.button(format!("New {sh} terminal")).clicked() {
                        actions.push(Action::TerminalNew(Some(sh.to_string())));
                        ui.close();
                    }
                }
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(8.0);
                if icons::button(ui, Icon::ChevronDown, 24.0, p.muted, p.hover, None).on_hover_text("Hide the terminal (it keeps running)").clicked() {
                    self.show_terminal = false;
                }
                ui.label(RichText::new("Ctrl+C stops · right-click + for other shells").size(11.5).color(p.faint));
            });
        });
        ui.add_space(4.0);
        let rect = ui.available_rect_before_wrap().shrink2(vec2(8.0, 0.0));
        let rect = egui::Rect::from_min_max(rect.min, rect.max - vec2(0.0, 6.0));
        let id = Id::new("terminal_view");
        if std::mem::take(&mut self.focus_terminal) {
            ui.memory_mut(|m| m.request_focus(id));
        }
        let pal = p;
        if let Some(t) = self.terms.get_mut(self.active_term) {
            t.ui(ui, rect, id, &pal);
        }
        ui.allocate_rect(rect, Sense::hover());
    }
}
