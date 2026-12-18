//! Applications screen: scan folders and list registered apps.

use dioxus::prelude::*;

use crate::app_state::{PickTarget, ShellState};
use crate::components::{AppCard, FolderPicker};

#[component]
pub fn ApplicationsScreen(state: Signal<ShellState>) -> Element {
    let state_read = state.read();
    let discovery = state_read.discovery.clone();
    let registry = state_read.registry.clone();
    let search_query = state_read.search_query.clone();
    let scan_input = state_read.scan_input.clone();
    let picking_folder = state_read.picking_folder;
    let last_picked = state_read.last_picked.clone();
    let rows = state_read
        .apps()
        .into_iter()
        .filter(|app| state_read.matches_query(&app.name, app.id.as_str()))
        .collect::<Vec<_>>();
    let records = state_read
        .registry_apps()
        .into_iter()
        .filter(|record| state_read.matches_query(&record.name, record.id.as_str()))
        .collect::<Vec<_>>();

    let mut start_scan = move |root: std::path::PathBuf| {
        if !root.as_os_str().is_empty() {
            state.write().scan(root);
        }
    };
    let scan_value = move || std::path::PathBuf::from(state.read().scan_input.trim());

    rsx! {
        div { class: "screen",
            h1 { "Ứng dụng" }
            div { class: "section-divider" }

            // Scan folder section
            div { class: "scan-section",
                label { "Quét thư mục:" }
                div { class: "scan-input-row",
                    input {
                        class: "text-input",
                        r#type: "text",
                        placeholder: "Nhập đường dẫn thư mục để quét…",
                        value: "{scan_input}",
                        oninput: move |evt| state.write().scan_input = evt.value(),
                        onkeydown: move |evt| {
                            if evt.code() == Code::Enter {
                                start_scan(scan_value());
                            }
                        },
                    }
                    button {
                        class: "btn-primary",
                        disabled: scan_input.trim().is_empty(),
                        onclick: move |_| start_scan(scan_value()),
                        "Quét"
                    }
                }

                FolderPicker {
                    label: "📁 Chọn thư mục…",
                    enabled: !picking_folder,
                    onclick: move |_| state.write().pick_folder(PickTarget::Scan),
                }

                if picking_folder {
                    p { class: "weak", "Đang mở hộp thoại chọn thư mục…" }
                } else if let Some(picked) = last_picked.as_ref() {
                    p { class: "weak", "Thư mục đã chọn: {picked.display()}" }
                }
            }

            // Discovery results
            {
                match discovery {
                    Some(Ok(report)) => {
                        if !report.stacks.is_empty() {
                            rsx! {
                                div { class: "section-divider" }
                                h2 { "Gợi ý stack cho thư mục vừa quét:" }
                                table { class: "stacks-table",
                                    thead {
                                        tr { th { "Stack" } th { "Package Manager" } th { "Bằng chứng" } }
                                    }
                                    tbody {
                                        {
                                            report.stacks.iter().map(|suggestion| {
                                                let stack_label = match suggestion.kind {
                                                    tm_domain::StackKind::Node => "Node.js",
                                                    tm_domain::StackKind::Nuxt => "Nuxt",
                                                    tm_domain::StackKind::Next => "Next.js",
                                                    tm_domain::StackKind::Vite => "Vite",
                                                    tm_domain::StackKind::Rust => "Rust",
                                                    tm_domain::StackKind::Generic => "Khác",
                                                };
                                                let pm = suggestion
                                                    .package_manager
                                                    .map(|pm| pm.as_str())
                                                    .unwrap_or_default()
                                                    .to_string();
                                                let evidence = suggestion.evidence.join(", ");
                                                rsx! {
                                                    tr {
                                                        td { "{stack_label}" }
                                                        td { "{pm}" }
                                                        td { class: "monospace weak", "{evidence}" }
                                                    }
                                                }
                                            })
                                        }
                                    }
                                }
                            }
                        } else {
                            rsx! {
                                div { class: "section-divider" }
                                p { class: "weak", "Thư mục vừa quét không có dấu hiệu stack nào." }
                            }
                        }
                    }
                    Some(Err(err)) => {
                        rsx! {
                            div { class: "section-divider" }
                            p { class: "status-error", "Lỗi quét: {err}" }
                        }
                    }
                    None => {
                        rsx! {
                            div { class: "section-divider" }
                            p { class: "weak", "Đang quét…" }
                        }
                    }
                }
            }

            // Registered apps list
            div { class: "section-divider" }
            h2 { "Ứng dụng đã đăng ký" }

            {
                if registry.is_none() {
                    rsx! { p { class: "weak", "Đang tải registry…" } }
                } else if let Some(Err(err)) = registry.as_ref() {
                    rsx! { p { class: "status-error", "Không đọc được registry: {err}" } }
                } else if rows.is_empty() {
                    rsx! {
                        p { class: "weak",
                            "Chưa có ứng dụng nào được đăng ký. Dùng lệnh "
                            code { "tm-app-manager app add" }
                            " trong CLI để thêm."
                        }
                    }
                } else {
                    rsx! {
                        table { class: "apps-table",
                            thead {
                                tr { th { "Tên" } th { "ID" } th { "Thư mục nguồn" } th { "Stack" } }
                            }
                            tbody {
                                {
                                    rows.iter().map(|app| {
                                        rsx! {
                                            tr {
                                                td { "{app.name}" }
                                                td { class: "monospace", "{app.id}" }
                                                td { class: "monospace", "{app.source_root.display()}" }
                                                td { "{app.stack_kind} / {app.package_manager}" }
                                            }
                                        }
                                    })
                                }
                            }
                        }
                    }
                }
            }

            // Card view of the same rows, hidden while a search query filters them.
            if !search_query.is_empty() {
                p { class: "weak", "Đang lọc theo từ khóa — chỉ hiện danh sách ở trên." }
            } else if !records.is_empty() {
                div { class: "section-divider" }
                h2 { "Chi tiết ứng dụng" }
                {
                    records.iter().map(|record| {
                        rsx! {
                            AppCard { app: record.clone() }
                            div { class: "card-divider" }
                        }
                    })
                }
            }
        }
    }
}
