//! Workspace screen: view and edit per-app path overrides (spec §4.4).

use dioxus::prelude::*;
use std::path::{Component, Path};

use tm_core::paths::Severity;
use tm_domain::PathKey;

use crate::app_state::{PickTarget, ShellState};
use crate::components::FolderPicker;

#[component]
pub fn WorkspaceScreen(state: Signal<ShellState>) -> Element {
    let state_read = state.read();
    let apps = state_read
        .registry_apps()
        .into_iter()
        .filter(|app| state_read.matches_query(&app.name, app.id.as_str()))
        .collect::<Vec<_>>();

    rsx! {
        div { class: "screen",
            h1 { "Workspace" }
            div { class: "section-divider" }

            // App selector
            {
                if apps.is_empty() {
                    rsx! {
                        p { class: "warn", "Chưa có ứng dụng nào trong registry. Hãy quét thư mục trước." }
                    }
                } else {
                    rsx! {
                        label { "Chọn ứng dụng:" }
                        div { class: "app-selector",
                            {
                                apps.iter().cloned().map(|app| {
                                    let active = state_read.workspace_edit.as_ref().is_some_and(|edit| edit.id == app.id);
                                    rsx! {
                                        button {
                                            class: if active { "app-tab active" } else { "app-tab" },
                                            onclick: move |_| state.write().open_workspace(app.clone()),
                                            "{app.name}"
                                        }
                                    }
                                })
                            }
                        }
                    }
                }
            }

            // Workspace paths table
            {
                let draft = state_read.workspace_draft();
                let effective = state_read.workspace_effective();

                if draft.is_none() {
                    rsx! { p { class: "weak", "Chọn một ứng dụng để xem đường dẫn workspace." } }
                } else if effective.is_none() {
                    rsx! {
                        p { class: "warn", "Chưa đọc được settings.json nên không tính được đường dẫn mặc định." }
                    }
                } else {
                    let draft = draft.unwrap();
                    let effective = effective.unwrap();
                    rsx! {
                        div { class: "workspace-card",
                            h2 { "{draft.name}" }
                            p { "Thư mục nguồn: ", span { class: "monospace", "{draft.source_root.display()}" } }

                            div { class: "scrollable",
                                table { class: "workspace-table",
                                    thead {
                                        tr {
                                            th { "Rễ" }
                                            th { "Đường dẫn hiệu dụng" }
                                            th { "Ghi đè" }
                                            th { "Chọn" }
                                            th { "Mặc định" }
                                        }
                                    }
                                    tbody {
                                        {
                                            PathKey::ALL.into_iter().enumerate().map(|(index, key)| {
                                                let path = effective.get(key);
                                                let text = state_read.workspace_override_text[index].clone();
                                                let has_override = state_read.workspace_has_override(key);
                                                let layout_tag = layout_tag(&path, &draft.source_root);

                                                rsx! {
                                                    tr {
                                                        td { class: "strong", "{key.as_str()}" }
                                                        td { class: "monospace", "{path.display()}" }
                                                        td { class: "weak small", "{layout_tag}" }
                                                        td {
                                                            input {
                                                                class: "text-input",
                                                                r#type: "text",
                                                                placeholder: "theo mặc định",
                                                                value: "{text}",
                                                                oninput: move |evt| state.write().set_workspace_override(key, &evt.value()),
                                                            }
                                                        }
                                                        td {
                                                            FolderPicker {
                                                                label: "📁",
                                                                onclick: move |_| {
                                                                    state.write().pick_folder(PickTarget::Workspace(key));
                                                                },
                                                            }
                                                        }
                                                        td {
                                                            button {
                                                                class: "btn-icon",
                                                                disabled: !has_override,
                                                                onclick: move |_| state.write().reset_workspace_field(key),
                                                                title: "Trở về mặc định",
                                                                "↺"
                                                            }
                                                        }
                                                    }
                                                }
                                            })
                                        }
                                    }
                                }
                            }

                            // Action buttons
                            div { class: "workspace-actions",
                                button {
                                    class: "btn-secondary",
                                    onclick: move |_| state.write().request_workspace_validate(),
                                    "Kiểm tra đường dẫn"
                                }
                                {
                                    if state_read.workspace_confirm {
                                        rsx! {
                                            span { class: "strong", "Lưu thay đổi?" }
                                            button { class: "btn-primary", onclick: move |_| { state.write().workspace_confirm = false; state.write().request_workspace_save(); }, "Xác nhận" }
                                            button { class: "btn-secondary", onclick: move |_| state.write().workspace_confirm = false, "Hủy" }
                                        }
                                    } else {
                                        let enabled = !state_read.workspace_saving && !state_read.workspace_blocked();
                                        rsx! {
                                            button {
                                                class: "btn-primary",
                                                disabled: !enabled,
                                                onclick: move |_| state.write().workspace_confirm = true,
                                                if state_read.workspace_saving { "Đang lưu…" } else { "💾 Áp dụng" }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        // Folder picker feedback
                        {
                            if state_read.picking_folder {
                                rsx! { p { class: "weak", "Đang mở hộp thoại chọn thư mục…" } }
                            } else {
                                rsx! {}
                            }
                        }

                        // Save status
                        {
                            if let Some(result) = state_read.save_status.as_ref() {
                                rsx! {
                                    div { class: "section-divider" }
                                    match result {
                                        Ok(()) => rsx! { p { class: "status-ok", "Đã lưu registry." } },
                                        Err(message) => rsx! { p { class: "status-error", "Không lưu được: {message}" } },
                                    }
                                }
                            } else {
                                rsx! {}
                            }
                        }

                        // Issues
                        {
                            if let Some(issues) = state_read.workspace_issues.clone() {
                                rsx! {
                                    div { class: "section-divider" }
                                    h3 { "Kết quả kiểm tra đường dẫn" }
                                    {
                                        if issues.is_empty() {
                                            rsx! { p { class: "status-ok", "Đường dẫn hợp lệ, không có cảnh báo." } }
                                        } else {
                                            rsx! {
                                                div { class: "issues-list",
                                                    {
                                                        issues.iter().map(|issue| {
                                                            let (mark, class) = match issue.severity {
                                                                Severity::Fail => ("✕", "status-error"),
                                                                Severity::Warn => ("⚠", "status-warn"),
                                                            };
                                                            rsx! {
                                                                div { class: "issue-item",
                                                                    span { class: class, "{mark}" }
                                                                    span { "{issue.detail}" }
                                                                }
                                                            }
                                                        })
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                rsx! {}
                            }
                        }
                    }
                }
            }
        }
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