//! Workspace: xem và sửa đường dẫn của từng ứng dụng (spec §4.4).

use std::path::{Component, Path};

use egui::{Color32, Grid, RichText, ScrollArea, TextEdit, Ui};
use tm_core::paths::Severity;
use tm_domain::PathKey;

use crate::app_state::{PickTarget, ShellState};
use crate::components::folder_picker_button;

pub fn show(ui: &mut Ui, state: &mut ShellState) {
    ui.add_space(8.0);
    ui.heading("Workspace");
    ui.add_space(6.0);
    ui.separator();
    ui.add_space(10.0);

    let apps = state
        .registry_apps()
        .into_iter()
        .filter(|app| state.matches_query(&app.name, app.id.as_str()))
        .collect::<Vec<_>>();
    if apps.is_empty() {
        ui.label(
            RichText::new("Chưa có ứng dụng nào trong registry. Hãy quét thư mục trước.")
                .color(Color32::from_rgb(255, 152, 0)),
        );
        return;
    }

    ui.label("Chọn ứng dụng:");
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        for app in apps {
            let active = state
                .workspace_edit
                .as_ref()
                .is_some_and(|edit| edit.id == app.id);
            if ui.selectable_label(active, app.name.clone()).clicked() {
                state.open_workspace(app);
            }
        }
    });
    ui.add_space(10.0);

    let Some(draft) = state.workspace_draft() else {
        ui.label(RichText::new("Chọn một ứng dụng để xem đường dẫn workspace.").weak());
        return;
    };

    let Some(effective) = state.workspace_effective() else {
        ui.label(
            RichText::new("Chưa đọc được settings.json nên không tính được đường dẫn mặc định.")
                .color(Color32::from_rgb(255, 152, 0)),
        );
        return;
    };

    ui.group(|ui| {
        ui.label(RichText::new(draft.name.clone()).strong().size(18.0));
        ui.label(format!("Thư mục nguồn: {}", draft.source_root.display()));
        ui.add_space(8.0);

        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                Grid::new("workspace-paths")
                    .num_columns(5)
                    .spacing([10.0, 8.0])
                    .striped(true)
                    .show(ui, |ui| {
                        for text in ["Rễ", "Đường dẫn hiệu dụng", "Ghi đè", "Chọn", "Mặc định"] {
                            ui.label(RichText::new(text).strong());
                        }
                        for (index, key) in PathKey::ALL.into_iter().enumerate() {
                            render_row(ui, state, &effective, &draft.source_root, index, key);
                        }
                    });
            });
    });

    ui.add_space(10.0);
    ui.horizontal(|ui| {
        if ui.button("Kiểm tra đường dẫn").clicked() {
            state.request_workspace_validate();
        }
        if state.workspace_confirm {
            ui.label(RichText::new("Lưu thay đổi?").strong());
            if ui.button("Xác nhận").clicked() {
                state.workspace_confirm = false;
                state.request_workspace_save();
            }
            if ui.button("Hủy").clicked() {
                state.workspace_confirm = false;
            }
        } else {
            let enabled = !state.workspace_saving && !state.workspace_blocked();
            if ui
                .add_enabled(enabled, egui::Button::new("💾 Áp dụng"))
                .clicked()
            {
                state.workspace_confirm = true;
            }
            if state.workspace_saving {
                ui.label(RichText::new("Đang lưu…").weak());
            }
        }
    });

    if state.picking_folder {
        ui.add_space(6.0);
        ui.label(RichText::new("Đang mở hộp thoại chọn thư mục…").weak());
    }

    render_status(ui, state);
    render_issues(ui, state);
}

fn render_row(
    ui: &mut Ui,
    state: &mut ShellState,
    effective: &tm_domain::EffectivePaths,
    source_root: &Path,
    index: usize,
    key: PathKey,
) {
    let path = effective.get(key);
    ui.label(RichText::new(key.as_str()).strong());

    ui.vertical(|ui| {
        ui.label(RichText::new(path.display().to_string()).monospace());
        ui.label(
            RichText::new(layout_tag(path, source_root))
                .weak()
                .size(11.0),
        );
    });

    let mut text = state.workspace_override_text[index].clone();
    ui.add(
        TextEdit::singleline(&mut text)
            .hint_text("theo mặc định")
            .desired_width(220.0),
    );
    if text != state.workspace_override_text[index] {
        state.set_workspace_override(key, &text);
    }

    let picker = folder_picker_button(ui, "📁", !state.picking_folder)
        .on_hover_text("Chọn thư mục cho rễ này");
    if picker.clicked() {
        state.pick_folder(PickTarget::Workspace(key));
    }

    let has_override = state.workspace_has_override(key);
    let reset = ui
        .add_enabled(has_override, egui::Button::new("↺"))
        .on_hover_text("Trở về mặc định");
    if reset.clicked() {
        state.reset_workspace_field(key);
    }
}

/// `inside source root / same volume` summary for one root (spec §4.4).
fn layout_tag(path: &Path, source_root: &Path) -> String {
    let inside = is_same_or_inside(path, source_root);
    let same_volume = volume(path) == volume(source_root);
    match (inside, same_volume) {
        (true, true) => "trong thư mục nguồn · cùng ổ".to_string(),
        (false, true) => "ngoài thư mục nguồn · cùng ổ".to_string(),
        (true, false) => "trong thư mục nguồn · ổ khác".to_string(),
        (false, false) => "ngoài thư mục nguồn · ổ khác".to_string(),
    }
}

fn volume(path: &Path) -> String {
    match path.components().next() {
        Some(Component::Prefix(prefix)) => prefix.as_os_str().to_string_lossy().into_owned(),
        Some(Component::RootDir) => "/".to_string(),
        _ => String::new(),
    }
}

fn is_same_or_inside(child: &Path, parent: &Path) -> bool {
    let norm = |path: &Path| {
        let text = path.to_string_lossy().replace('\\', "/");
        let trimmed = text.trim_end_matches('/');
        if cfg!(windows) {
            trimmed.to_lowercase()
        } else {
            trimmed.to_string()
        }
    };
    let child = norm(child);
    let parent = norm(parent);
    child == parent || child.starts_with(&format!("{parent}/"))
}

fn render_status(ui: &mut Ui, state: &mut ShellState) {
    let Some(result) = state.save_status.as_ref() else {
        return;
    };
    ui.add_space(8.0);
    match result {
        Ok(()) => {
            ui.label(RichText::new("Đã lưu registry.").color(color_ok()));
        }
        Err(message) => {
            ui.label(
                RichText::new(format!("Không lưu được: {message}")).color(Color32::from_rgb(244, 67, 54)),
            );
        }
    };
}

fn render_issues(ui: &mut Ui, state: &mut ShellState) {
    let Some(issues) = state.workspace_issues.clone() else {
        return;
    };
    ui.add_space(10.0);
    ui.label(RichText::new("Kết quả kiểm tra đường dẫn").strong());
    if issues.is_empty() {
        ui.label(RichText::new("Đường dẫn hợp lệ, không có cảnh báo.").color(color_ok()));
        return;
    }
    for issue in issues {
        ui.horizontal(|ui| {
            ui.label(RichText::new(severity_mark(issue.severity)).color(severity_color(issue.severity)));
            ui.label(issue.detail.clone());
        });
    }
}

fn color_ok() -> Color32 {
    Color32::from_rgb(76, 175, 80)
}

fn severity_mark(severity: Severity) -> &'static str {
    match severity {
        Severity::Fail => "✕",
        Severity::Warn => "⚠",
    }
}

fn severity_color(severity: Severity) -> Color32 {
    match severity {
        Severity::Fail => Color32::from_rgb(244, 67, 54),
        Severity::Warn => Color32::from_rgb(255, 152, 0),
    }
}
