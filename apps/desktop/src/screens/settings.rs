//! Settings screen (spec §4.10): General / Storage / Runtime / Ports / Network / Advanced.

use dioxus::prelude::*;

use crate::app_state::{GlobalField, PickTarget, PortEdge, PortEnv, RuntimeField, ShellState};
use crate::components::FolderPicker;

#[component]
pub fn SettingsScreen(state: Signal<ShellState>) -> Element {
    let state_read = state.read();
    let settings = state_read.settings.clone();

    rsx! {
        div { class: "screen",
            h1 { "Cài đặt" }
            div { class: "section-divider" }

            {
                if let Some(Ok(settings)) = settings {
                    rsx! {
                        div { class: "scrollable",
                            // General — theme & language (spec §4.10)
                            section { class: "settings-section",
                                h2 { "General" }
                                div { class: "settings-grid",
                                    div { class: "setting-row",
                                        label { "Chế độ giao diện" }
                                        div { class: "theme-selector",
                                            {
                                                tm_core::settings::THEME_CHOICES.iter().map(|choice| {
                                                    let selected = settings.ui.theme == *choice;
                                                    rsx! {
                                                        button {
                                                            class: if selected { "theme-btn active" } else { "theme-btn" },
                                                            onclick: move |_| state.write().set_theme(choice),
                                                            "{theme_label(*choice)}"
                                                        }
                                                    }
                                                })
                                            }
                                        }
                                    }
                                    div { class: "setting-row",
                                        label { "Ngôn ngữ" }
                                        span { class: "weak", "{settings.ui.language}" }
                                    }
                                }
                            }

                            div { class: "section-divider" }

                            // Storage — six roots (spec §3.4)
                            section { class: "settings-section",
                                h2 { "Storage" }
                                p { class: "weak small", "Sáu thư mục gốc toàn cục dùng cho mọi ứng dụng." }
                                table { class: "settings-table",
                                    thead {
                                        tr { th { "Rễ" } th { "Đường dẫn" } th { "" } }
                                    }
                                    tbody {
                                        {
                                            GlobalField::ALL.iter().map(|field| {
                                                let text = state_read.global_root_text(*field);
                                                rsx! {
                                                    tr {
                                                        td { class: "strong", "{field.label()}" }
                                                        td {
                                                            input {
                                                                class: "text-input",
                                                                r#type: "text",
                                                                value: "{text}",
                                                                oninput: move |evt| state.write().set_global_root(*field, &evt.value()),
                                                            }
                                                        }
                                                        td {
                                                            FolderPicker {
                                                                label: "📁",
                                                                onclick: move |_| state.write().pick_folder(PickTarget::Global(*field)),
                                                            }
                                                        }
                                                    }
                                                }
                                            })
                                        }
                                    }
                                }
                            }

                            div { class: "section-divider" }

                            // Runtime — engine limits (spec §4.10)
                            section { class: "settings-section",
                                h2 { "Runtime" }
                                table { class: "settings-table",
                                    thead {
                                        tr { th { "Cài đặt" } th { "Giá trị" } th { "Giới hạn" } }
                                    }
                                    tbody {
                                        {
                                            RuntimeField::ALL.iter().map(|field| {
                                                let limits = field.limits();
                                                let text = state_read.runtime_text(*field).to_string();
                                                rsx! {
                                                    tr {
                                                        td { class: "strong", "{field.label()}" }
                                                        td {
                                                            input {
                                                                class: "text-input number-input",
                                                                r#type: "number",
                                                                value: "{text}",
                                                                oninput: move |evt| state.write().set_runtime_text(*field, &evt.value()),
                                                            }
                                                        }
                                                        td { class: "weak small", "Giới hạn {limits}" }
                                                    }
                                                }
                                            })
                                        }
                                    }
                                }
                            }

                            div { class: "section-divider" }

                            // Ports — suggested ranges per environment (spec §4.9)
                            section { class: "settings-section",
                                h2 { "Ports" }
                                table { class: "settings-table",
                                    thead {
                                        tr { th { "Môi trường" } th { "Bắt đầu" } th { "Kết thúc" } }
                                    }
                                    tbody {
                                        {
                                            PortEnv::ALL.iter().map(|env| {
                                                let start = state_read.port_text(*env, PortEdge::Start).to_string();
                                                let end = state_read.port_text(*env, PortEdge::End).to_string();
                                                rsx! {
                                                    tr {
                                                        td { class: "strong", "{env.label()}" }
                                                        td {
                                                            input {
                                                                class: "text-input number-input",
                                                                r#type: "number",
                                                                value: "{start}",
                                                                oninput: move |evt| state.write().set_port_text(*env, PortEdge::Start, &evt.value()),
                                                            }
                                                        }
                                                        td {
                                                            input {
                                                                class: "text-input number-input",
                                                                r#type: "number",
                                                                value: "{end}",
                                                                oninput: move |evt| state.write().set_port_text(*env, PortEdge::End, &evt.value()),
                                                            }
                                                        }
                                                    }
                                                }
                                            })
                                        }
                                    }
                                }
                                p { class: "weak small",
                                    "Dải cổng hợp lệ ",
                                    code { "{tm_core::settings::PORT_BOUNDS.0}..{tm_core::settings::PORT_BOUNDS.1}" },
                                    ", gợi ý chứ không bắt buộc."
                                }
                                div { class: "setting-row",
                                    label { "Khi cổng bị chiếm" }
                                    select {
                                        class: "select-input",
                                        value: "{conflict_label(state_read.port_conflict().unwrap_or_default())}",
                                        onchange: move |evt| {
                                            let behavior = match evt.value().as_str() {
                                                "NextFree" => tm_core::settings::PortConflict::NextFree,
                                                "AskOverride" => tm_core::settings::PortConflict::AskOverride,
                                                _ => tm_core::settings::PortConflict::NextFree,
                                            };
                                            state.write().set_port_conflict(behavior);
                                        },
                                        {
                                            tm_core::settings::PORT_CONFLICT_CHOICES.iter().map(|choice| {
                                                rsx! {
                                                    option { value: "{choice:?}", "{conflict_label(*choice)}" }
                                                }
                                            })
                                        }
                                    }
                                }
                            }

                            div { class: "section-divider" }

                            // Network — loopback unless the user opts in (spec §4.9)
                            section { class: "settings-section",
                                h2 { "Network" }
                                div { class: "setting-row",
                                    label { "Bind host" }
                                    select {
                                        class: "select-input",
                                        value: "{state_read.bind_host()}",
                                        onchange: move |evt| state.write().set_bind_host(&evt.value()),
                                        {
                                            tm_core::settings::BIND_HOST_CHOICES.iter().map(|choice| {
                                                rsx! {
                                                    option { value: "{choice}", "{choice}" }
                                                }
                                            })
                                        }
                                    }
                                }
                                div { class: "setting-row checkbox-row",
                                    input {
                                        r#type: "checkbox",
                                        checked: state_read.public_access(),
                                        onchange: move |evt| state.write().set_public_access(evt.checked()),
                                    }
                                    label { "Cho phép truy cập từ mạng công cộng" }
                                }
                                p { class: "weak small",
                                    {
                                        if state_read.public_access() {
                                            "Đang bật: mọi thiết bị trong mạng LAN có thể tiếp cận. Cân nhắc kỹ trước khi lưu."
                                        } else {
                                            "Mặc định chỉ máy này truy cập được (loopback)."
                                        }
                                    }
                                }
                            }

                            div { class: "section-divider" }

                            // Violations
                            {
                                let problems = state_read.settings_violations();
                                if problems.is_empty() {
                                    rsx! { p { class: "status-ok", "✓ Cài đặt nằm trong giới hạn cho phép." } }
                                } else {
                                    rsx! {
                                        p { class: "status-warn", "⚠ {problems.len()} giá trị ngoài giới hạn — sửa trước khi lưu:" }
                                        ul { class: "violations-list",
                                            {
                                                problems.iter().map(|problem| {
                                                    rsx! { li { class: "status-error", "• {problem}" } }
                                                })
                                            }
                                        }
                                    }
                                }
                            }

                            div { class: "section-divider" }

                            // Advanced
                            section { class: "settings-section",
                                h2 { "Advanced" }
                                {
                                    let version = state_read
                                        .schema_version()
                                        .map(|v| v.to_string())
                                        .unwrap_or_else(|| "?".to_string());
                                    rsx! {
                                        p { class: "weak small", "schemaVersion {version} · tm-core {tm_core::VERSION}" }
                                        p { class: "weak small", "Xuất/nhập cấu hình và trạng thái migration sẽ có ở phase sau." }
                                    }
                                }
                            }

                            div { class: "section-divider" }

                            // Save button
                            div { class: "settings-actions",
                                button {
                                    class: "btn-primary",
                                    disabled: state_read.settings_saving,
                                    onclick: move |_| state.write().request_settings_save(),
                                    if state_read.settings_saving { "Đang lưu…" } else { "💾 Lưu cài đặt" }
                                }
                            }

                            // Save status
                            if let Some(result) = state_read.save_status.as_ref() {
                                div { class: "section-divider" }
                                {
                                    match result {
                                        Ok(()) => rsx! { p { class: "status-ok", "Đã lưu settings.json." } },
                                        Err(message) => rsx! { p { class: "status-error", "Không lưu được: {message}" } },
                                    }
                                }
                            }
                        }
                    }
                } else {
                    rsx! { p { class: "warn", "Đang tải settings.json…" } }
                }
            }
        }
    }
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