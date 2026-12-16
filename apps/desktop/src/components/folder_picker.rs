//! Folder picker component that integrates with the command bridge.

use egui::{Button, Response, Ui, Widget};

/// A button that opens a native folder picker when clicked.
/// The result is sent via the command bridge and handled asynchronously.
pub struct FolderPicker {
    label: String,
    enabled: bool,
}

impl FolderPicker {
    /// Create a new folder picker button with the given label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            enabled: true,
        }
    }

    /// Set whether the button is enabled.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

impl Widget for FolderPicker {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.add_enabled(self.enabled, Button::new(&self.label))
    }
}

/// Helper to create a folder picker button with standard styling.
pub fn folder_picker_button(ui: &mut Ui, label: &str, enabled: bool) -> Response {
    ui.add_enabled(enabled, Button::new(label))
}