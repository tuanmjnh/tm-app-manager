//! Left navigation rail and the enum of top-level screens.

use dioxus::prelude::Code;
use std::fmt;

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

    pub fn shortcut(self) -> &'static str {
        match self {
            Screen::Overview => "Ctrl+1",
            Screen::Applications => "Ctrl+2",
            Screen::Workspace => "Ctrl+3",
            Screen::Settings => "Ctrl+4",
        }
    }

    pub fn key_code(self) -> Code {
        match self {
            Screen::Overview => Code::Digit1,
            Screen::Applications => Code::Digit2,
            Screen::Workspace => Code::Digit3,
            Screen::Settings => Code::Digit4,
        }
    }
}

/// Used by the status line: `Ctrl+1 › Tổng quan`.
impl fmt::Display for Screen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} › {}", self.shortcut(), self.title())
    }
}
