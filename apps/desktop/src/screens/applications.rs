//! Ứng dụng: danh sách ứng dụng đã đăng ký trong registry + quét thư mục.

use egui::{Button, Grid, RichText, ScrollArea, TextEdit, Ui};

use crate::app_state::ShellState;
use crate::components::{AppCard, folder_picker_button};

pub fn show(ui: &mut Ui, state: &mut ShellState) {
    ui.add_space(8.0);
    ui.heading("Ứng dụng");
    ui.add_space(6.0);
    ui.separator();
    ui.add_space(10.0);

    ui.horizontal(|ui| {
        ui.strong("Quét thư mục:");
        ui.add_space(8.0);
        let response = ui.add(
            TextEdit::singleline(&mut state.scan_input)
                .hint_text("Nhập đường dẫn thư mục để quét…")
                .desired_width(400.0),
        );
        let typed = std::path::PathBuf::from(state.scan_input.trim());
        let has_input = !state.scan_input.trim().is_empty();

        if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && has_input {
            state.scan(typed.clone());
        }
        if ui.add_enabled(has_input, Button::new("Quét")).clicked() {
            state.scan(typed.clone());
        }
        ui.add_space(12.0);

        if folder_picker_button(ui, "📁 Chọn thư mục…", !state.picking_folder).clicked() {
            state.pick_folder(crate::app_state::PickTarget::Scan);
        }
    });

    ui.add_space(6.0);
    if state.picking_folder {
        ui.label(RichText::new("Đang mở hộp thoại chọn thư mục…").weak());
    } else if let Some(picked) = &state.last_picked {
        ui.label(RichText::new(format!("Thư mục đã chọn: {}", picked.display())).weak());
    }
    ui.add_space(8.0);

    // Show discovery progress or results
    match &state.discovery {
        Some(Ok(report)) => {
            if !report.stacks.is_empty() {
                ui.strong("Gợi ý stack cho thư mục vừa quét:");
                ui.add_space(4.0);
                Grid::new("suggested_stacks")
                    .num_columns(3)
                    .spacing([16.0, 6.0])
                    .show(ui, |ui| {
                        ui.strong("Stack");
                        ui.strong("Package Manager");
                        ui.strong("Bằng chứng");
                        ui.end_row();
                        for suggestion in &report.stacks {
                            ui.label(stack_label(suggestion.kind));
                            ui.label(suggestion.package_manager.map(|pm| pm.as_str().to_string()).unwrap_or_default());
                            ui.monospace(suggestion.evidence.join(", "));
                            ui.end_row();
                        }
                    });
                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);
            }
        }
        Some(Err(err)) => {
            ui.colored_label(egui::Color32::from_rgb(244, 67, 54), format!("Lỗi quét: {err}"));
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);
        }
        None => {
            ui.label(RichText::new("Đang quét…").weak());
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);
        }
    }

    // Registered apps list - using AppCard component, filtered by search query
    let apps = state
        .apps()
        .into_iter()
        .filter(|app| state.matches_query(&app.name, app.id.as_str()))
        .collect::<Vec<_>>();
    if state.registry.is_none() {
        ui.label(RichText::new("Đang tải registry…").weak());
        return;
    }
    if let Some(Err(err)) = &state.registry {
        ui.colored_label(egui::Color32::from_rgb(244, 67, 54), format!("Không đọc được registry: {err}"));
        return;
    }
    if apps.is_empty() {
        ui.label(
            RichText::new("Chưa có ứng dụng nào được đăng ký. Dùng lệnh `tm-app-manager app add` trong CLI để thêm.")
                .weak(),
        );
        return;
    }

    ui.strong("Ứng dụng đã đăng ký");
    ui.add_space(6.0);

    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            Grid::new("apps")
                .num_columns(4)
                .striped(true)
                .spacing([20.0, 8.0])
                .min_col_width(160.0)
                .show(ui, |ui| {
                    for header in ["Tên", "ID", "Thư mục nguồn", "Stack"] {
                        ui.strong(header);
                    }
                    ui.end_row();
                    for app in &apps {
                        ui.label(&app.name);
                        ui.monospace(&app.id);
                        ui.monospace(app.source_root.display().to_string());
                        ui.label(format!("{} / {}", app.stack_kind, app.package_manager));
                        ui.end_row();
                    }
                });

            ui.add_space(16.0);
            ui.separator();
            ui.add_space(8.0);

            // Card-based view for registered apps
            if state.search_active() {
                ui.weak("Kết quả tìm kiếm: chỉ hiển thị danh sách lọc ở trên.");
            } else {
                ui.strong("Chi tiết ứng dụng");
                ui.add_space(6.0);
                if let Some(registry) = state.registry.as_ref().and_then(|r| r.as_ref().ok()) {
                    for record in &registry.apps {
                        if state.matches_query(&record.name, record.id.as_str()) {
                            AppCard::new(record).ui(ui);
                            ui.add_space(8.0);
                        }
                    }
                }
            }
        });
}

fn stack_label(kind: tm_domain::StackKind) -> String {
    match kind {
        tm_domain::StackKind::Node => "Node.js".into(),
        tm_domain::StackKind::Nuxt => "Nuxt".into(),
        tm_domain::StackKind::Next => "Next.js".into(),
        tm_domain::StackKind::Vite => "Vite".into(),
        tm_domain::StackKind::Rust => "Rust".into(),
        tm_domain::StackKind::Generic => "Khác".into(),
    }
}
