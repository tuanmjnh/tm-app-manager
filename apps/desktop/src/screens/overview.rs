//! Tổng quan: tình trạng hệ thống (doctor) và các đường dẫn mặc định (settings).

use egui::{Color32, Grid, RichText, ScrollArea, Ui};

use crate::app_state::ShellState;
use tm_core::doctor::CheckStatus;

pub fn show(ui: &mut Ui, state: &mut ShellState) {
    ui.add_space(8.0);
    ui.heading("Tổng quan");
    ui.add_space(6.0);
    ui.separator();
    ui.add_space(10.0);

    ui.columns(3, |cols| {
        cols[0].group(|ui| {
            ui.strong("Nền tảng");
            ui.add_space(2.0);
            ui.label(&state.platform_name);
        });
        cols[1].group(|ui| {
            ui.strong("Tình trạng hệ thống");
            ui.add_space(2.0);
            match &state.doctor {
                Some(Ok(report)) => {
                    if report.is_healthy() {
                        ui.colored_label(Color32::from_rgb(76, 175, 80), "Sẵn sàng");
                    } else {
                        ui.colored_label(Color32::from_rgb(255, 152, 0), "Cần kiểm tra");
                    }
                }
                Some(Err(err)) => {
                    ui.colored_label(Color32::from_rgb(244, 67, 54), "Lỗi");
                    ui.label(RichText::new(err).weak());
                }
                None => {
                    ui.label(RichText::new("Đang kiểm tra…").weak());
                }
            }
        });
        cols[2].group(|ui| {
            ui.strong("Phiên bản");
            ui.add_space(2.0);
            ui.label(format!("Core v{}", tm_core::VERSION));
            if let Some(Ok(report)) = &state.doctor {
                ui.label(RichText::new(format!("Schema v{}", report.schema_version)).weak());
            }
        });
    });

    ui.add_space(12.0);
    ui.separator();
    ui.add_space(8.0);
    ui.strong("Đường dẫn mặc định");
    ui.add_space(4.0);

    match &state.settings {
        Some(Ok(settings)) => {
            let p = &settings.paths;
            Grid::new("paths").num_columns(2).spacing([24.0, 6.0]).show(ui, |ui| {
                for (label, value) in [
                    ("Production", &p.production_root),
                    ("Data", &p.data_root),
                    ("Config", &p.config_root),
                    ("Logs", &p.logs_root),
                    ("Cache", &p.cache_root),
                    ("Backups", &p.backups_root),
                ] {
                    ui.label(RichText::new(label).weak());
                    ui.monospace(value.display().to_string());
                    ui.end_row();
                }
            });
        }
        Some(Err(err)) => {
            ui.label(RichText::new(format!("Không đọc được cấu hình: {err}")).weak());
        }
        None => {
            ui.label(RichText::new("Đang tải cấu hình…").weak());
        }
    }

    ui.add_space(12.0);
    ui.separator();
    ui.add_space(8.0);
    ui.strong("Kiểm tra hệ thống");
    ui.add_space(4.0);

    match &state.doctor {
        Some(Ok(report)) => {
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    Grid::new("doctor_checks")
                        .num_columns(3)
                        .striped(true)
                        .spacing([20.0, 6.0])
                        .min_col_width(140.0)
                        .show(ui, |ui| {
                            for header in ["Hạng mục", "Trạng thái", "Chi tiết"] {
                                ui.strong(header);
                            }
                            ui.end_row();
                            for check in &report.checks {
                                ui.monospace(&check.name);
                                ui.colored_label(status_color(check.status), status_label(check.status));
                                ui.label(RichText::new(&check.detail).weak());
                                ui.end_row();
                            }
                        });
                });
        }
        Some(Err(err)) => {
            ui.colored_label(Color32::from_rgb(244, 67, 54), format!("Doctor lỗi: {err}"));
        }
        None => {
            ui.label(RichText::new("Đang kiểm tra…").weak());
        }
    }
}

fn status_color(status: CheckStatus) -> Color32 {
    match status {
        CheckStatus::Ok => Color32::from_rgb(76, 175, 80),
        CheckStatus::Warn => Color32::from_rgb(255, 152, 0),
        CheckStatus::Fail => Color32::from_rgb(244, 67, 54),
    }
}

fn status_label(status: CheckStatus) -> &'static str {
    match status {
        CheckStatus::Ok => "Đạt",
        CheckStatus::Warn => "Cảnh báo",
        CheckStatus::Fail => "Lỗi",
    }
}
