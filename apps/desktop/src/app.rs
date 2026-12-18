//! TM App Manager — Dioxus Desktop Application
//!
//! Root component of the desktop shell. It owns the [`ShellState`] view-model,
//! pumps core outcomes on the UI thread, handles keyboard shortcuts, and renders
//! the layout. Nothing here touches the disk: every report arrives through the
//! bridge's futures channel, so the webview only repaints when there is data.

pub mod app_state;
pub mod command_bridge;
pub mod components;
pub mod navigation;
pub mod screens;

use dioxus::prelude::*;
use tm_platform::NativePlatform;

use app_state::ShellState;
use navigation::Screen;
use screens::{ApplicationsScreen, OverviewScreen, SettingsScreen, WorkspaceScreen};

#[allow(non_snake_case)]
pub fn App() -> Element {
    let mut state = use_signal(|| ShellState::new(NativePlatform));
    let mut sidebar_collapsed = use_signal(|| false);

    // Single UI-thread task parked on the outcome channel: a send from the
    // worker wakes it, and the wake goes through tao's event loop, so this is
    // what repaints the app — no timer, no polling loop.
    use_hook(|| {
        let Some(mut rx) = state.write().bridge.take_receiver() else {
            return;
        };
        spawn(async move {
            use futures_util::stream::StreamExt;
            while let Some(outcome) = rx.next().await {
                state.write().apply_outcome(outcome);
                state.write().tick();
            }
        });
    });

    // Ctrl+F: `autofocus` only applies when the input mounts, so run a focus
    // script while the flag is held, then clear it.
    use_effect(move || {
        if state.read().focus_search {
            dioxus::document::eval("document.querySelector('.search-input')?.focus();");
            state.write().focus_search = false;
        }
    });

    // Ctrl+F / F1 drive state fields the render reads.
    let handle_keydown = move |evt: Event<KeyboardData>| {
        let code = evt.code();
        let ctrl = evt.modifiers().ctrl();

        match (code, ctrl) {
            (code, true) if Screen::ALL.iter().any(|s| s.key_code() == code) => {
                let screen = Screen::ALL
                    .iter()
                    .find(|s| s.key_code() == code)
                    .copied()
                    .unwrap_or(Screen::Overview);
                state.write().navigation.selected = screen;
            }
            (Code::KeyB, true) => sidebar_collapsed.set(!sidebar_collapsed()),
            (Code::KeyF, true) => state.write().focus_search = true,
            (Code::KeyR, true) => state.write().refresh(),
            (Code::F1, false) => {
                let open = !state.read().show_shortcuts;
                state.write().show_shortcuts = open;
            }
            (Code::Escape, false) if state.read().show_shortcuts => {
                state.write().show_shortcuts = false;
            }
            _ => {}
        }

        state.write().tick();
    };

    let selected_screen = state.read().navigation.selected;
    let collapsed = sidebar_collapsed();
    let shortcuts_open = state.read().show_shortcuts;
    let (status_text, status_color) = state.read().status_line();

    rsx! {
        div {
            class: "app-container",
            tabindex: "0",
            onkeydown: handle_keydown,

            header {
                class: "topbar",
                div { class: "topbar-left",
                    button {
                        class: "menu-btn",
                        title: "Thu gọn/Mở rộng thanh bên (Ctrl+B)",
                        onclick: move |_| sidebar_collapsed.set(!sidebar_collapsed()),
                        "☰"
                    }
                    span { class: "app-title", "TM App Manager" }
                }
                div { class: "topbar-right",
                    button {
                        class: "icon-btn",
                        title: "Phím tắt (F1)",
                        onclick: move |_| {
                            let open = !state.read().show_shortcuts;
                            state.write().show_shortcuts = open;
                        },
                        "?"
                    }
                    button {
                        class: "icon-btn",
                        title: format!("Đổi giao diện sáng/tối (hiện: {}) — lưu ở Cài đặt", state.read().theme()),
                        onclick: move |_| state.write().cycle_theme(),
                        {match state.read().theme().as_str() {
                            "light" => "☀",
                            "dark" => "☾",
                            _ => "◐",
                        }}
                    }
                    button {
                        class: "icon-btn",
                        title: "Ctrl+R",
                        onclick: move |_| state.write().refresh(),
                        "⟳ Làm mới"
                    }
                    input {
                        class: "search-input",
                        placeholder: "Tìm kiếm ứng dụng… (Ctrl+F)",
                        value: "{state.read().search_query}",
                        oninput: move |evt| state.write().search_query = evt.value(),
                    }
                    if state.read().search_active() {
                        button {
                            class: "icon-btn",
                            title: "Xoá tìm kiếm",
                            onclick: move |_| state.write().search_query.clear(),
                            "✕"
                        }
                    } else {}
                }
            }

            aside {
                class: if collapsed { "sidebar sidebar-collapsed" } else { "sidebar" },
                div { class: "sidebar-header",
                    if collapsed {
                        span { class: "logo", "TM" }
                    } else {
                        span { class: "logo", "TM App Manager" }
                    }
                }
                div { class: "sidebar-divider" }
                nav { class: "nav-rail",
                    {Screen::ALL.iter().map(|screen| {
                        let active = selected_screen == *screen;
                        let collapsed = sidebar_collapsed();
                        rsx! {
                            button {
                                key: "{screen}",
                                class: if active { "nav-item active" } else { "nav-item" },
                                title: if collapsed {
                                    format!("{} — {}", screen.title(), screen.shortcut())
                                } else {
                                    String::new()
                                },
                                onclick: move |_| {
                                    if !active {
                                        state.write().navigation.selected = *screen;
                                        state.write().tick();
                                    }
                                },
                                span { class: "nav-icon", {screen.icon()} }
                                if !collapsed {
                                    span { class: "nav-label", {screen.title()} }
                                } else {}
                            }
                        }
                    })}
                }
            }

            main { class: "main-content",
                match selected_screen {
                    Screen::Overview => rsx! { OverviewScreen { state } },
                    Screen::Applications => rsx! { ApplicationsScreen { state } },
                    Screen::Workspace => rsx! { WorkspaceScreen { state } },
                    Screen::Settings => rsx! { SettingsScreen { state } },
                }
            }

            footer {
                class: "bottombar",
                div { class: "bottombar-left",
                    span {
                        class: "status-text {status_color.as_class()}",
                        "{status_text}"
                    }
                }
                div { class: "bottombar-right",
                    button {
                        class: "action-btn settings-btn",
                        onclick: move |_| {
                            state.write().navigation.selected = Screen::Settings;
                            state.write().tick();
                        },
                        "⚙ Cài đặt"
                    }
                    button {
                        class: "action-btn disabled",
                        disabled: true,
                        title: "Phase này chưa có build — Core mới chỉ quét và kiểm tra ứng dụng",
                        "📦 Build"
                    }
                    button {
                        class: "action-btn disabled",
                        disabled: true,
                        title: "Phase này chưa có triển khai",
                        "🚀 Triển khai"
                    }
                }
            }

            if shortcuts_open {
                div { class: "modal-overlay", onclick: move |_| state.write().show_shortcuts = false }
                div { class: "modal-dialog", onclick: move |evt| evt.stop_propagation(),
                    div { class: "modal-header",
                        h3 { "Phím tắt" }
                        button {
                            class: "modal-close",
                            onclick: move |_| state.write().show_shortcuts = false,
                            "×"
                        }
                    }
                    table { class: "shortcuts-table",
                        thead {
                            tr { th { "Phím" } th { "Hành động" } }
                        }
                        tbody {
                            tr { td { class: "key", "Ctrl + 1…4" } td { "Chuyển màn hình" } }
                            tr { td { class: "key", "Ctrl + B" } td { "Thu gọn / mở thanh bên" } }
                            tr { td { class: "key", "Ctrl + F" } td { "Tìm kiếm ứng dụng" } }
                            tr { td { class: "key", "Ctrl + R" } td { "Làm mới dữ liệu Core" } }
                            tr { td { class: "key", "F1" } td { "Bảng phím tắt này" } }
                        }
                    }
                    p { class: "modal-hint", "Esc đóng bảng này." }
                }
            } else {}
        }
    }
}
