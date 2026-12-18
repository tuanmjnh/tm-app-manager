//! Overview screen: system health (doctor) and default paths (settings).

use dioxus::prelude::*;
use tm_core::doctor::CheckStatus;

use crate::app_state::ShellState;

#[component]
pub fn OverviewScreen(state: Signal<ShellState>) -> Element {
    let state_read = state.read();
    let platform_name = &state_read.platform_name;
    let doctor = &state_read.doctor;
    let settings = &state_read.settings;
    let version = tm_core::VERSION;

    rsx! {
        div { class: "screen",
            h1 { "Tổng quan" }
            div { class: "section-divider" }

            // Three-column status cards
            div { class: "status-grid",
                div { class: "status-card",
                    h3 { "Nền tảng" }
                    p { "{platform_name}" }
                }
                div { class: "status-card",
                    h3 { "Tình trạng hệ thống" }
                    {
                        match doctor {
                            Some(Ok(report)) => {
                                if report.is_healthy() {
                                    rsx! { span { class: "status-ok", "Sẵn sàng" } }
                                } else {
                                    rsx! { span { class: "status-warn", "Cần kiểm tra" } }
                                }
                            }
                            Some(Err(err)) => {
                                rsx! {
                                    span { class: "status-error", "Lỗi" }
                                    p { class: "weak", "{err}" }
                                }
                            }
                            None => {
                                rsx! { span { class: "weak", "Đang kiểm tra…" } }
                            }
                        }
                    }
                }
                div { class: "status-card",
                    h3 { "Phiên bản" }
                    p { "Core v{version}" }
                    if let Some(Ok(report)) = doctor {
                        p { class: "weak", "Schema v{report.schema_version}" }
                    }
                }
            }

            div { class: "section-divider" }
            h2 { "Đường dẫn mặc định" }

            {
                match settings {
                    Some(Ok(settings)) => {
                        let p = &settings.paths;
                        rsx! {
                            table { class: "paths-table",
                                thead {
                                    tr { th { "Rễ" } th { "Đường dẫn" } }
                                }
                                tbody {
                                    tr { td { class: "weak", "Production" } td { class: "monospace", "{p.production_root.display()}" } }
                                    tr { td { class: "weak", "Data" } td { class: "monospace", "{p.data_root.display()}" } }
                                    tr { td { class: "weak", "Config" } td { class: "monospace", "{p.config_root.display()}" } }
                                    tr { td { class: "weak", "Logs" } td { class: "monospace", "{p.logs_root.display()}" } }
                                    tr { td { class: "weak", "Cache" } td { class: "monospace", "{p.cache_root.display()}" } }
                                    tr { td { class: "weak", "Backups" } td { class: "monospace", "{p.backups_root.display()}" } }
                                }
                            }
                        }
                    }
                    Some(Err(err)) => {
                        rsx! { p { class: "weak", "Không đọc được cấu hình: {err}" } }
                    }
                    None => {
                        rsx! { p { class: "weak", "Đang tải cấu hình…" } }
                    }
                }
            }

            div { class: "section-divider" }
            h2 { "Kiểm tra hệ thống" }

            {
                match doctor {
                    Some(Ok(report)) => {
                        rsx! {
                            div { class: "scrollable",
                                table { class: "doctor-table",
                                    thead {
                                        tr {
                                            th { "Hạng mục" }
                                            th { "Trạng thái" }
                                            th { "Chi tiết" }
                                        }
                                    }
                                    tbody {
                                        {
                                            report.checks.iter().map(|check| {
                                                let (status_class, status_label) = match check.status {
                                                    CheckStatus::Ok => ("status-ok", "Đạt"),
                                                    CheckStatus::Warn => ("status-warn", "Cảnh báo"),
                                                    CheckStatus::Fail => ("status-error", "Lỗi"),
                                                };
                                                rsx! {
                                                    tr {
                                                        td { class: "monospace", "{check.name}" }
                                                        td { class: status_class, "{status_label}" }
                                                        td { class: "weak", "{check.detail}" }
                                                    }
                                                }
                                            })
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Some(Err(err)) => {
                        rsx! { p { class: "status-error", "Doctor lỗi: {err}" } }
                    }
                    None => {
                        rsx! { p { class: "weak", "Đang kiểm tra…" } }
                    }
                }
            }
        }
    }
}