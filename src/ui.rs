//! The window shell: sidebar, top bar with breadcrumb and panel toggles, window buttons,
//! and the overlays (dialogs, toasts, popups) drawn above everything.

use crate::app::{Action, App, Popup, Route};
use crate::icons::{self, Icon};
use crate::model::*;
use crate::theme::{self, Palette};
use eframe::egui::{
    self, pos2, text::LayoutJob, vec2, Align2, Color32, CursorIcon, FontId, Frame, Id, Rect, ResizeDirection, Sense,
    Stroke, StrokeKind, TextFormat, UiBuilder, ViewportCommand,
};
use std::sync::Arc;

pub const SIDEBAR_W: f32 = 256.0;
pub const TOPBAR_H: f32 = 40.0;

/// A single line of text cut with "…" to fit `max_w`.
pub fn trunc(ui: &egui::Ui, text: &str, font: FontId, color: Color32, max_w: f32) -> Arc<egui::Galley> {
    let mut job = LayoutJob::single_section(text.to_string(), TextFormat { font_id: font, color, ..Default::default() });
    job.wrap.max_width = max_w.max(10.0);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    job.wrap.overflow_character = Some('…');
    ui.painter().layout_job(job)
}

/// A clickable icon at an exact spot.
pub fn icon_at(ui: &mut egui::Ui, rect: Rect, id: Id, icon: Icon, p: &Palette, on: bool) -> egui::Response {
    let resp = ui.interact(rect, id, Sense::click());
    if on {
        ui.painter().rect_filled(rect, p.r(6.0), p.toggle_on);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, p.r(6.0), p.hover);
    }
    let color = if on || resp.hovered() { p.text } else { p.muted };
    icons::draw(ui.painter(), Rect::from_center_size(rect.center(), vec2(16.0, 16.0)), icon, color);
    resp
}

impl App {
    pub fn draw(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let p = self.palette;
        if self.sidebar_open {
            egui::Panel::left("sidebar")
                .exact_size(SIDEBAR_W)
                .resizable(false)
                .show_separator_line(false)
                .frame(Frame::new().fill(p.sidebar))
                .show(ui, |ui| self.sidebar(ui, actions));
        }
        egui::Panel::top("topbar")
            .exact_size(TOPBAR_H)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::new().fill(p.bg))
            .show(ui, |ui| self.topbar(ui, actions));
        if self.show_terminal {
            egui::Panel::bottom("terminal")
                .default_size(300.0)
                .size_range(160.0..=900.0)
                .resizable(true)
                .show_separator_line(true)
                .frame(Frame::new().fill(p.bg).stroke(Stroke::new(1.0, p.sidebar_border)))
                .show(ui, |ui| self.terminal_panel(ui, actions));
        }
        if self.show_changes {
            egui::Panel::right("changes")
                .default_size(440.0)
                .size_range(300.0..=900.0)
                .resizable(true)
                .show_separator_line(true)
                .frame(Frame::new().fill(p.bg))
                .show(ui, |ui| self.side_panel(ui, actions));
        }
        egui::CentralPanel::no_frame()
            .frame(Frame::new().fill(p.bg))
            .show(ui, |ui| match self.route {
                Route::NewThread => self.new_thread_view(ui, actions),
                Route::Thread(id) => self.thread_view(ui, id, actions),
                Route::Settings => self.settings_view(ui, actions),
                Route::Board(pid) => self.board_view(ui, pid, actions),
                Route::Usage => self.usage_view(ui, actions),
            });

        // The thin line between sidebar and content.
        if self.sidebar_open {
            let r = ui.ctx().content_rect();
            ui.ctx().layer_painter(egui::LayerId::background()).line_segment(
                [pos2(SIDEBAR_W - 0.5, r.top()), pos2(SIDEBAR_W - 0.5, r.bottom())],
                Stroke::new(1.0, p.sidebar_border),
            );
        }

        let ctx = ui.ctx().clone();
        if self.show_details && matches!(self.route, Route::NewThread | Route::Thread(_)) {
            self.details_popover(&ctx, actions);
        }
        self.popups(&ctx, actions);
        self.dialogs(&ctx, actions);
        if ctx.input(|i| !i.raw.hovered_files.is_empty()) && matches!(self.route, Route::NewThread | Route::Thread(_)) {
            let screen = ctx.content_rect();
            ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::new("drop")))
                .rect_filled(screen, 0.0, p.bg.gamma_multiply(0.85));
            ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::new("drop_t"))).text(
                screen.center(),
                Align2::CENTER_CENTER,
                "Drop files to attach them",
                theme::semibold(22.0),
                p.heading,
            );
        }
        self.toast_overlay(&ctx);
        self.resize_edges(&ctx, actions);
    }

    // ---------------- sidebar ----------------

    fn sidebar(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let p = self.palette;
        let full = ui.max_rect();
        let x0 = full.left();

        // Row 1: toggle, name, back/forward. The empty space drags the window.
        let r1 = Rect::from_min_size(full.min, vec2(full.width(), TOPBAR_H));
        let drag = ui.interact(r1, Id::new("sb_drag"), Sense::click_and_drag());
        if drag.drag_started() {
            actions.push(Action::Window(ViewportCommand::StartDrag));
        }
        if drag.double_clicked() {
            let max = ui.input(|i| i.viewport().maximized.unwrap_or(false));
            actions.push(Action::Window(ViewportCommand::Maximized(!max)));
        }
        let c = r1.center().y;
        if icon_at(ui, Rect::from_center_size(pos2(x0 + 27.0, c), vec2(26.0, 26.0)), Id::new("sb_toggle"), Icon::SidebarToggle, &p, false)
            .on_hover_text("Toggle main sidebar")
            .clicked()
        {
            self.sidebar_open = false;
        }
        let painter = ui.painter();
        let g1 = painter.layout_no_wrap("Agent".into(), theme::semibold(14.5), p.heading);
        let w1 = g1.size().x;
        painter.galley(pos2(x0 + 52.0, c - g1.size().y / 2.0), g1, p.heading);
        let r2 = painter.text(pos2(x0 + 52.0 + w1 + 3.5, c), Align2::LEFT_CENTER, "Switchyard", FontId::proportional(14.5), p.text);
        let back_on = !self.back.is_empty();
        let fwd_on = !self.fwd.is_empty();
        let ax = (r2.right() + 20.0).max(x0 + 125.0);
        let rb = ui.interact(Rect::from_center_size(pos2(ax, c), vec2(24.0, 24.0)), Id::new("sb_back"), Sense::click());
        let rf = ui.interact(Rect::from_center_size(pos2(ax + 28.0, c), vec2(24.0, 24.0)), Id::new("sb_fwd"), Sense::click());
        for (resp, icon, on) in [(&rb, Icon::ArrowLeft, back_on), (&rf, Icon::ArrowRight, fwd_on)] {
            if on && resp.hovered() {
                ui.painter().rect_filled(resp.rect, p.r(6.0), p.hover);
            }
            let col = if on { p.muted } else { p.faint };
            icons::draw(ui.painter(), Rect::from_center_size(resp.rect.center(), vec2(15.0, 15.0)), icon, col);
        }
        if rb.on_hover_text("Back").clicked() && back_on {
            actions.push(Action::Back);
        }
        if rf.on_hover_text("Forward").clicked() && fwd_on {
            actions.push(Action::Forward);
        }

        // Row 2: search + filter / add project / new thread.
        let r2 = Rect::from_min_size(pos2(x0, full.top() + TOPBAR_H + 4.0), vec2(full.width(), 40.0));
        let c2 = r2.center().y;
        let search_rect = Rect::from_min_max(pos2(x0 + 10.0, c2 - 14.0), pos2(x0 + 160.0, c2 + 14.0));
        icons::draw(ui.painter(), Rect::from_center_size(pos2(x0 + 24.0, c2), vec2(16.0, 16.0)), Icon::Search, p.muted);
        let mut child = ui.new_child(UiBuilder::new().max_rect(Rect::from_min_max(pos2(x0 + 38.0, c2 - 11.0), search_rect.max - vec2(0.0, 3.0))));
        let te = egui::TextEdit::singleline(&mut self.search)
            .hint_text(egui::RichText::new("Search").color(p.text).size(14.5))
            .frame(Frame::NONE)
            .font(FontId::proportional(14.5))
            .desired_width(search_rect.width() - 30.0);
        let tr = child.add(te);
        if tr.changed() {
            self.settled_open = !self.search.is_empty() || self.settled_open;
        }
        let fon = self.filter_project.is_some();
        let rfil = icon_at(ui, Rect::from_center_size(pos2(x0 + 177.0, c2), vec2(26.0, 26.0)), Id::new("sb_filter"), Icon::Filter, &p, fon);
        if rfil.clicked() {
            actions.push(Action::OpenPopup(Popup::ProjectFilter, rfil.rect.left_bottom() + vec2(0.0, 4.0)));
        }
        rfil.on_hover_text("Filter threads by project");
        if icon_at(ui, Rect::from_center_size(pos2(x0 + 205.0, c2), vec2(26.0, 26.0)), Id::new("sb_addp"), Icon::FolderPlus, &p, false)
            .on_hover_text("Add project")
            .clicked()
        {
            actions.push(Action::AddProject);
        }
        if icon_at(ui, Rect::from_center_size(pos2(x0 + 233.0, c2), vec2(26.0, 26.0)), Id::new("sb_new"), Icon::SquarePen, &p, false)
            .on_hover_text("New thread")
            .clicked()
        {
            actions.push(Action::NewThreadIn(self.draft_project));
        }

        // Bottom: footer icons and the Settled shelf.
        let footer_h = 44.0;
        let settled: Vec<u64> = self.visible_threads(true);
        let shelf_h = 34.0;
        let list_open_h = if self.settled_open && !settled.is_empty() { (settled.len() as f32 * 30.0 + 6.0).min(full.height() * 0.35) } else { 0.0 };
        let footer = Rect::from_min_max(pos2(x0, full.bottom() - footer_h), full.max);
        let shelf = Rect::from_min_max(pos2(x0, footer.top() - shelf_h), pos2(full.right(), footer.top()));
        let settled_list = Rect::from_min_max(pos2(x0, shelf.top() - list_open_h), pos2(full.right(), shelf.top()));
        let list = Rect::from_min_max(pos2(x0, r2.bottom() + 4.0), pos2(full.right(), settled_list.top()));

        // Active threads and boards.
        let mut list_ui = ui.new_child(UiBuilder::new().max_rect(list));
        egui::ScrollArea::vertical()
            .id_salt("sb_list")
            .auto_shrink([false, false])
            .show(&mut list_ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                self.thread_groups(ui, actions);
                self.board_rows(ui, actions);
            });

        if list_open_h > 0.0 {
            let mut sl = ui.new_child(UiBuilder::new().max_rect(settled_list));
            egui::ScrollArea::vertical().id_salt("sb_settled").auto_shrink([false, false]).show(&mut sl, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for id in &settled {
                    if let Some(t) = self.store.thread(*id).cloned() {
                        self.thread_row(ui, &t, actions, true);
                    }
                }
            });
        }

        // Settled shelf row.
        let sr = Rect::from_min_max(pos2(x0 + 8.0, shelf.top() + 2.0), pos2(full.right() - 8.0, shelf.bottom() - 2.0));
        let sresp = ui.interact(sr, Id::new("sb_shelf"), Sense::click());
        if sresp.hovered() {
            ui.painter().rect_filled(sr, p.r(6.0), p.hover);
        }
        if sresp.clicked() {
            self.settled_open = !self.settled_open;
        }
        let sc = sr.center().y;
        ui.painter().text(pos2(x0 + 18.0, sc), Align2::LEFT_CENTER, "Settled", FontId::proportional(13.0), p.text);
        ui.painter().text(pos2(full.right() - 39.0, sc), Align2::RIGHT_CENTER, settled.len().to_string(), FontId::proportional(13.0), p.muted);
        icons::draw(
            ui.painter(),
            Rect::from_center_size(pos2(full.right() - 25.0, sc), vec2(12.0, 12.0)),
            if self.settled_open { Icon::ChevronDown } else { Icon::ChevronRight },
            p.muted,
        );

        // Footer icons.
        let fc = footer.center().y;
        if icon_at(ui, Rect::from_center_size(pos2(x0 + 24.0, fc), vec2(28.0, 28.0)), Id::new("ft_set"), Icon::Settings, &p, self.route == Route::Settings)
            .on_hover_text("Settings")
            .clicked()
        {
            actions.push(Action::Go(Route::Settings));
        }
        let board_target = self
            .current_project()
            .map(|pr| pr.id)
            .filter(|id| self.board_summaries.contains_key(id))
            .or_else(|| self.board_summaries.keys().next().copied());
        let on_board = matches!(self.route, Route::Board(_));
        let br = icon_at(ui, Rect::from_center_size(pos2(x0 + 60.0, fc), vec2(28.0, 28.0)), Id::new("ft_board"), Icon::Branch, &p, on_board);
        if br.clicked() {
            match board_target {
                Some(pid) => actions.push(Action::Go(Route::Board(pid))),
                None => {
                    self.settings_section = crate::app::SettingsSection::Harness;
                    actions.push(Action::Go(Route::Settings));
                }
            }
        }
        br.on_hover_text("Harness board");
        if icon_at(ui, Rect::from_center_size(pos2(x0 + 96.0, fc), vec2(28.0, 28.0)), Id::new("ft_usage"), Icon::Chart, &p, self.route == Route::Usage)
            .on_hover_text("Usage")
            .clicked()
        {
            actions.push(Action::Go(Route::Usage));
        }
        let ur = Rect::from_center_size(pos2(x0 + 231.0, fc), vec2(30.0, 30.0));
        let uresp = ui.interact(ur, Id::new("ft_about"), Sense::click());
        ui.painter().circle_filled(ur.center(), 15.0, if uresp.hovered() { p.selected } else { p.hover });
        icons::draw(ui.painter(), Rect::from_center_size(ur.center(), vec2(17.0, 17.0)), Icon::CircleUp, p.text);
        if uresp.on_hover_text("About this app").clicked() {
            actions.push(Action::OpenPopup(Popup::About, pos2(x0 + 12.0, footer.top() - 8.0)));
        }
    }

    /// Thread ids for the sidebar: active ones, or the settled ones when `settled` is true.
    pub fn visible_threads(&self, settled: bool) -> Vec<u64> {
        let q = self.search.to_lowercase();
        let mut v: Vec<&Thread> = self
            .store
            .threads
            .iter()
            .filter(|t| !t.archived)
            .filter(|t| self.store.is_settled(t) == settled || (settled && false))
            .filter(|t| self.filter_project.map(|f| t.project == Some(f)).unwrap_or(true))
            .filter(|t| q.is_empty() || t.title.to_lowercase().contains(&q))
            .collect();
        match self.store.settings.thread_sort {
            SortOrder::UpdatedAt => v.sort_by(|a, b| b.updated.cmp(&a.updated)),
            SortOrder::CreatedAt => v.sort_by(|a, b| b.created.cmp(&a.created)),
            SortOrder::Name => v.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase())),
        }
        v.into_iter().map(|t| t.id).collect()
    }

    fn section_label(&self, ui: &mut egui::Ui, text: &str) {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
        ui.painter().text(pos2(r.left() + 18.0, r.center().y + 2.0), Align2::LEFT_CENTER, text, FontId::proportional(12.0), self.palette.muted);
    }

    fn thread_groups(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let p = self.palette;
        let active = self.visible_threads(false);
        let threads: Vec<Thread> = active.iter().filter_map(|id| self.store.thread(*id).cloned()).collect();
        if self.store.projects.is_empty() && threads.is_empty() {
            ui.add_space(18.0);
            ui.horizontal(|ui| {
                ui.add_space(18.0);
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("No projects yet").color(p.muted).size(13.0));
                    ui.add_space(6.0);
                    if ui.add(egui::Button::new("Add a project").fill(p.hover)).clicked() {
                        actions.push(Action::AddProject);
                    }
                });
            });
            return;
        }
        let pinned: Vec<&Thread> = threads.iter().filter(|t| t.pinned).collect();
        if !pinned.is_empty() {
            self.section_label(ui, "Pinned");
            for t in pinned {
                self.thread_row(ui, t, actions, false);
            }
            ui.add_space(6.0);
        }
        // Group the rest by project, projects ordered like the setting says.
        let mut projects: Vec<Project> = self.store.projects.clone();
        match self.store.settings.project_sort {
            SortOrder::UpdatedAt => projects.sort_by(|a, b| b.pinned.cmp(&a.pinned).then(b.updated.cmp(&a.updated))),
            SortOrder::CreatedAt => projects.sort_by(|a, b| b.pinned.cmp(&a.pinned).then(b.created.cmp(&a.created))),
            SortOrder::Name => projects.sort_by(|a, b| b.pinned.cmp(&a.pinned).then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))),
        }
        // Every project is listed, even before its first chat (click it to start one).
        // While searching or filtering, only projects with matching threads.
        let narrowing = !self.search.is_empty() || self.filter_project.is_some();
        let mut groups: Vec<(Option<Project>, Vec<&Thread>)> = Vec::new();
        for pr in projects {
            let ts: Vec<&Thread> = threads.iter().filter(|t| !t.pinned && t.project == Some(pr.id)).collect();
            if !ts.is_empty() || (!narrowing && self.filter_project.is_none()) {
                groups.push((Some(pr), ts));
            }
        }
        let loose: Vec<&Thread> = threads
            .iter()
            .filter(|t| !t.pinned && self.store.project(t.project).is_none())
            .collect();
        if !loose.is_empty() {
            groups.push((None, loose));
        }
        for (pr, ts) in groups {
            self.group_header(ui, pr.as_ref(), actions);
            for t in ts {
                self.thread_row(ui, t, actions, false);
            }
            ui.add_space(8.0);
        }
    }

    fn group_header(&mut self, ui: &mut egui::Ui, pr: Option<&Project>, actions: &mut Vec<Action>) {
        let p = self.palette;
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
        let name = pr.map(|x| x.name.clone()).unwrap_or_else(|| "No project".into());
        let c = r.center().y;
        if let Some(pr) = pr {
            icons::avatar(ui.painter(), Rect::from_center_size(pos2(r.left() + 24.0, c), vec2(14.0, 14.0)), &pr.name);
        } else {
            icons::draw(ui.painter(), Rect::from_center_size(pos2(r.left() + 24.0, c), vec2(14.0, 14.0)), Icon::Folder, p.muted);
        }
        let g = trunc(ui, &name, theme::semibold(12.5), p.muted, r.width() - 90.0);
        ui.painter().galley(pos2(r.left() + 38.0, c - g.size().y / 2.0), g, p.muted);
        let pid = pr.map(|x| x.id);
        if resp.hovered() || resp.context_menu_opened() {
            let plus = Rect::from_center_size(pos2(r.right() - 22.0, c), vec2(22.0, 22.0));
            if icon_at(ui, plus, Id::new(("grp_new", pid)), Icon::Plus, &p, false).on_hover_text(format!("New thread in {name}")).clicked() {
                actions.push(Action::NewThreadIn(pid));
            }
        }
        if resp.clicked() {
            actions.push(Action::NewThreadIn(pid));
        }
        if let Some(pr) = pr {
            let path = pr.path.clone();
            let id = pr.id;
            let pinned = pr.pinned;
            resp.context_menu(|ui| {
                if ui.button("New thread").clicked() {
                    actions.push(Action::NewThreadIn(Some(id)));
                    ui.close();
                }
                if ui.button("Open in VS Code").clicked() {
                    actions.push(Action::OpenVsCode(path.clone()));
                    ui.close();
                }
                if ui.button("Open folder").clicked() {
                    actions.push(Action::OpenFolder(path.clone()));
                    ui.close();
                }
                if ui.button(if pinned { "Unpin project" } else { "Pin project" }).clicked() {
                    actions.push(Action::TogglePinProject(id));
                    ui.close();
                }
                ui.separator();
                if ui.button("Remove project").clicked() {
                    actions.push(Action::RemoveProject(id));
                    ui.close();
                }
            });
        }
    }

    pub fn thread_row(&mut self, ui: &mut egui::Ui, t: &Thread, actions: &mut Vec<Action>, settled: bool) {
        let p = self.palette;
        let w = ui.available_width();
        let (outer, resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click());
        let r = Rect::from_min_max(outer.min + vec2(8.0, 1.0), outer.max - vec2(8.0, 1.0));
        let selected = self.route == Route::Thread(t.id);
        if selected {
            ui.painter().rect_filled(r, p.r(6.0), p.selected);
            if p.accent_bar {
                // Instrument: the active row carries an inset signal rule.
                ui.painter().rect_filled(Rect::from_min_size(r.min, vec2(2.0, r.height())), 0.0, p.primary);
            }
        } else if resp.hovered() {
            ui.painter().rect_filled(r, p.r(6.0), p.hover);
        }
        let c = r.center().y;
        // Status at a glance: working spinner, done (unread) green, failed red.
        let dot = pos2(r.left() + 10.0, c);
        let waiting = self.pending.get(&t.id).map(|v| !v.is_empty()).unwrap_or(false);
        if waiting {
            // Waiting for you (blocked on an answer).
            let pulse = 0.6 + 0.4 * ((ui.input(|i| i.time) * 3.0).sin() as f32).abs();
            ui.painter().circle_filled(dot, 4.0, p.warning.gamma_multiply(pulse));
        } else if self.is_running(t.id) {
            icons::spinner(ui.painter(), dot, 4.5, ui.input(|i| i.time), p.primary);
        } else if t.unread && t.status == ThreadStatus::Completed {
            ui.painter().circle_filled(dot, 3.5, p.success);
        } else if t.unread && t.status == ThreadStatus::Failed {
            ui.painter().circle_filled(dot, 3.5, p.error);
        } else if t.pinned {
            icons::draw(ui.painter(), Rect::from_center_size(dot, vec2(11.0, 11.0)), Icon::Pin, p.faint);
        }
        let renaming = self.rename.as_ref().map(|(id, _)| *id == t.id).unwrap_or(false);
        if renaming {
            let mut child = ui.new_child(UiBuilder::new().max_rect(Rect::from_min_max(pos2(r.left() + 20.0, r.top() + 3.0), pos2(r.right() - 6.0, r.bottom() - 3.0))));
            let mut commit = false;
            let mut cancel = false;
            if let Some((_, text)) = &mut self.rename {
                let te = child.add(egui::TextEdit::singleline(text).font(FontId::proportional(13.5)).desired_width(r.width() - 30.0));
                te.request_focus();
                if child.input(|i| i.key_pressed(egui::Key::Enter)) {
                    commit = true;
                }
                if child.input(|i| i.key_pressed(egui::Key::Escape)) {
                    cancel = true;
                }
                if te.lost_focus() && !cancel {
                    commit = true;
                }
            }
            if commit {
                actions.push(Action::RenameCommit);
            } else if cancel {
                actions.push(Action::RenameCancel);
            }
            return;
        }
        let age = ago(t.updated);
        let ag = ui.painter().layout_no_wrap(age, FontId::proportional(12.0), p.faint);
        let title_color = if settled { p.muted } else { p.text };
        let g = trunc(ui, &t.title, FontId::proportional(13.5), title_color, r.width() - 34.0 - ag.size().x);
        ui.painter().galley(pos2(r.left() + 22.0, c - g.size().y / 2.0), g, title_color);
        ui.painter().galley(pos2(r.right() - 8.0 - ag.size().x, c - ag.size().y / 2.0), ag, p.faint);
        if resp.clicked() {
            actions.push(Action::Go(Route::Thread(t.id)));
        }
        if resp.double_clicked() {
            actions.push(Action::RenameStart(t.id));
        }
        let id = t.id;
        let pinned = t.pinned;
        let is_settled = self.store.is_settled(t);
        resp.context_menu(|ui| {
            if ui.button("Rename thread").clicked() {
                actions.push(Action::RenameStart(id));
                ui.close();
            }
            if ui.button(if pinned { "Unpin thread" } else { "Pin thread" }).clicked() {
                actions.push(Action::TogglePin(id));
                ui.close();
            }
            if ui.button(if is_settled { "Un-settle thread" } else { "Settle thread" }).clicked() {
                actions.push(if is_settled { Action::Unsettle(id) } else { Action::Settle(id) });
                ui.close();
            }
            if ui.button("Copy thread ID").clicked() {
                actions.push(Action::CopyText(format!("thread-{id}")));
                ui.close();
            }
            if ui.button("Archive thread").clicked() {
                actions.push(Action::Archive(id));
                ui.close();
            }
            ui.separator();
            if ui.button(egui::RichText::new("Delete").color(p.error)).clicked() {
                actions.push(Action::AskDelete(id));
                ui.close();
            }
        });
    }

    fn board_rows(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        if !self.store.settings.show_harness || self.board_summaries.is_empty() {
            return;
        }
        let p = self.palette;
        ui.add_space(4.0);
        self.section_label(ui, "Boards");
        let mut rows: Vec<(u64, String, (usize, usize, bool))> = self
            .board_summaries
            .iter()
            .filter_map(|(id, s)| self.store.project(Some(*id)).map(|pr| (*id, pr.name.clone(), *s)))
            .collect();
        rows.sort_by(|a, b| a.1.cmp(&b.1));
        for (pid, name, (waiting, running, andon)) in rows {
            let (outer, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
            let r = Rect::from_min_max(outer.min + vec2(8.0, 1.0), outer.max - vec2(8.0, 1.0));
            if self.route == Route::Board(pid) {
                ui.painter().rect_filled(r, p.r(6.0), p.selected);
            } else if resp.hovered() {
                ui.painter().rect_filled(r, p.r(6.0), p.hover);
            }
            let c = r.center().y;
            icons::draw(ui.painter(), Rect::from_center_size(pos2(r.left() + 11.0, c), vec2(13.0, 13.0)), Icon::Board, p.muted);
            let g = trunc(ui, &name, FontId::proportional(13.5), p.text, r.width() - 90.0);
            ui.painter().galley(pos2(r.left() + 24.0, c - g.size().y / 2.0), g, p.text);
            let mut x = r.right() - 8.0;
            if andon {
                ui.painter().circle_filled(pos2(x - 4.0, c), 4.0, p.error);
                x -= 14.0;
            }
            if waiting > 0 {
                let t = ui.painter().layout_no_wrap(waiting.to_string(), FontId::proportional(11.0), p.on_primary);
                let br = Rect::from_center_size(pos2(x - t.size().x / 2.0 - 5.0, c), vec2(t.size().x + 10.0, 16.0));
                ui.painter().rect_filled(br, 8.0, p.warning);
                ui.painter().galley(br.center() - t.size() / 2.0, t, p.on_primary);
                x = br.left() - 6.0;
            }
            if running > 0 {
                icons::spinner(ui.painter(), pos2(x - 5.0, c), 4.5, ui.input(|i| i.time), p.primary);
            }
            if resp.on_hover_text("Harness board: cards, lanes and trail (read-only)").clicked() {
                actions.push(Action::Go(Route::Board(pid)));
            }
        }
    }

    // ---------------- top bar ----------------

    fn topbar(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let p = self.palette;
        let r = ui.max_rect();
        let drag = ui.interact(r, Id::new("tb_drag"), Sense::click_and_drag());
        if drag.drag_started() {
            actions.push(Action::Window(ViewportCommand::StartDrag));
        }
        let maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        if drag.double_clicked() {
            actions.push(Action::Window(ViewportCommand::Maximized(!maximized)));
        }
        let c = r.center().y;
        let mut x = r.left() + 20.0;
        if !self.sidebar_open {
            if icon_at(ui, Rect::from_center_size(pos2(x + 7.0, c), vec2(26.0, 26.0)), Id::new("tb_sb"), Icon::SidebarToggle, &p, false).clicked() {
                self.sidebar_open = true;
            }
            x += 32.0;
        }

        // Breadcrumb: project / page.
        let page = match self.route {
            Route::NewThread => "New thread".to_string(),
            Route::Thread(id) => self.store.thread(id).map(|t| t.title.clone()).unwrap_or_default(),
            Route::Settings => "Settings".into(),
            Route::Board(_) => "Board".into(),
            Route::Usage => "Usage".into(),
        };
        let project = self.current_project().cloned();
        if !matches!(self.route, Route::Settings | Route::Usage) {
            let name = project.as_ref().map(|pr| pr.name.clone()).unwrap_or_else(|| "No project".into());
            let ng = ui.painter().layout_no_wrap(name.clone(), FontId::proportional(14.5), p.text);
            let pr_rect = Rect::from_min_max(pos2(x - 4.0, c - 12.0), pos2(x + 20.0 + ng.size().x + 4.0, c + 12.0));
            let presp = ui.interact(pr_rect, Id::new("tb_proj"), Sense::click());
            if presp.hovered() {
                ui.painter().rect_filled(pr_rect, p.r(6.0), p.hover);
            }
            if let Some(pr) = &project {
                icons::avatar(ui.painter(), Rect::from_center_size(pos2(x + 7.0, c), vec2(14.0, 14.0)), &pr.name);
            } else {
                icons::draw(ui.painter(), Rect::from_center_size(pos2(x + 7.0, c), vec2(14.0, 14.0)), Icon::Folder, p.muted);
            }
            ui.painter().galley(pos2(x + 20.0, c - ng.size().y / 2.0), ng.clone(), p.text);
            if presp.on_hover_text("Choose a project").clicked() && !matches!(self.route, Route::Thread(_)) {
                actions.push(Action::OpenPopup(Popup::ProjectPicker, pos2(pr_rect.left(), pr_rect.bottom() + 4.0)));
            }
            x = pr_rect.right() + 14.0;
            ui.painter().text(pos2(x, c), Align2::CENTER_CENTER, "/", FontId::proportional(14.5), p.faint);
            x += 15.0;
        }
        let max_title = (r.right() - 300.0 - x).max(60.0);
        let tg = trunc(ui, &page, FontId::proportional(14.5), p.heading, max_title);
        let title_rect = Rect::from_min_size(pos2(x, c - tg.size().y / 2.0), tg.size());
        ui.painter().galley(title_rect.min, tg, p.heading);
        if let Route::Thread(id) = self.route {
            let tr = ui.interact(title_rect.expand(4.0), Id::new("tb_title"), Sense::click());
            if tr.on_hover_text("Double-click to rename").double_clicked() {
                actions.push(Action::RenameStart(id));
            }
        }

        // Window buttons, then the three panel toggles.
        let bw = 46.0;
        let close = Rect::from_min_size(pos2(r.right() - bw, r.top()), vec2(bw, r.height()));
        let maxb = close.translate(vec2(-bw, 0.0));
        let minb = maxb.translate(vec2(-bw, 0.0));
        for (rect, icon, cmd, id, hover) in [
            (minb, Icon::Minimize, ViewportCommand::Minimized(true), "w_min", p.hover),
            (maxb, Icon::Maximize, ViewportCommand::Maximized(!maximized), "w_max", p.hover),
            (close, Icon::Close, ViewportCommand::Close, "w_close", Color32::from_rgb(0xe8, 0x11, 0x23)),
        ] {
            let resp = ui.interact(rect, Id::new(id), Sense::click());
            if resp.hovered() {
                ui.painter().rect_filled(rect, 0.0, hover);
            }
            let col = if resp.hovered() && id == "w_close" { Color32::WHITE } else { p.text };
            icons::draw(ui.painter(), Rect::from_center_size(rect.center(), vec2(14.0, 14.0)), icon, col);
            if resp.clicked() {
                actions.push(Action::Window(cmd));
            }
        }
        let tx = minb.left() - 26.0;
        let toggles = [
            (Icon::PanelDetails, "tg_details", self.show_details, "Project details"),
            (Icon::PanelBottom, "tg_term", self.show_terminal, "Terminal"),
            (Icon::PanelRight, "tg_changes", self.show_changes, "Prompts and changes"),
        ];
        for (i, (icon, id, on, tip)) in toggles.into_iter().enumerate() {
            let cx = tx - (2 - i) as f32 * 32.0;
            let rr = Rect::from_center_size(pos2(cx, c), vec2(28.0, 28.0));
            if icon_at(ui, rr, Id::new(id), icon, &p, on).on_hover_text(tip).clicked() {
                match i {
                    0 => self.show_details = !self.show_details,
                    1 => self.show_terminal = !self.show_terminal,
                    _ => {
                        self.show_changes = !self.show_changes;
                        if self.show_changes {
                            actions.push(Action::RefreshGit);
                        }
                    }
                }
            }
        }
    }

    // ---------------- overlays ----------------

    fn dialogs(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let p = self.palette;
        if let Some(id) = self.confirm_delete {
            let title = self.store.thread(id).map(|t| t.title.clone()).unwrap_or_default();
            let screen = ctx.content_rect();
            egui::Area::new(Id::new("dim"))
                .order(egui::Order::Foreground)
                .fixed_pos(screen.min)
                .show(ctx, |ui| {
                    let r = ui.allocate_rect(screen, Sense::click());
                    ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha(60));
                    if r.clicked() {
                        self.confirm_delete = None;
                    }
                });
            egui::Area::new(Id::new("confirm"))
                .order(egui::Order::Tooltip)
                .anchor(Align2::CENTER_CENTER, vec2(0.0, -40.0))
                .show(ctx, |ui| {
                    Frame::new()
                        .fill(p.bg)
                        .stroke(Stroke::new(1.0, p.popover_border))
                        .corner_radius(p.cr(14))
                        .inner_margin(20)
                        .show(ui, |ui| {
                            ui.set_width(380.0);
                            ui.label(egui::RichText::new(format!("Delete \"{title}\"?")).font(theme::semibold(16.0)).color(p.heading));
                            ui.add_space(4.0);
                            ui.label(egui::RichText::new("This permanently clears conversation history for this thread.").color(p.muted));
                            ui.add_space(14.0);
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.add(egui::Button::new(egui::RichText::new("Delete").color(if p.dark { p.bg } else { Color32::WHITE })).fill(p.error)).clicked() {
                                    actions.push(Action::Delete(id));
                                }
                                if ui.button("Cancel").clicked() {
                                    self.confirm_delete = None;
                                }
                            });
                        });
                });
        }
    }

    fn toast_overlay(&mut self, ctx: &egui::Context) {
        let p = self.palette;
        if let Some((msg, at)) = &self.toast {
            if at.elapsed().as_secs_f32() > 3.5 {
                self.toast = None;
                return;
            }
            let msg = msg.clone();
            egui::Area::new(Id::new("toast"))
                .order(egui::Order::Tooltip)
                .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -24.0))
                .interactable(false)
                .show(ctx, |ui| {
                    Frame::new()
                        .fill(if p.dark { p.popover } else { Color32::from_rgb(0x2d, 0x24, 0x30) })
                        .corner_radius(p.cr(10))
                        .inner_margin(egui::Margin::symmetric(14, 9))
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new(msg).color(Color32::WHITE).size(13.0));
                        });
                });
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
    }

    /// Edge dragging to resize the window (it has no system frame).
    fn resize_edges(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        if ctx.input(|i| i.viewport().maximized.unwrap_or(false)) {
            return;
        }
        let r = ctx.content_rect();
        let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else { return };
        let m = 5.0;
        let (l, rt, t, b) = (pos.x < r.left() + m, pos.x > r.right() - m, pos.y < r.top() + m, pos.y > r.bottom() - m);
        let dir = match (l, rt, t, b) {
            (true, _, true, _) => Some((ResizeDirection::NorthWest, CursorIcon::ResizeNwSe)),
            (_, true, true, _) => Some((ResizeDirection::NorthEast, CursorIcon::ResizeNeSw)),
            (true, _, _, true) => Some((ResizeDirection::SouthWest, CursorIcon::ResizeNeSw)),
            (_, true, _, true) => Some((ResizeDirection::SouthEast, CursorIcon::ResizeNwSe)),
            (true, ..) => Some((ResizeDirection::West, CursorIcon::ResizeHorizontal)),
            (_, true, ..) => Some((ResizeDirection::East, CursorIcon::ResizeHorizontal)),
            (_, _, true, _) => Some((ResizeDirection::North, CursorIcon::ResizeVertical)),
            (_, _, _, true) => Some((ResizeDirection::South, CursorIcon::ResizeVertical)),
            _ => None,
        };
        if let Some((d, cursor)) = dir {
            ctx.set_cursor_icon(cursor);
            if ctx.input(|i| i.pointer.primary_pressed()) {
                actions.push(Action::Window(ViewportCommand::BeginResize(d)));
            }
        }
    }

    /// A floating card used by every popup.
    pub fn popup_frame(&self) -> Frame {
        let p = self.palette;
        Frame::new()
            .fill(p.popover)
            .stroke(Stroke::new(1.0, p.popover_border))
            .corner_radius(p.cr(12))
            .inner_margin(6)
            .shadow(egui::Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha(if p.dark { 90 } else { 22 }) })
    }

    /// A menu row inside a popup: icon, label, optional trailing text. Returns clicked.
    pub fn menu_row(&self, ui: &mut egui::Ui, icon: Option<Icon>, label: &str, trailing: &str, checked: bool, width: f32) -> egui::Response {
        let p = self.palette;
        let (r, resp) = ui.allocate_exact_size(vec2(width, 32.0), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(r, p.r(7.0), p.hover);
        }
        let c = r.center().y;
        let mut x = r.left() + 10.0;
        if let Some(ic) = icon {
            icons::draw(ui.painter(), Rect::from_center_size(pos2(x + 8.0, c), vec2(16.0, 16.0)), ic, p.muted);
            x += 26.0;
        }
        let g = trunc(ui, label, FontId::proportional(14.0), p.text, width - (x - r.left()) - 60.0);
        ui.painter().galley(pos2(x, c - g.size().y / 2.0), g, p.text);
        if checked {
            icons::draw(ui.painter(), Rect::from_center_size(pos2(r.right() - 16.0, c), vec2(14.0, 14.0)), Icon::Check, p.text);
        } else if !trailing.is_empty() {
            ui.painter().text(pos2(r.right() - 10.0, c), Align2::RIGHT_CENTER, trailing, FontId::proportional(12.5), p.muted);
        }
        resp
    }

    /// Popups close when someone clicks outside them.
    pub fn close_on_outside(&self, ctx: &egui::Context, rect: Rect, actions: &mut Vec<Action>) {
        if self.frame_no <= self.popup_opened_frame + 1 {
            return;
        }
        let clicked_outside = ctx.input(|i| {
            i.pointer.any_pressed() && i.pointer.interact_pos().map(|p| !rect.contains(p)).unwrap_or(false)
        });
        if clicked_outside || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            actions.push(Action::ClosePopup);
        }
    }

    pub fn _hairline(&self, ui: &egui::Ui, rect: Rect) {
        ui.painter().rect_stroke(rect, 0.0, Stroke::new(1.0, self.palette.sidebar_border), StrokeKind::Inside);
    }
}
