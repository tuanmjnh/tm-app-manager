//! Settings screen (spec §4.10): General / Storage / Runtime / Ports / Network / Advanced.

use egui::{Color32, Grid, RichText, ScrollArea, TextEdit, Ui};

use crate::app_state::{GlobalField, PickTarget, PortEdge, PortEnv, RuntimeField, ShellState};
use crate::components::folder_picker_button;

pub fn show(ui: &mut Ui, state: &mut ShellState) {
    ui.add_space(8.0);
    ui.heading("Cài đặt");
    ui.add_space(6.0);
    ui.separator();
    ui.add_space(10.0);

    let Some(Ok(settings)) = state.settings.clone() else {
        ui.label(
            RichText::new("Đang tải settings.json…")
                .color(Color32::from_rgb(255, 152, 0)),
        );
        return;
    };

    ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        // General — theme & language (spec §4.10)
        ui.label(RichText::new("General").strong().size(16.0));
        ui.add_space(4.0);
        Grid::new("settings-general").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label("Chế độ giao diện");
            let theme = settings.ui.theme.clone();
            ui.horizontal(|ui| {
                for choice in tm_core::settings::THEME_CHOICES {
                    if ui
                        .selectable_label(theme == choice, theme_label(choice))
                        .clicked()
                    {
                        state.set_theme(choice);
                        ui.ctx().request_repaint();
                    }
                }
            });
            ui.end_row();

            ui.label("Ngôn ngữ");
            ui.label(RichText::new(settings.ui.language.clone()).weak());
            ui.end_row();
        });
        ui.add_space(16.0);

        // Storage — six roots (spec §3.4)
        ui.label(RichText::new("Storage").strong().size(16.0));
        ui.add_space(4.0);
        ui.label(
            RichText::new("Sáu thư mục gốc toàn cục dùng cho mọi ứng dụng.")
                .weak()
                .small(),
        );
        ui.add_space(4.0);
        Grid::new("settings-storage")
            .num_columns(3)
            .spacing([10.0, 8.0])
            .striped(true)
            .show(ui, |ui| {
                ui.label(RichText::new("Rễ").strong());
                ui.label(RichText::new("Đường dẫn").strong());
                ui.label(RichText::new("").strong());
                for field in GlobalField::ALL {
                    let text = state.global_root_text(field);
                    ui.label(RichText::new(field.label()).strong());

                    let mut path_text = text.clone();
                    ui.add(TextEdit::singleline(&mut path_text).desired_width(320.0));
                    if path_text != text {
                        state.set_global_root(field, &path_text);
                    }

                    let picker = folder_picker_button(ui, "📁", !state.picking_folder)
                        .on_hover_text(format!("Chọn {} root", field.label()));
                    if picker.clicked() {
                        state.pick_folder(PickTarget::Global(field));
                    }
                    ui.end_row();
                }
            });
        ui.add_space(16.0);

        // Runtime — engine limits (spec §4.10)
        ui.label(RichText::new("Runtime").strong().size(16.0));
        ui.add_space(4.0);
        Grid::new("settings-runtime")
            .num_columns(3)
            .spacing([10.0, 6.0])
            .striped(true)
            .show(ui, |ui| {
                for field in RuntimeField::ALL {
                    ui.label(field.label());
                    let limits = field.limits();
                    let mut text = state.runtime_text(field).to_string();
                    ui.add(
                        TextEdit::singleline(&mut text)
                            .desired_width(90.0)
                            .id_salt(("settings-runtime", field.label())),
                    );
                    if text != state.runtime_text(field) {
                        state.set_runtime_text(field, &text);
                    }
                    ui.label(RichText::new(format!("Giới hạn {limits}")).weak().small());
                    ui.end_row();
                }
            });
        ui.add_space(16.0);

        // Ports — suggested ranges per environment (spec §4.9)
        ui.label(RichText::new("Ports").strong().size(16.0));
        ui.add_space(4.0);
        Grid::new("settings-ports")
            .num_columns(3)
            .spacing([10.0, 6.0])
            .striped(true)
            .show(ui, |ui| {
                ui.label(RichText::new("Môi trường").strong());
                ui.label(RichText::new("Bắt đầu").strong());
                ui.label(RichText::new("Kết thúc").strong());
                ui.end_row();
                for env in PortEnv::ALL {
                    ui.label(env.label());
                    for edge in [PortEdge::Start, PortEdge::End] {
                        let mut text = state.port_text(env, edge).to_string();
                        ui.add(
                            TextEdit::singleline(&mut text)
                                .desired_width(90.0)
                                .id_salt(("settings-port", env.label(), edge.label())),
                        );
                        if text != state.port_text(env, edge) {
                            state.set_port_text(env, edge, &text);
                        }
                    }
                    ui.end_row();
                }
            });
        ui.add_space(6.0);
        let limits = format!(
            "Dải cổng hợp lệ {}..{}, gợi ý chứ không bắt buộc.",
            tm_core::settings::PORT_BOUNDS.0, tm_core::settings::PORT_BOUNDS.1
        );
        ui.horizontal(|ui| {
            ui.label("Khi cổng bị chiếm");
            let mut behavior = state.port_conflict().unwrap_or_default();
            egui::ComboBox::from_id_salt("settings-port-conflict")
                .width(180.0)
                .selected_text(conflict_label(behavior))
                .show_ui(ui, |ui| {
                    for choice in tm_core::settings::PORT_CONFLICT_CHOICES {
                        ui.selectable_value(&mut behavior, choice, conflict_label(choice));
                    }
                });
            if behavior != state.port_conflict().unwrap_or_default() {
                state.set_port_conflict(behavior);
            }
        });
        ui.label(RichText::new(limits).weak().small());
        ui.add_space(16.0);

        // Network — loopback unless the user opts in (spec §4.9)
        ui.label(RichText::new("Network").strong().size(16.0));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("Bind host");
            let mut host = state.bind_host();
            egui::ComboBox::from_id_salt("settings-bind-host")
                .width(140.0)
                .selected_text(host.clone())
                .show_ui(ui, |ui| {
                    for choice in tm_core::settings::BIND_HOST_CHOICES {
                        ui.selectable_value(&mut host, choice.to_string(), choice);
                    }
                });
            if host != state.bind_host() {
                state.set_bind_host(&host);
            }
        });
        ui.add_space(4.0);
        let mut public = state.public_access();
        ui.checkbox(&mut public, "Cho phép truy cập từ mạng công cộng");
        if public != state.public_access() {
            state.set_public_access(public);
        }
        ui.label(
            RichText::new(if public {
                "Đang bật: mọi thiết bị trong mạng LAN có thể tiếp cận. Cân nhắc kỹ trước khi lưu."
            } else {
                "Mặc định chỉ máy này truy cập được (loopback)."
            })
            .weak()
            .small(),
        );
        ui.add_space(16.0);

        render_violations(ui, state);
        ui.add_space(16.0);

        // Advanced — diagnostics only for now
        ui.label(RichText::new("Advanced").strong().size(16.0));
        ui.add_space(4.0);
        let version = state
            .schema_version()
            .map(|v| v.to_string())
            .unwrap_or_else(|| "?".to_string());
        ui.label(
            RichText::new(format!(
                "schemaVersion {version} · tm-core {}",
                tm_core::VERSION
            ))
            .weak()
            .small(),
        );
        ui.label(
            RichText::new("Xuất/nhập cấu hình và trạng thái migration sẽ có ở phase sau.")
                .weak()
                .small(),
        );

        ui.add_space(20.0);
        ui.horizontal(|ui| {
            if state.settings_saving {
                ui.label(RichText::new("Đang lưu…").weak());
            } else if ui.button("💾 Lưu cài đặt").clicked() {
                state.request_settings_save();
            }
        });

        render_status(ui, state);
    });
}

/// Out-of-range settings as tm-core reports them. Spec §6: state needs words, not only color.
fn render_violations(ui: &mut Ui, state: &mut ShellState) {
    let problems = state.settings_violations();
    if problems.is_empty() {
        ui.label(
            RichText::new("✓ Cài đặt nằm trong giới hạn cho phép.").color(color_ok()),
        );
        return;
    }
    ui.label(
        RichText::new(format!(
            "⚠ {} giá trị ngoài giới hạn — sửa trước khi lưu:",
            problems.len()
        ))
        .color(Color32::from_rgb(244, 67, 54)),
    );
    for problem in problems {
        ui.label(RichText::new(format!("• {problem}")).color(Color32::from_rgb(244, 67, 54)));
    }
}

fn render_status(ui: &mut Ui, state: &mut ShellState) {
    let Some(result) = state.save_status.as_ref() else {
        return;
    };
    ui.add_space(8.0);
    match result {
        Ok(()) => {
            ui.label(RichText::new("Đã lưu settings.json.").color(color_ok()));
        }
        Err(message) => {
            ui.label(
                RichText::new(format!("Không lưu được: {message}")).color(Color32::from_rgb(244, 67, 54)),
            );
        }
    };
}

fn color_ok() -> Color32 {
    Color32::from_rgb(76, 175, 80)
}

fn conflict_label(behavior: tm_core::settings::PortConflict) -> &'static str {
    match behavior {
        tm_core::settings::PortConflict::NextFree => "Lấy cổng trống kế tiếp",
        tm_core::settings::PortConflict::AskOverride => "Hỏi để chọn cổng khác",
    }
}

fn theme_label(choice: &str) -> &'static str {
    match choice {
        "light" => "Sáng",
        "dark" => "Tối",
        _ => "Theo hệ thống",
    }
}
