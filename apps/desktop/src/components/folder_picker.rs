//! Folder picker component for Dioxus.
//! Uses the platform's native folder dialog via tm_platform.

use dioxus::prelude::*;

/// A button that opens a native folder picker when clicked. The chosen path comes
/// back through the command bridge, so the button itself only requests the dialog.
#[component]
pub fn FolderPicker(
    label: String,
    #[props(default = true)]
    enabled: bool,
    onclick: EventHandler<()>,
) -> Element {
    rsx! {
        button {
            class: if enabled { "folder-picker-btn" } else { "folder-picker-btn disabled" },
            disabled: !enabled,
            onclick: move |_| onclick.call(()),
            {label}
        }
    }
}