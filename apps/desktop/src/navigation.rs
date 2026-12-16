//! Left navigation rail and the enum of top-level screens (§05.3).

use egui::{Align, Layout, RichText};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Overview,
    Applications,
    Workspace,
    Settings,
}

impl Screen {
    pub const ALL: [Screen; 4] = [
        Screen::Overview,
        Screen::Applications,
        Screen::Workspace,
        Screen::Settings,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Screen::Overview => "Tổng quan",
            Screen::Applications => "Ứng dụng",
            Screen::Workspace => "Workspace",
            Screen::Settings => "Cài đặt",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Screen::Overview => "◉",
            Screen::Applications => "▤",
            Screen::Workspace => "⌗",
            Screen::Settings => "⚙",
        }
    }
}

/// Draws the sidebar. Mutates `selected` only when the user clicks a different screen.
pub fn rail(ui: &mut egui::Ui, selected: &mut Screen) {
    ui.add_space(10.0);
    ui.vertical_centered(|ui| {
        ui.label(RichText::new("TM App Manager").size(16.0).strong());
    });
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(6.0);

    for screen in Screen::ALL {
        let active = *selected == screen;
        if ui.selectable_label(active, format!("{}  {}", screen.icon(), screen.title())).clicked() && !active {
            *selected = screen;
        }
    }

    ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
        ui.add_space(4.0);
        ui.label(RichText::new("v0.1.0").size(11.0).weak());
    });
}
