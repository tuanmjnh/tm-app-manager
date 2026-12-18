//! Card component for displaying application information in Dioxus.

use dioxus::prelude::*;
use tm_domain::{AppRecord, StackKind};

/// Props for the AppCard component
#[derive(Props, PartialEq, Clone)]
pub struct AppCardProps {
    pub app: AppRecord,
    #[props(default = true)]
    pub show_details: bool,
}

/// A card displaying an application's information.
#[component]
pub fn AppCard(props: AppCardProps) -> Element {
    let app = &props.app;
    let show_details = props.show_details;

    // Stack badge color
    let (badge_text, badge_color) = match app.stack.kind {
        StackKind::Node => ("Node", "#68a063"),
        StackKind::Nuxt => ("Nuxt", "#00c48c"),
        StackKind::Next => ("Next.js", "#000000"),
        StackKind::Vite => ("Vite", "#ff8700"),
        StackKind::Rust => ("Rust", "#de4e1a"),
        StackKind::Generic => ("Generic", "#787878"),
    };

    rsx! {
        div { class: "app-card",
            div { class: "card-header",
                h4 { class: "app-name", "{app.name}" }
                span { class: "stack-badge", style: "background-color: {badge_color};", "{badge_text}" }
            }
            div { class: "card-divider" }
            if show_details {
                div { class: "card-details",
                    div { class: "detail-row",
                        span { class: "detail-label", "Thư mục: " }
                        span { class: "detail-value monospace", "{app.source_root.display()}" }
                    }
                    if let Some(pm) = &app.stack.package_manager {
                        div { class: "detail-row",
                            span { class: "detail-label", "Quản lý gói: " }
                            span { class: "detail-value strong", "{pm.as_str()}" }
                        }
                    }
                    if !app.stack.evidence.is_empty() {
                        div { class: "detail-row",
                            span { class: "detail-label", "Bằng chứng: " }
                            span { class: "detail-value italic", "{app.stack.evidence.join(\", \")}" }
                        }
                    }
                    div { class: "detail-row",
                        span { class: "detail-label", "ID: " }
                        span { class: "detail-value monospace weak", "{app.id.as_str()}" }
                    }
                }
            }
        }
    }
}