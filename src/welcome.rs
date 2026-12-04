//! The first-start welcome: which agents are here, adding a first project, and getting
//! apsolut-agents. Shown on the start screen until a project is added or it's closed.

use crate::app::{Action, App, Route, SettingsSection};
use crate::model::Provider;
use crate::theme;
use eframe::egui::{self, vec2, Frame, Margin, Rect, RichText, Stroke, UiBuilder};

impl App {
    /// Whether the start screen shows the welcome instead of the usual question.
    pub fn show_welcome(&self) -> bool {
        !self.store.settings.welcome_done && self.store.projects.is_empty()
    }

    pub fn welcome_view(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let p = self.palette;
        let area = ui.max_rect();
        let w = 640.0_f32.min(area.width() - 48.0);
        let col = Rect::from_min_size(egui::pos2(area.center().x - w / 2.0, area.top()), vec2(w, area.height()));
        let mut ui = ui.new_child(UiBuilder::new().max_rect(col));
        egui::ScrollArea::vertical().id_salt("welcome").auto_shrink([false, false]).show(&mut ui, |ui| {
            ui.set_width(w);
            ui.add_space((area.height() * 0.08).clamp(24.0, 80.0));
            ui.label(RichText::new("Welcome to Agent Switchyard").font(theme::semibold(30.0)).color(p.heading));
            ui.add_space(4.0);
            ui.add(
                egui::Label::new(
                    RichText::new("Your coding agents, one project at a time: chat with them, approve what they do, queue the next prompts and keep a terminal beside them.")
                        .size(15.0)
                        .color(p.muted),
                )
                .wrap(),
            );
            ui.add_space(18.0);

            // 1. Agents.
            self.welcome_step(ui, w, "1", "Your agents", "Agent Switchyard starts the agents already on this computer, signed in with your own accounts. You need at least one.", |app, ui, actions| {
                let p = app.palette;
                egui::Grid::new("welcome_agents").num_columns(2).spacing(vec2(18.0, 4.0)).show(ui, |ui| {
                    for prov in Provider::ALL {
                        ui.label(RichText::new(prov.label()).size(13.0).color(p.text));
                        let (t, c) = match app.versions.get(&prov) {
                            Some(Some(v)) => (format!("✔ {v}"), p.success),
                            Some(None) => ("not found".to_string(), p.faint),
                            None => ("checking…".to_string(), p.faint),
                        };
                        ui.label(RichText::new(t).size(12.5).color(c));
                        ui.end_row();
                    }
                });
                ui.add_space(4.0);
                if ui.button("Agent settings").clicked() {
                    app.settings_section = SettingsSection::Providers;
                    actions.push(Action::Go(Route::Settings));
                }
            }, actions);

            // 2. A project.
            self.welcome_step(ui, w, "2", "Add a project", "Pick a folder with your code. Chats, the terminal and the changes panel follow the project you're in.", |app, ui, actions| {
                let p = app.palette;
                if ui.add(egui::Button::new(RichText::new("Add a project folder").color(p.on_primary)).fill(p.primary).corner_radius(p.cr(7))).clicked() {
                    actions.push(Action::AddProject);
                }
            }, actions);

            // 3. apsolut-agents.
            self.welcome_step(
                ui,
                w,
                "3",
                "Optional: apsolut-agents",
                "Write task cards in the evening, review verified branches in the morning. apsolut-agents lets an agent work through your cards overnight, each in its own branch; Agent Switchyard shows its board for every project that uses it.",
                |app, ui, actions| {
                    let p = app.palette;
                    match crate::harness::find_clone(&app.store.settings.harness_repo, &app.store.projects) {
                        Some(c) => {
                            ui.label(RichText::new(format!("✔ Found at {}", crate::harness::shown_path(&c))).size(12.5).color(p.success));
                        }
                        None => app.harness_get_row(ui, actions),
                    }
                },
                actions,
            );

            ui.add_space(14.0);
            ui.horizontal(|ui| {
                if ui.button(RichText::new("Start chatting").size(14.0)).clicked() {
                    self.store.settings.welcome_done = true;
                    self.dirty = true;
                }
                ui.label(RichText::new("You can do all of this later; Settings has the same options.").size(12.0).color(p.faint));
            });
            ui.add_space(24.0);
        });
    }

    fn welcome_step(
        &mut self,
        ui: &mut egui::Ui,
        w: f32,
        n: &str,
        title: &str,
        text: &str,
        body: impl FnOnce(&mut App, &mut egui::Ui, &mut Vec<Action>),
        actions: &mut Vec<Action>,
    ) {
        let p = self.palette;
        Frame::new()
            .fill(if p.dark { p.composer } else { p.hover.gamma_multiply(0.5) })
            .stroke(Stroke::new(1.0, p.sidebar_border))
            .corner_radius(p.cr(12))
            .inner_margin(Margin::symmetric(18, 14))
            .show(ui, |ui| {
                ui.set_width(w - 36.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(n).font(theme::semibold(15.0)).color(p.primary));
                    ui.label(RichText::new(title).font(theme::semibold(15.5)).color(p.heading));
                });
                ui.add(egui::Label::new(RichText::new(text).size(13.0).color(p.muted)).wrap());
                ui.add_space(8.0);
                body(self, ui, actions);
            });
        ui.add_space(10.0);
    }
}
