//! Card component for displaying application information.

use egui::{Frame, RichText, Sense, Ui, Vec2};
use tm_domain::{AppRecord, StackKind};

/// A card displaying an application's information.
pub struct AppCard<'a> {
    app: &'a AppRecord,
    show_details: bool,
}

impl<'a> AppCard<'a> {
    /// Create a new app card for the given application record.
    pub fn new(app: &'a AppRecord) -> Self {
        Self {
            app,
            show_details: true,
        }
    }

    /// Set whether to show detailed information.
    pub fn show_details(mut self, show: bool) -> Self {
        self.show_details = show;
        self
    }

    /// Render the card in the given UI.
    pub fn ui(self, ui: &mut Ui) {
        Frame::group(ui.style())
            .inner_margin(12.0)
            .show(ui, |ui| {
                ui.set_min_width(280.0);

                // App name and stack badge
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(&self.app.name)
                            .size(16.0)
                            .strong()
                            .color(ui.style().visuals.text_color()),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        Self::stack_badge(ui, self.app.stack.kind);
                    });
                });

                ui.separator();

                if self.show_details {
                    // Source folder
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Thư mục: ")
                                .size(12.0)
                                .color(ui.style().visuals.weak_text_color()),
                        );
                        ui.label(
                            RichText::new(self.app.source_root.display().to_string())
                                .size(12.0)
                                .color(ui.style().visuals.text_color())
                                .monospace(),
                        );
                    });

                    ui.add_space(4.0);

                    // Package manager
                    if let Some(pm) = &self.app.stack.package_manager {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Quản lý gói: ")
                                    .size(12.0)
                                    .color(ui.style().visuals.weak_text_color()),
                            );
                            ui.label(
                                RichText::new(pm.as_str())
                                    .size(12.0)
                                    .color(ui.style().visuals.text_color())
                                    .strong(),
                            );
                        });
                    }

                    ui.add_space(4.0);

                    // Evidence
                    if !self.app.stack.evidence.is_empty() {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Bằng chứng: ")
                                    .size(12.0)
                                    .color(ui.style().visuals.weak_text_color()),
                            );
                            ui.label(
                                RichText::new(self.app.stack.evidence.join(", "))
                                    .size(12.0)
                                    .color(ui.style().visuals.text_color())
                                    .italics(),
                            );
                        });
                    }

                    ui.add_space(4.0);

                    // App ID
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("ID: ")
                                .size(11.0)
                                .color(ui.style().visuals.weak_text_color()),
                        );
                        ui.label(
                            RichText::new(self.app.id.as_str())
                                .size(11.0)
                                .color(ui.style().visuals.weak_text_color())
                                .monospace(),
                        );
                    });
                }
            });
    }

    /// Render a stack kind badge.
    fn stack_badge(ui: &mut Ui, kind: StackKind) {
        let (text, color) = match kind {
            StackKind::Node => ("Node", egui::Color32::from_rgb(0x68, 0xa0, 0x63)),
            StackKind::Nuxt => ("Nuxt", egui::Color32::from_rgb(0x00, 0xc4, 0x8c)),
            StackKind::Next => ("Next.js", egui::Color32::from_rgb(0x00, 0x00, 0x00)),
            StackKind::Vite => ("Vite", egui::Color32::from_rgb(0xff, 0x87, 0x00)),
            StackKind::Rust => ("Rust", egui::Color32::from_rgb(0xde, 0x4e, 0x1a)),
            StackKind::Generic => ("Generic", egui::Color32::from_gray(120)),
        };

        let rect = ui.allocate_response(Vec2::new(60.0, 22.0), Sense::hover()).rect;
        let painter = ui.painter();
        painter.rect_filled(rect, 4.0, color);
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            text,
            egui::FontId::proportional(11.0),
            egui::Color32::WHITE,
        );
    }
}