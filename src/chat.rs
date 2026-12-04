//! The start screen ("What should we build in …?"), the conversation timeline, the composer
//! and its pickers (model and effort, access level, project).

use crate::app::{Action, App, Popup, Route};
use crate::icons::{self, Icon};
use crate::model::*;
use crate::theme::{self, Palette};
use crate::ui::trunc;
use eframe::egui::{
    self, pos2, text::LayoutJob, vec2, Align, Align2, Color32, FontId, Frame, Id, Key, Layout, Margin, Modifiers, Rect,
    RichText, Sense, Stroke, TextFormat, UiBuilder,
};

pub const COMPOSER_ID: &str = "composer_text";

impl App {
    pub fn new_thread_view(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        if self.show_welcome() {
            self.welcome_view(ui, actions);
            return;
        }
        let p = self.palette;
        let area = ui.max_rect();
        let width = self.store.settings.chat_width.min(area.width() - 48.0);
        let left = area.center().x - width / 2.0;
        // The composer sits at the window's middle; the question sits above it.
        let window_mid = ui.ctx().content_rect().center().y;
        let top = (window_mid - 55.0).max(area.top() + 140.0);

        let project = self.store.project(self.draft_project).cloned();
        let heading_y = top - 67.0;
        let painter = ui.painter();
        match &project {
            Some(pr) => {
                let mut job = LayoutJob::default();
                job.append("What should we build in ", 0.0, TextFormat { font_id: FontId::proportional(31.0), color: p.heading, ..Default::default() });
                job.append(&pr.name, 0.0, TextFormat { font_id: theme::semibold(31.0), color: p.heading, ..Default::default() });
                job.append("?", 0.0, TextFormat { font_id: FontId::proportional(31.0), color: p.heading, ..Default::default() });
                let g = painter.layout_job(job);
                painter.galley(pos2(area.center().x - g.size().x / 2.0, heading_y - g.size().y / 2.0), g, p.heading);
            }
            None => {
                painter.text(pos2(area.center().x, heading_y), Align2::CENTER_CENTER, "What should we build?", FontId::proportional(31.0), p.heading);
            }
        }
        let sub = if project.is_some() { "or start without a project" } else { "or choose a project" };
        let sg = painter.layout_no_wrap(sub.into(), FontId::proportional(14.5), p.muted);
        let sr = Rect::from_center_size(pos2(area.center().x, top - 29.0), sg.size() + vec2(8.0, 4.0));
        let sresp = ui.interact(sr, Id::new("start_without"), Sense::click());
        let scol = if sresp.hovered() { p.text } else { p.muted };
        ui.painter().galley(sr.center() - sg.size() / 2.0, sg, scol);
        if sresp.clicked() {
            if project.is_some() {
                actions.push(Action::NewThreadIn(None));
            } else {
                actions.push(Action::OpenPopup(Popup::ProjectPicker, pos2(sr.left(), sr.bottom() + 4.0)));
            }
        }

        let comp_rect = Rect::from_min_size(pos2(left, top), vec2(width, 200.0));
        let mut child = ui.new_child(UiBuilder::new().max_rect(comp_rect));
        self.composer(&mut child, width, None, actions);
    }

    pub fn thread_view(&mut self, ui: &mut egui::Ui, id: u64, actions: &mut Vec<Action>) {
        let Some(thread) = self.store.thread(id).cloned() else {
            actions.push(Action::Go(Route::NewThread));
            return;
        };
        let p = self.palette;
        let area = ui.max_rect();
        let width = self.store.settings.chat_width.min(area.width() - 48.0);

        egui::Panel::bottom("composer_dock")
            .show_separator_line(false)
            .resizable(false)
            .frame(Frame::new().fill(p.bg).inner_margin(Margin { left: 0, right: 0, top: 6, bottom: 10 }))
            .show_inside(ui, |ui| {
                let w = ui.available_width();
                ui.horizontal(|ui| {
                    ui.add_space(((w - width) / 2.0).max(0.0));
                    ui.vertical(|ui| {
                        ui.set_width(width);
                        self.queue_list(ui, id, width, actions);
                        self.composer(ui, width, Some(id), actions);
                    });
                });
            });

        egui::CentralPanel::no_frame().show_inside(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt(("timeline", id))
                .auto_shrink([false, false])
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    let w = ui.available_width();
                    ui.horizontal(|ui| {
                        ui.add_space(((w - width) / 2.0).max(0.0));
                        ui.vertical(|ui| {
                            ui.set_width(width);
                            ui.add_space(18.0);
                            if thread.messages.is_empty() {
                                ui.add_space(40.0);
                                ui.label(RichText::new("No messages yet. Ask the agent something below.").color(p.muted));
                            }
                            for (i, m) in thread.messages.iter().enumerate() {
                                let top = ui.cursor().top();
                                self.message(ui, id, i, m, width);
                                if self.scroll_to_msg == Some((id, i)) {
                                    let r = Rect::from_min_max(pos2(ui.min_rect().left(), top - 8.0), pos2(ui.min_rect().right(), ui.cursor().top()));
                                    ui.scroll_to_rect(r, Some(Align::TOP));
                                    self.scroll_to_msg = None;
                                }
                                ui.add_space(12.0);
                            }
                            self.approval_cards(ui, id, width, actions);
                            if let Some(run) = self.runs.get(&id) {
                                ui.horizontal(|ui| {
                                    let (r, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                                    icons::spinner(ui.painter(), r.center(), 6.0, ui.input(|i| i.time), p.primary);
                                    let secs = run.started.elapsed().as_secs();
                                    let q = self.queued.get(&id).map(|q| q.len()).unwrap_or(0);
                                    let mut t = format!("Working… {}", fmt_secs(secs));
                                    if q > 0 {
                                        t.push_str(&format!("  ·  {q} queued"));
                                    }
                                    ui.label(RichText::new(t).color(p.muted).size(13.0));
                                });
                            }
                            ui.add_space(24.0);
                        });
                    });
                });
        });
    }

    fn message(&mut self, ui: &mut egui::Ui, tid: u64, idx: usize, m: &Message, width: f32) {
        let p = self.palette;
        match m.role {
            Role::User => {
                if !m.attachments.is_empty() {
                    self.attachment_strip(ui, &m.attachments, false);
                    ui.add_space(4.0);
                }
                if !m.text.trim().is_empty() {
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        Frame::new()
                            .fill(p.message)
                            .corner_radius(p.cr(16))
                            .inner_margin(Margin::symmetric(15, 10))
                            .show(ui, |ui| {
                                ui.set_max_width(width * 0.78);
                                ui.vertical(|ui| markdown(ui, &m.text, &p));
                            });
                    });
                }
            }
            Role::Assistant => markdown(ui, &m.text, &p),
            Role::Tool => {
                let title = RichText::new(&m.text).size(13.0).color(p.muted).family(egui::FontFamily::Monospace);
                if m.detail.trim().is_empty() {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                        icons::draw(ui.painter(), r, Icon::Terminal, p.faint);
                        ui.add(egui::Label::new(title).truncate());
                    });
                } else {
                    egui::CollapsingHeader::new(title).id_salt(("tool", tid, idx)).default_open(false).show(ui, |ui| {
                        code_block(ui, &m.detail, &p);
                    });
                }
            }
            Role::Thought => {
                egui::CollapsingHeader::new(RichText::new("Thought").size(13.0).italics().color(p.faint))
                    .id_salt(("thought", tid, idx))
                    .default_open(false)
                    .show(ui, |ui| {
                        ui.add(egui::Label::new(RichText::new(&m.detail).size(13.5).color(p.muted)).wrap());
                    });
            }
            Role::Error => {
                Frame::new()
                    .fill(p.error.gamma_multiply(0.08))
                    .stroke(Stroke::new(1.0, p.error.gamma_multiply(0.35)))
                    .corner_radius(p.cr(10))
                    .inner_margin(Margin::symmetric(12, 9))
                    .show(ui, |ui| {
                        ui.set_width(width - 24.0);
                        ui.add(egui::Label::new(RichText::new(&m.text).color(p.error).size(14.0)).wrap());
                        if !m.detail.is_empty() {
                            ui.add_space(4.0);
                            ui.add(egui::Label::new(RichText::new(&m.detail).monospace().size(12.0).color(p.muted)).wrap());
                        }
                    });
            }
            Role::Notice => {
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(&m.text).size(12.5).color(p.faint));
                });
            }
        }
    }

    /// The message box with attach, model chip and send button, and the access chip below it.
    pub fn composer(&mut self, ui: &mut egui::Ui, width: f32, thread: Option<u64>, actions: &mut Vec<Action>) {
        let p = self.palette;
        let cfg = self.current_cfg();
        let running = thread.map(|t| self.is_running(t)).unwrap_or(false);
        let text_id = Id::new(COMPOSER_ID);

        // Enter sends and Shift+Enter starts a new line (or, when set that way, Enter is a new
        // line and Ctrl+Enter sends). New lines and Tab follow list rules (rich::apply_edit).
        // The keys are taken out of the input so the text box doesn't act on them too.
        let focused = ui.memory(|m| m.has_focus(text_id));
        let mut send = false;
        if focused {
            let mode = self.store.settings.send_shortcut;
            let popup_open = self.suggestion_count > 0;
            let mut keys: Vec<crate::rich::EditKey> = Vec::new();
            let mut accept = false;
            ui.input_mut(|i| {
                i.events.retain(|ev| {
                    let egui::Event::Key { key, pressed, modifiers, .. } = ev else { return true };
                    let plain = !modifiers.shift && !modifiers.ctrl && !modifiers.alt && !modifiers.command;
                    match key {
                        Key::Enter => {
                            if !*pressed {
                                return false;
                            }
                            let is_send = match mode {
                                SendShortcut::Enter => plain,
                                SendShortcut::ModEnter => modifiers.command && !modifiers.shift,
                            };
                            if is_send && popup_open {
                                accept = true;
                            } else if is_send {
                                send = true;
                            } else {
                                keys.push(crate::rich::EditKey::Newline);
                            }
                            false
                        }
                        Key::Tab if *pressed && !modifiers.ctrl && !modifiers.alt => {
                            keys.push(if modifiers.shift { crate::rich::EditKey::ShiftTab } else { crate::rich::EditKey::Tab });
                            false
                        }
                        _ => true,
                    }
                });
            });
            self.accept_suggestion = accept;
            if !keys.is_empty() {
                let ctx = ui.ctx().clone();
                let mut state = egui::TextEdit::load_state(&ctx, text_id).unwrap_or_default();
                let len = self.composer.chars().count();
                let (mut a, mut b) = state
                    .cursor
                    .char_range()
                    .map(|r| (r.primary.index.0, r.secondary.index.0))
                    .unwrap_or((len, len));
                for k in keys {
                    let cur = match crate::rich::apply_edit(&mut self.composer, a.min(len), b.min(len), k) {
                        Some(c) => c,
                        None if k == crate::rich::EditKey::Tab => {
                            // Plain text: Tab is two spaces.
                            let mut s = self.composer.clone();
                            let at = s.char_indices().nth(a.min(b)).map(|(i, _)| i).unwrap_or(s.len());
                            s.insert_str(at, "  ");
                            self.composer = s;
                            a.min(b) + 2
                        }
                        None => a.min(b),
                    };
                    a = cur;
                    b = cur;
                }
                let c = egui::text::CCursor::new(a);
                state.cursor.set_char_range(Some(egui::text::CCursorRange::one(c)));
                state.store(&ctx, text_id);
            }
        }

        let frame = Frame::new()
            .fill(p.composer)
            .stroke(Stroke::new(1.0, p.composer_border))
            .corner_radius(p.cr(14))
            .inner_margin(Margin { left: 16, right: 12, top: 15, bottom: 10 });
        let resp = frame.show(ui, |ui| {
            ui.set_width(width - 28.0);
            if !self.attachments.is_empty() {
                let atts = self.attachments.clone();
                let remove = self.attachment_strip(ui, &atts, true);
                if let Some(i) = remove {
                    self.attachments.remove(i);
                }
                ui.add_space(6.0);
            }
            let hint = RichText::new("Ask anything. @ files, $ skills, / commands").color(p.muted).size(15.0);
            let pal = p;
            let mut layouter = move |ui: &egui::Ui, buf: &dyn egui::TextBuffer, wrap: f32| {
                ui.painter().layout_job(crate::rich::composer_job(buf.as_str(), &pal, 15.0, wrap))
            };
            let te = egui::TextEdit::multiline(&mut self.composer)
                .id(text_id)
                .hint_text(hint)
                .frame(Frame::NONE)
                .font(FontId::proportional(15.0))
                .desired_rows(2)
                .desired_width(f32::INFINITY)
                .layouter(&mut layouter)
                .return_key(None)
                .lock_focus(true);
            let out = te.show(ui);
            if self.focus_composer {
                out.response.request_focus();
                self.focus_composer = false;
            }
            let caret_rect = out.response.rect;
            ui.add_space(8.0);
            // Bottom row.
            let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
            let c = row.center().y;
            let clip = Rect::from_center_size(pos2(row.left() + 7.0, c), vec2(28.0, 28.0));
            if crate::ui::icon_at(ui, clip, Id::new("attach"), Icon::Paperclip, &p, false).on_hover_text("Attach files").clicked() {
                actions.push(Action::Attach);
            }
            // Send / stop.
            let sb = Rect::from_center_size(pos2(row.right() - 13.0, c), vec2(30.0, 30.0));
            let sresp = ui.interact(sb, Id::new("send"), Sense::click());
            let has_text = !self.composer.trim().is_empty() || !self.attachments.is_empty();
            if running && !has_text {
                ui.painter().rect_filled(sb, if p.round < 0.5 { 2.0 } else { 15.0 }, p.text);
                icons::draw(ui.painter(), Rect::from_center_size(sb.center(), vec2(14.0, 14.0)), Icon::Stop, p.bg);
                if sresp.on_hover_text("Stop").clicked() {
                    if let Some(t) = thread {
                        actions.push(Action::Stop(t));
                    }
                }
            } else {
                let fill = if has_text { p.primary } else { p.send_idle };
                ui.painter().rect_filled(sb, if p.round < 0.5 { 2.0 } else { 15.0 }, fill);
                icons::draw(ui.painter(), Rect::from_center_size(sb.center(), vec2(14.0, 14.0)), Icon::ArrowUp, if has_text { p.on_primary } else { p.composer });
                let tip = if running { "Queue message" } else { "Send" };
                if sresp.on_hover_text(tip).clicked() && has_text {
                    send = true;
                }
            }
            // Model chip.
            let name = model_chip_name(cfg.provider, &cfg.model);
            let effort = cfg.effort.label();
            let ng = ui.painter().layout_no_wrap(name, theme::semibold(14.5), p.text);
            let eg = ui.painter().layout_no_wrap(effort.into(), FontId::proportional(14.5), p.muted);
            let chip_w = 28.0 + ng.size().x + 5.0 + eg.size().x + 12.0;
            let chip = Rect::from_min_max(pos2(sb.left() - 10.0 - chip_w, c - 14.0), pos2(sb.left() - 10.0, c + 14.0));
            let cresp = ui.interact(chip, Id::new("model_chip"), Sense::click());
            if cresp.hovered() || self.popup == Popup::Model {
                ui.painter().rect_filled(chip, p.r(7.0), p.hover);
            }
            let icon = provider_icon(cfg.provider);
            icons::draw(ui.painter(), Rect::from_center_size(pos2(chip.left() + 13.0, c), vec2(15.0, 15.0)), icon, p.muted);
            let nx = chip.left() + 28.0;
            ui.painter().galley(pos2(nx, c - ng.size().y / 2.0), ng.clone(), p.text);
            ui.painter().galley(pos2(nx + ng.size().x + 5.0, c - eg.size().y / 2.0), eg, p.muted);
            if cfg.plan {
                ui.painter().text(pos2(chip.left() - 10.0, c), Align2::RIGHT_CENTER, "Plan mode", FontId::proportional(12.5), p.primary);
            }
            if cresp.on_hover_text("Choose model and effort").clicked() {
                actions.push(Action::OpenPopup(Popup::Model, pos2(chip.right(), chip.bottom() + 6.0)));
            }
            caret_rect
        });
        let comp_rect = resp.response.rect;

        // Slash and @ suggestions right under the box.
        self.suggestions(ui, comp_rect, actions);

        // Access level chip, right-aligned under the composer.
        let (row, _) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
        let c = row.center().y + 3.0;
        let mg = ui.painter().layout_no_wrap(cfg.mode.label().into(), FontId::proportional(13.0), p.muted);
        let mr = Rect::from_min_max(pos2(row.right() - 16.0 - mg.size().x - 26.0, c - 12.0), pos2(row.right() - 10.0, c + 12.0));
        let mresp = ui.interact(mr, Id::new("mode_chip"), Sense::click());
        if mresp.hovered() || self.popup == Popup::Mode {
            ui.painter().rect_filled(mr, p.r(6.0), p.hover);
        }
        let micon = match cfg.mode {
            RuntimeMode::FullAccess => Icon::ShieldOff,
            RuntimeMode::Supervised => Icon::Shield,
            RuntimeMode::AutoAcceptEdits => Icon::Pen,
            RuntimeMode::Auto => Icon::Sparkles,
        };
        icons::draw(ui.painter(), Rect::from_center_size(pos2(mr.left() + 13.0, c), vec2(13.0, 13.0)), micon, p.muted);
        ui.painter().galley(pos2(mr.left() + 23.0, c - mg.size().y / 2.0), mg, p.muted);
        if mresp.on_hover_text(cfg.mode.description()).clicked() {
            actions.push(Action::OpenPopup(Popup::Mode, pos2(mr.right(), mr.bottom() + 4.0)));
        }

        if send {
            actions.push(Action::Send);
        }
    }

    /// "Approval needed" cards: what the agent wants to do, with Allow / Allow for this chat /
    /// Decline. Keys: Enter allows the first one, Esc declines it.
    fn approval_cards(&mut self, ui: &mut egui::Ui, id: u64, width: f32, actions: &mut Vec<Action>) {
        let p = self.palette;
        let items = self.pending.get(&id).cloned().unwrap_or_default();
        if items.is_empty() {
            return;
        }
        let composer_busy = !self.composer.trim().is_empty();
        for (i, a) in items.iter().enumerate() {
            Frame::new()
                .fill(p.warning.gamma_multiply(0.10))
                .stroke(Stroke::new(1.0, p.warning.gamma_multiply(0.55)))
                .corner_radius(p.cr(12))
                .inner_margin(Margin::symmetric(14, 11))
                .show(ui, |ui| {
                    ui.set_width(width - 28.0);
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                        icons::draw(ui.painter(), r, Icon::Shield, p.warning);
                        ui.label(RichText::new("Approval needed").font(theme::semibold(13.5)).color(p.heading));
                        ui.label(RichText::new(crate::model::ago(a.at)).size(11.5).color(p.faint));
                    });
                    ui.add_space(2.0);
                    ui.add(egui::Label::new(RichText::new(&a.title).size(14.0).color(p.text)).wrap());
                    if !a.detail.trim().is_empty() {
                        ui.add_space(4.0);
                        Frame::new().fill(p.code_bg).corner_radius(p.cr(8)).inner_margin(Margin::symmetric(10, 6)).show(ui, |ui| {
                            ui.set_width(width - 50.0);
                            egui::ScrollArea::vertical().id_salt(("appr", id, i)).max_height(160.0).show(ui, |ui| {
                                ui.add(egui::Label::new(RichText::new(&a.detail).monospace().size(12.0).color(p.text)).wrap());
                            });
                        });
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let allow = ui.add(egui::Button::new(RichText::new("Allow").color(p.on_primary)).fill(p.primary).corner_radius(p.cr(8)));
                        if allow.on_hover_text(if i == 0 { "Enter" } else { "" }).clicked() {
                            actions.push(Action::Approve(id, i, crate::agent::Decision::Allow));
                        }
                        let label = if a.tool == "files" || a.tool == "command" { "Allow for this chat" } else { "Always allow in this chat" };
                        if ui.add(egui::Button::new(label).fill(p.hover).corner_radius(p.cr(8))).on_hover_text("Don't ask again for this kind of action in this chat").clicked() {
                            actions.push(Action::Approve(id, i, crate::agent::Decision::AllowForChat));
                        }
                        if ui.add(egui::Button::new(RichText::new("Decline").color(p.error)).fill(p.hover).corner_radius(p.cr(8))).on_hover_text(if i == 0 { "Esc" } else { "" }).clicked() {
                            actions.push(Action::Approve(id, i, crate::agent::Decision::Deny));
                        }
                    });
                });
            ui.add_space(8.0);
        }
        // Keyboard: only when nothing is being typed and no text box has focus.
        if !composer_busy && ui.memory(|m| m.focused().is_none() || m.has_focus(Id::new(COMPOSER_ID))) {
            if ui.input(|i| i.key_pressed(Key::Enter) && i.modifiers.is_none()) {
                actions.push(Action::Approve(id, 0, crate::agent::Decision::Allow));
            } else if ui.input(|i| i.key_pressed(Key::Escape)) {
                actions.push(Action::Approve(id, 0, crate::agent::Decision::Deny));
            }
        }
    }

    /// Follow-ups waiting for the agent to finish, each with Send now / Edit / remove.
    fn queue_list(&mut self, ui: &mut egui::Ui, id: u64, width: f32, actions: &mut Vec<Action>) {
        let p = self.palette;
        let items: Vec<crate::app::Draft> = self.queued.get(&id).cloned().unwrap_or_default();
        if items.is_empty() {
            return;
        }
        let running = self.is_running(id);
        Frame::new()
            .fill(p.composer)
            .stroke(Stroke::new(1.0, p.composer_border))
            .corner_radius(p.cr(12))
            .inner_margin(Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.set_width(width - 22.0);
                ui.spacing_mut().item_spacing.y = 2.0;
                let title = if running {
                    format!("Queued · {} · sent when the agent finishes", items.len())
                } else {
                    format!("Queued · {}", items.len())
                };
                ui.label(RichText::new(title).size(12.0).color(p.muted));
                self.queue_rows(ui, id, "dock", actions);
            });
        ui.add_space(6.0);
    }

    /// The queue's rows, used above the message box and in the Prompts panel: ↑/↓ to reorder,
    /// Send now (stops the current turn and sends this next), Edit in place (or double-click),
    /// "move to box", and ✕.
    pub fn queue_rows(&mut self, ui: &mut egui::Ui, id: u64, salt: &str, actions: &mut Vec<Action>) {
        let p = self.palette;
        let items: Vec<crate::app::Draft> = self.queued.get(&id).cloned().unwrap_or_default();
        let running = self.is_running(id);
        let n = items.len();
        for (i, d) in items.iter().enumerate() {
            let editing = matches!(&self.queue_edit, Some((t, j, _)) if *t == id && *j == i);
            if editing {
                let mut save = false;
                let mut cancel = false;
                if let Some((_, _, text)) = &mut self.queue_edit {
                    let te = ui.add(
                        egui::TextEdit::multiline(text)
                            .id_salt(("q_edit_box", salt, id, i))
                            .desired_rows(2)
                            .desired_width(f32::INFINITY)
                            .font(FontId::proportional(13.5)),
                    );
                    if std::mem::take(&mut self.focus_queue_edit) {
                        te.request_focus();
                    }
                    if te.has_focus() && ui.input(|i| i.key_pressed(Key::Escape)) {
                        cancel = true;
                    }
                    if te.has_focus() && ui.input(|i| i.key_pressed(Key::Enter) && i.modifiers.command) {
                        save = true;
                    }
                }
                ui.horizontal(|ui| {
                    if ui.add(egui::Button::new(RichText::new("Save").size(12.5).color(p.on_primary)).fill(p.primary)).on_hover_text("Ctrl+Enter").clicked() {
                        save = true;
                    }
                    if ui.add(egui::Button::new(RichText::new("Cancel").size(12.5)).fill(p.hover)).on_hover_text("Esc").clicked() {
                        cancel = true;
                    }
                    if ui.add(egui::Button::new(RichText::new("Save & send now").size(12.5)).fill(p.hover)).clicked() {
                        actions.push(Action::QueueSendNow(id, i));
                    }
                });
                if save {
                    actions.push(Action::QueueEditSave);
                } else if cancel {
                    actions.push(Action::QueueEditCancel);
                }
                ui.add_space(4.0);
                continue;
            }
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
            if resp.hovered() {
                ui.painter().rect_filled(r, p.r(7.0), p.hover);
            }
            let c = r.center().y;
            // Reorder.
            let up = Rect::from_center_size(pos2(r.left() + 11.0, c), vec2(20.0, 22.0));
            let dn = Rect::from_center_size(pos2(r.left() + 31.0, c), vec2(20.0, 22.0));
            if i > 0 {
                if crate::ui::icon_at(ui, up, Id::new(("q_up", salt, id, i)), Icon::ChevronUp, &p, false).on_hover_text("Move up").clicked() {
                    actions.push(Action::QueueMove(id, i, -1));
                }
            }
            if i + 1 < n {
                if crate::ui::icon_at(ui, dn, Id::new(("q_dn", salt, id, i)), Icon::ChevronDown, &p, false).on_hover_text("Move down").clicked() {
                    actions.push(Action::QueueMove(id, i, 1));
                }
            }
            ui.painter().text(pos2(r.left() + 48.0, c), Align2::LEFT_CENTER, format!("{}", i + 1), FontId::proportional(12.0), p.faint);
            let mut preview = d.text.lines().next().unwrap_or("").replace("**", "").replace('`', "");
            if d.text.lines().count() > 1 {
                preview.push_str(" …");
            }
            if !d.attachments.is_empty() {
                preview.push_str(&format!("  · {} attached", d.attachments.len()));
            }
            if preview.trim().is_empty() {
                preview = "(attachments only)".into();
            }
            // Buttons on the right: Send now, Edit, ✕.
            let xb = Rect::from_center_size(pos2(r.right() - 14.0, c), vec2(24.0, 24.0));
            let eg = ui.painter().layout_no_wrap("Edit".into(), FontId::proportional(12.5), p.text);
            let eb = Rect::from_min_max(pos2(xb.left() - 8.0 - eg.size().x - 14.0, c - 12.0), pos2(xb.left() - 6.0, c + 12.0));
            let sg = ui.painter().layout_no_wrap("Send now".into(), FontId::proportional(12.5), p.on_primary);
            let sbr = Rect::from_min_max(pos2(eb.left() - 6.0 - sg.size().x - 18.0, c - 12.0), pos2(eb.left() - 6.0, c + 12.0));
            let tx = r.left() + 62.0;
            let tg = trunc(ui, &preview, FontId::proportional(13.5), p.text, sbr.left() - tx - 8.0);
            ui.painter().galley(pos2(tx, c - tg.size().y / 2.0), tg, p.text);
            let resp = resp.on_hover_text(format!("{}\n\nDouble-click to edit · right-click for more", d.text));
            if resp.double_clicked() {
                actions.push(Action::QueueEditStart(id, i));
            }
            resp.context_menu(|ui| {
                if ui.button("Edit here").clicked() {
                    actions.push(Action::QueueEditStart(id, i));
                    ui.close();
                }
                if ui.button("Move to the message box").clicked() {
                    actions.push(Action::QueueEdit(id, i));
                    ui.close();
                }
                if i > 0 && ui.button("Move to top").clicked() {
                    actions.push(Action::QueueMove(id, i, -(i as isize)));
                    ui.close();
                }
                if ui.button("Remove").clicked() {
                    actions.push(Action::QueueRemove(id, i));
                    ui.close();
                }
            });

            let s = ui.interact(sbr, Id::new(("q_send", salt, id, i)), Sense::click());
            ui.painter().rect_filled(sbr, p.r(7.0), if s.hovered() { p.primary.gamma_multiply(0.85) } else { p.primary });
            ui.painter().galley(sbr.center() - sg.size() / 2.0, sg, p.on_primary);
            let tip = if running { "Stop the current turn and send this now" } else { "Send this now" };
            if s.on_hover_text(tip).clicked() {
                actions.push(Action::QueueSendNow(id, i));
            }
            let e = ui.interact(eb, Id::new(("q_edit", salt, id, i)), Sense::click());
            ui.painter().rect_filled(eb, p.r(7.0), if e.hovered() { p.selected } else { p.hover });
            ui.painter().galley(eb.center() - eg.size() / 2.0, eg, p.text);
            if e.on_hover_text("Edit it here").clicked() {
                actions.push(Action::QueueEditStart(id, i));
            }
            if crate::ui::icon_at(ui, xb, Id::new(("q_x", salt, id, i)), Icon::Close, &p, false).on_hover_text("Remove from queue").clicked() {
                actions.push(Action::QueueRemove(id, i));
            }
        }
    }

    /// Pictures as thumbnails and other files as chips. With `editable`, each has a ✕ and
    /// the index of a removed one is returned.
    pub fn attachment_strip(&mut self, ui: &mut egui::Ui, atts: &[String], editable: bool) -> Option<usize> {
        let p = self.palette;
        let mut remove = None;
        let ctx = ui.ctx().clone();
        // In the composer they line up from the left; in a sent message, from the right.
        let layout = if editable {
            Layout::left_to_right(Align::Min).with_main_wrap(true)
        } else {
            Layout::right_to_left(Align::Min).with_main_wrap(true)
        };
        ui.with_layout(layout, |ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for (i, a) in atts.iter().enumerate() {
                let name = crate::rich::file_name(a);
                let tex = if crate::rich::is_image(a) { self.thumbs.get(&ctx, a) } else { None };
                let resp = if let Some(t) = tex {
                    let sz = t.size_vec2();
                    let h = if editable { 64.0 } else { 140.0 };
                    let w = (sz.x * h / sz.y.max(1.0)).min(h * 2.5);
                    let (r, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
                    ui.painter().rect_filled(r, p.r(8.0), p.code_bg);
                    egui::Image::new(&t).corner_radius(p.cr(8)).paint_at(ui, r);
                    ui.painter().rect_stroke(r, 8.0, Stroke::new(1.0, p.composer_border), egui::StrokeKind::Inside);
                    resp.on_hover_text(format!("{name}\nClick to open"))
                } else {
                    let label = if name.starts_with("pasted-text-") {
                        let lines = std::fs::read_to_string(a).map(|t| t.lines().count()).unwrap_or(0);
                        format!("Pasted text · {lines} lines")
                    } else {
                        name.clone()
                    };
                    let b = egui::Button::new(RichText::new(format!("📄 {label}")).size(12.5)).fill(p.hover).corner_radius(p.cr(8));
                    ui.add(b).on_hover_text(format!("{a}\nClick to open"))
                };
                if resp.clicked() {
                    crate::tools::open_folder(a);
                }
                if editable {
                    let x = Rect::from_center_size(resp.rect.right_top() + vec2(-8.0, 8.0), vec2(16.0, 16.0));
                    let xr = ui.interact(x, Id::new(("att_x", i)), Sense::click());
                    ui.painter().circle_filled(x.center(), 8.0, if xr.hovered() { p.text } else { p.muted });
                    icons::draw(ui.painter(), x.shrink(4.0), Icon::Close, p.bg);
                    if xr.on_hover_text("Remove").clicked() {
                        remove = Some(i);
                    }
                }
            }
        });
        remove
    }

    /// `/` commands and `@` file suggestions for the last word being typed.
    fn suggestions(&mut self, ui: &mut egui::Ui, comp: Rect, actions: &mut Vec<Action>) {
        let p = self.palette;
        let text = self.composer.clone();
        let last = text.rsplit(|c: char| c.is_whitespace()).next().unwrap_or("").to_string();
        let mut items: Vec<(String, String)> = Vec::new();
        if text.starts_with('/') && !text.contains(' ') && !text.contains('\n') {
            for (cmd, desc) in [("/plan", "Toggle plan mode"), ("/new", "Start a new thread"), ("/settings", "Open settings")] {
                if cmd.starts_with(text.trim()) {
                    items.push((cmd.to_string(), desc.to_string()));
                }
            }
        } else if last.starts_with('@') && last.len() > 1 {
            let q = last[1..].to_lowercase();
            for f in self.project_files().into_iter().filter(|f| f.to_lowercase().contains(&q)).take(8) {
                items.push((format!("@{f}"), String::new()));
            }
        }
        self.suggestion_count = items.len();
        if items.is_empty() {
            return;
        }
        // Enter while the list is open takes the first suggestion.
        let mut chosen: Option<String> = None;
        if std::mem::take(&mut self.accept_suggestion) {
            chosen = items.first().map(|(i, _)| i.clone());
        }
        let pos = pos2(comp.left(), comp.bottom() + 4.0);
        let frame = self.popup_frame();
        egui::Area::new(Id::new("suggest")).order(egui::Order::Foreground).fixed_pos(pos).show(ui.ctx(), |ui| {
            frame.show(ui, |ui| {
                ui.set_width(comp.width() * 0.6);
                for (item, desc) in items {
                    let clicked = self.menu_row(ui, None, &item, &desc, false, comp.width() * 0.6).clicked();
                    if clicked || chosen.as_deref() == Some(item.as_str()) {
                        if item.starts_with('/') {
                            self.composer = item.clone();
                            actions.push(Action::Send);
                        } else {
                            let cut = self.composer.len() - last.len();
                            self.composer.truncate(cut);
                            self.composer.push_str(&item);
                            self.composer.push(' ');
                            self.focus_composer = true;
                        }
                    }
                }
            });
        });
    }

    pub fn popups(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let p = self.palette;
        let frame = self.popup_frame();
        let anchor = self.popup_anchor;
        match self.popup {
            Popup::None => {}
            Popup::Model => {
                let cfg = self.current_cfg();
                let w = 300.0;
                let r = egui::Area::new(Id::new("pop_model"))
                    .order(egui::Order::Foreground)
                    .pivot(Align2::RIGHT_TOP)
                    .fixed_pos(anchor)
                    .show(ctx, |ui| {
                        frame.show(ui, |ui| {
                            ui.set_width(w);
                            ui.spacing_mut().item_spacing.y = 0.0;
                            for prov in Provider::ALL {
                                let inst = self.provider_installed(prov);
                                // The newer agents are listed only once they're found here.
                                if prov.is_acp() && inst != Some(true) && cfg.provider != prov {
                                    continue;
                                }
                                let status = match inst {
                                    Some(true) => "",
                                    Some(false) => "not installed",
                                    None => "checking…",
                                };
                                ui.horizontal(|ui| {
                                    ui.add_space(10.0);
                                    ui.label(RichText::new(prov.label()).size(12.0).color(p.muted));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.add_space(10.0);
                                        ui.label(RichText::new(status).size(11.5).color(p.faint));
                                    });
                                });
                                for (slug, name) in prov.models() {
                                    let sel = cfg.provider == prov && cfg.model == *slug;
                                    let icon = provider_icon(prov);
                                    if self.menu_row(ui, Some(icon), name, "", sel, w).clicked() {
                                        let mut c = cfg.clone();
                                        c.provider = prov;
                                        c.model = slug.to_string();
                                        actions.push(Action::SetCfg(c));
                                    }
                                }
                                ui.add_space(4.0);
                            }
                            // Any model id the agent knows, for models newer than this list.
                            let listed = cfg.provider.models().iter().any(|(s, _)| *s == cfg.model);
                            if !listed {
                                let icon = provider_icon(cfg.provider);
                                self.menu_row(ui, Some(icon), &model_chip_name(cfg.provider, &cfg.model), "custom", true, w);
                            }
                            ui.horizontal(|ui| {
                                ui.add_space(8.0);
                                let te = ui.add(
                                    egui::TextEdit::singleline(&mut self.custom_model)
                                        .hint_text("Other model, e.g. claude-fable-5-2")
                                        .desired_width(w - 70.0)
                                        .font(egui::TextStyle::Monospace),
                                );
                                let enter = te.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                                let slug = self.custom_model.trim().to_string();
                                if (ui.add_enabled(!slug.is_empty(), egui::Button::new("Use")).clicked() || enter) && !slug.is_empty() {
                                    let mut c = cfg.clone();
                                    // A typed id stays with the agent already picked when that
                                    // agent lists its own models (Command Code, agy...).
                                    c.provider = if cfg.provider.is_acp() {
                                        cfg.provider
                                    } else if slug.starts_with("claude") || ["fable", "opus", "sonnet", "haiku"].contains(&slug.as_str()) {
                                        Provider::Claude
                                    } else {
                                        Provider::Codex
                                    };
                                    c.model = slug;
                                    self.custom_model.clear();
                                    actions.push(Action::SetCfg(c));
                                }
                            });
                            ui.add_space(4.0);
                            ui.separator();
                            ui.horizontal(|ui| {
                                ui.add_space(10.0);
                                ui.label(RichText::new("Effort").size(12.0).color(p.muted));
                            });
                            ui.horizontal(|ui| {
                                ui.add_space(6.0);
                                ui.spacing_mut().item_spacing.x = 4.0;
                                for e in Effort::ALL {
                                    let on = cfg.effort == e;
                                    let b = egui::Button::new(RichText::new(e.label()).size(12.5).color(if on { p.text } else { p.muted }))
                                        .fill(if on { p.selected } else { Color32::TRANSPARENT })
                                        .corner_radius(7);
                                    if ui.add(b).clicked() {
                                        let mut c = cfg.clone();
                                        c.effort = e;
                                        actions.push(Action::SetCfg(c));
                                    }
                                }
                            });
                            ui.add_space(6.0);
                            ui.separator();
                            let plan_label = if cfg.plan { "Plan mode is on" } else { "Plan mode" };
                            if self.menu_row(ui, Some(Icon::Board), plan_label, "/plan", cfg.plan, w).on_hover_text("The agent plans first and changes nothing").clicked() {
                                let mut c = cfg.clone();
                                c.plan = !c.plan;
                                actions.push(Action::SetCfg(c));
                            }
                        });
                    })
                    .response
                    .rect;
                self.close_on_outside(ctx, r, actions);
            }
            Popup::Mode => {
                let cfg = self.current_cfg();
                let w = 330.0;
                let r = egui::Area::new(Id::new("pop_mode"))
                    .order(egui::Order::Foreground)
                    .pivot(Align2::RIGHT_TOP)
                    .fixed_pos(anchor)
                    .show(ctx, |ui| {
                        frame.show(ui, |ui| {
                            ui.set_width(w);
                            ui.spacing_mut().item_spacing.y = 0.0;
                            for m in RuntimeMode::ALL {
                                let (r, resp) = ui.allocate_exact_size(vec2(w, 48.0), Sense::click());
                                if resp.hovered() {
                                    ui.painter().rect_filled(r, p.r(7.0), p.hover);
                                }
                                let icon = match m {
                                    RuntimeMode::FullAccess => Icon::ShieldOff,
                                    RuntimeMode::Supervised => Icon::Shield,
                                    RuntimeMode::AutoAcceptEdits => Icon::Pen,
                                    RuntimeMode::Auto => Icon::Sparkles,
                                };
                                icons::draw(ui.painter(), Rect::from_center_size(pos2(r.left() + 18.0, r.top() + 16.0), vec2(15.0, 15.0)), icon, p.muted);
                                ui.painter().text(pos2(r.left() + 36.0, r.top() + 16.0), Align2::LEFT_CENTER, m.label(), FontId::proportional(14.0), p.text);
                                let dg = trunc(ui, m.description(), FontId::proportional(12.0), p.muted, w - 70.0);
                                ui.painter().galley(pos2(r.left() + 36.0, r.top() + 27.0), dg, p.muted);
                                if cfg.mode == m {
                                    icons::draw(ui.painter(), Rect::from_center_size(pos2(r.right() - 16.0, r.center().y), vec2(14.0, 14.0)), Icon::Check, p.text);
                                }
                                if resp.clicked() {
                                    let mut c = cfg.clone();
                                    c.mode = m;
                                    actions.push(Action::SetCfg(c));
                                    actions.push(Action::ClosePopup);
                                }
                            }
                        });
                    })
                    .response
                    .rect;
                self.close_on_outside(ctx, r, actions);
            }
            Popup::ProjectPicker | Popup::ProjectFilter => {
                let filter = self.popup == Popup::ProjectFilter;
                let w = 260.0;
                let mut projects = self.store.projects.clone();
                projects.sort_by(|a, b| b.updated.cmp(&a.updated));
                let r = egui::Area::new(Id::new("pop_proj"))
                    .order(egui::Order::Foreground)
                    .fixed_pos(anchor)
                    .show(ctx, |ui| {
                        frame.show(ui, |ui| {
                            ui.set_width(w);
                            ui.spacing_mut().item_spacing.y = 0.0;
                            let all = if filter { "All projects" } else { "No project" };
                            let sel_none = if filter { self.filter_project.is_none() } else { self.draft_project.is_none() };
                            if self.menu_row(ui, Some(Icon::Folder), all, "", sel_none, w).clicked() {
                                if filter {
                                    self.filter_project = None;
                                } else {
                                    actions.push(Action::NewThreadIn(None));
                                }
                                actions.push(Action::ClosePopup);
                            }
                            for pr in &projects {
                                let sel = if filter { self.filter_project == Some(pr.id) } else { self.draft_project == Some(pr.id) };
                                let (r, resp) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
                                if resp.hovered() {
                                    ui.painter().rect_filled(r, p.r(7.0), p.hover);
                                }
                                icons::avatar(ui.painter(), Rect::from_center_size(pos2(r.left() + 18.0, r.center().y), vec2(15.0, 15.0)), &pr.name);
                                let g = trunc(ui, &pr.name, FontId::proportional(14.0), p.text, w - 70.0);
                                ui.painter().galley(pos2(r.left() + 36.0, r.center().y - g.size().y / 2.0), g, p.text);
                                if sel {
                                    icons::draw(ui.painter(), Rect::from_center_size(pos2(r.right() - 16.0, r.center().y), vec2(14.0, 14.0)), Icon::Check, p.text);
                                }
                                let resp = resp.on_hover_text(&pr.path);
                                if resp.clicked() {
                                    if filter {
                                        self.filter_project = Some(pr.id);
                                    } else {
                                        actions.push(Action::NewThreadIn(Some(pr.id)));
                                    }
                                    actions.push(Action::ClosePopup);
                                }
                            }
                            if !filter {
                                ui.separator();
                                if self.menu_row(ui, Some(Icon::FolderPlus), "Add project…", "", false, w).clicked() {
                                    actions.push(Action::ClosePopup);
                                    actions.push(Action::AddProject);
                                }
                            }
                        });
                    })
                    .response
                    .rect;
                self.close_on_outside(ctx, r, actions);
            }
            Popup::AddScript => {
                let w = 300.0;
                let r = egui::Area::new(Id::new("pop_script"))
                    .order(egui::Order::Foreground)
                    .pivot(Align2::RIGHT_TOP)
                    .fixed_pos(anchor)
                    .show(ctx, |ui| {
                        frame.show(ui, |ui| {
                            ui.set_width(w);
                            ui.label(RichText::new("Add project script").font(theme::semibold(14.0)));
                            ui.add_space(4.0);
                            ui.add(egui::TextEdit::singleline(&mut self.script_name).hint_text("Name (e.g. Dev server)").desired_width(w - 12.0));
                            ui.add(egui::TextEdit::singleline(&mut self.script_cmd).hint_text("Command (e.g. pnpm test)").desired_width(w - 12.0).font(egui::TextStyle::Monospace));
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                if ui.add(egui::Button::new(RichText::new("Save").color(p.on_primary)).fill(p.primary)).clicked() {
                                    actions.push(Action::SaveScript);
                                }
                                if ui.button("Cancel").clicked() {
                                    actions.push(Action::ClosePopup);
                                }
                            });
                        });
                    })
                    .response
                    .rect;
                self.close_on_outside(ctx, r, actions);
            }
            Popup::About => {
                let r = egui::Area::new(Id::new("pop_about"))
                    .order(egui::Order::Foreground)
                    .pivot(Align2::LEFT_BOTTOM)
                    .fixed_pos(anchor)
                    .show(ctx, |ui| {
                        frame.show(ui, |ui| {
                            ui.set_width(260.0);
                            ui.label(RichText::new("Agent Switchyard").font(theme::semibold(15.0)));
                            ui.label(RichText::new(format!("Version {}", env!("CARGO_PKG_VERSION"))).color(p.muted));
                            ui.add_space(4.0);
                            ui.label(RichText::new("Runs your coding agents locally. Updates are installed by rebuilding.").size(12.5).color(p.muted));
                        });
                    })
                    .response
                    .rect;
                self.close_on_outside(ctx, r, actions);
            }
        }
    }
}

pub fn fmt_secs(s: u64) -> String {
    if s < 60 {
        format!("{s}s")
    } else {
        format!("{}m {:02}s", s / 60, s % 60)
    }
}

pub fn code_block(ui: &mut egui::Ui, code: &str, p: &Palette) {
    Frame::new()
        .fill(p.code_bg)
        .corner_radius(p.cr(8))
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::ScrollArea::horizontal().id_salt(ui.next_auto_id()).show(ui, |ui| {
                ui.add(egui::Label::new(RichText::new(code.trim_end()).monospace().size(12.5).color(p.text)).extend());
            });
        });
}

/// Inline **bold** and `code` inside one paragraph.
fn inline_job(text: &str, p: &Palette, size: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    let normal = TextFormat { font_id: FontId::proportional(size), color: p.text, ..Default::default() };
    let bold = TextFormat { font_id: theme::semibold(size), color: p.heading, ..Default::default() };
    let code = TextFormat { font_id: FontId::monospace(size - 1.5), color: p.text, background: p.code_bg, ..Default::default() };
    let mut rest = text;
    while !rest.is_empty() {
        let nb = rest.find("**");
        let nc = rest.find('`');
        match (nb, nc) {
            (Some(b), c) if c.map(|c| b < c).unwrap_or(true) => {
                job.append(&rest[..b], 0.0, normal.clone());
                let after = &rest[b + 2..];
                if let Some(e) = after.find("**") {
                    job.append(&after[..e], 0.0, bold.clone());
                    rest = &after[e + 2..];
                } else {
                    job.append(&rest[b..], 0.0, normal.clone());
                    rest = "";
                }
            }
            (_, Some(c)) => {
                job.append(&rest[..c], 0.0, normal.clone());
                let after = &rest[c + 1..];
                if let Some(e) = after.find('`') {
                    job.append(&after[..e], 0.0, code.clone());
                    rest = &after[e + 1..];
                } else {
                    job.append(&rest[c..], 0.0, normal.clone());
                    rest = "";
                }
            }
            _ => {
                job.append(rest, 0.0, normal.clone());
                rest = "";
            }
        }
    }
    job
}

/// A small Markdown renderer: headings, lists, code fences, bold and inline code.
/// The (neutral) mark shown beside an agent's models.
pub fn provider_icon(p: Provider) -> Icon {
    match p {
        Provider::Codex => Icon::Openai,
        Provider::Claude => Icon::Claude,
        Provider::CommandCode => Icon::Terminal,
        Provider::Antigravity | Provider::Gemini => Icon::Sparkles,
        Provider::Mistral => Icon::Server,
    }
}

pub fn markdown(ui: &mut egui::Ui, text: &str, p: &Palette) {
    let mut in_code = false;
    let mut code = String::new();
    for line in text.lines() {
        let t = line.trim_start();
        if t.starts_with("```") {
            if in_code {
                code_block(ui, &code, p);
                code.clear();
                in_code = false;
            } else {
                in_code = true;
            }
            continue;
        }
        if in_code {
            code.push_str(line);
            code.push('\n');
            continue;
        }
        if t.is_empty() {
            ui.add_space(4.0);
            continue;
        }
        let hashes = t.chars().take_while(|c| *c == '#').count();
        if hashes > 0 && t[hashes..].starts_with(' ') {
            let size = match hashes {
                1 => 20.0,
                2 => 18.0,
                _ => 16.0,
            };
            ui.add_space(4.0);
            ui.label(RichText::new(t[hashes..].trim()).font(theme::semibold(size)).color(p.heading));
            continue;
        }
        let bullet = ["- ", "* ", "• "].iter().find(|b| t.starts_with(**b)).map(|b| b.len());
        let numbered = {
            let d = t.chars().take_while(|c| c.is_ascii_digit()).count();
            (d > 0 && t[d..].starts_with(". ")).then_some(d + 2)
        };
        if let Some(n) = bullet.or(numbered) {
            let indent = (line.len() - t.len()) as f32 * 4.0;
            ui.horizontal_top(|ui| {
                ui.add_space(4.0 + indent);
                let marker = if bullet.is_some() { "•".to_string() } else { t[..n - 1].to_string() };
                ui.label(RichText::new(marker).size(15.0).color(p.muted));
                ui.add(egui::Label::new(inline_job(&t[n..], p, 15.0)).wrap());
            });
            continue;
        }
        ui.add(egui::Label::new(inline_job(line, p, 15.0)).wrap());
    }
    if in_code && !code.is_empty() {
        code_block(ui, &code, p);
    }
}
