//! Native desktop shell: a thin eframe entry point that owns the shell state and
//! renders it. No core I/O happens here; all discovery/doctor/registry work runs
//! off the UI thread through [`crate::command_bridge`].

pub mod app_state;
pub mod command_bridge;
pub mod components;
pub mod navigation;
pub mod screens;

use tm_platform::NativePlatform;

use egui::{Frame, Margin, Panel};

use self::app_state::ShellState;

/// Entry point called from `main.rs`. Errors come back as `eframe::Error`.
pub fn run() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([860.0, 560.0])
            .with_title("TM App Manager"),
        ..Default::default()
    };
    eframe::run_native(
        "TM App Manager",
        options,
        Box::new(|cc| Ok(Box::new(Shell::new(cc)) as Box<dyn eframe::App>)),
    )
}

/// The root view: topbar, left navigation rail, main content, bottom operation strip.
struct Shell {
    state: ShellState,
    sidebar_collapsed: bool,
    /// Theme preference last installed into egui, so styles are only rebuilt when it changes.
    applied_theme: Option<String>,
}

impl Shell {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let state = ShellState::new(NativePlatform);
        setup_theme(&cc.egui_ctx, "system");
        Self {
            state,
            sidebar_collapsed: false,
            applied_theme: Some("system".into()),
        }
    }
}

/// Shared accent for both themes: a modern blue.
const ACCENT: egui::Color32 = egui::Color32::from_rgb(30, 136, 229);

/// Build the Light *and* Dark style from egui's defaults, then pick one.
/// `persistence` is off in this build, so the preference comes from `settings.json`.
fn setup_theme(ctx: &egui::Context, preference: &str) {
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let mut style = (*ctx.style_of(theme)).clone();
        tune(&mut style);
        ctx.set_style_of(theme, style);
    }
    ctx.set_theme(theme_preference(preference));
}

fn tune(style: &mut egui::Style) {
    let dark = style.visuals.dark_mode;
    let grey = egui::Color32::from_gray;

    style.visuals.override_text_color = Some(if dark { grey(225) } else { grey(30) });
    style.visuals.widgets.noninteractive.bg_fill = if dark { grey(32) } else { grey(245) };
    style.visuals.widgets.inactive.bg_fill = if dark { grey(45) } else { grey(235) };
    style.visuals.widgets.hovered.bg_fill = if dark { grey(60) } else { grey(220) };
    style.visuals.widgets.active.bg_fill = ACCENT.linear_multiply(0.35);
    style.visuals.selection.bg_fill = ACCENT.linear_multiply(if dark { 0.45 } else { 0.2 });
    style.visuals.selection.stroke = egui::Stroke::new(1.0, ACCENT);
    style.visuals.window_fill = if dark { grey(26) } else { grey(250) };
    style.visuals.panel_fill = if dark { grey(22) } else { grey(248) };
    style.visuals.faint_bg_color = if dark { grey(36) } else { grey(230) };
    style.visuals.extreme_bg_color = if dark { grey(14) } else { grey(255) };

    for widget in [&mut style.visuals.widgets.inactive, &mut style.visuals.widgets.hovered, &mut style.visuals.widgets.active] {
        widget.corner_radius = 6.0.into();
    }

    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.spacing.indent = 20.0;
}

fn theme_preference(preference: &str) -> egui::ThemePreference {
    match preference {
        "light" => egui::ThemePreference::Light,
        "dark" => egui::ThemePreference::Dark,
        _ => egui::ThemePreference::System,
    }
}

/// Screen-switching / refresh keys. Returns the screen a key selected, if any.
fn handle_shortcuts(ui: &egui::Ui, sidebar_collapsed: &mut bool) -> Option<crate::navigation::Screen> {
    // Digits must keep typing into the focused field; the rest are not editable keys.
    let typing = ui.ctx().memory(|mem| mem.focused().is_some());
    let screen = if typing {
        None
    } else {
        crate::navigation::Screen::ALL
            .into_iter()
            .zip([egui::Key::Num1, egui::Key::Num2, egui::Key::Num3, egui::Key::Num4])
            .find(|(_, key)| ui.ctx().input_mut(|i| i.consume_key(egui::Modifiers::CTRL, *key)))
            .map(|(screen, _)| screen)
    };

    if ui.ctx().input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::B)) {
        *sidebar_collapsed = !*sidebar_collapsed;
    }
    screen
}

impl eframe::App for Shell {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Drain background work outcomes
        self.state.tick();
        // Request repaint so UI updates when async work completes
        ui.ctx().request_repaint();

        let preference = self.state.theme();
        if self.applied_theme.as_deref() != Some(preference.as_str()) {
            setup_theme(ui.ctx(), &preference);
            self.applied_theme = Some(preference);
        }

        let mut selected = self.state.navigation.selected;
        if let Some(screen) = handle_shortcuts(ui, &mut self.sidebar_collapsed) {
            selected = screen;
        }
        if ui.ctx().input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::F)) {
            self.state.focus_search = true;
        }
        if ui.ctx().input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::R)) {
            self.state.refresh();
        }
        if ui.ctx().input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F1)) {
            self.state.show_shortcuts = !self.state.show_shortcuts;
        } else if self.state.show_shortcuts
            && ui.ctx().input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.state.show_shortcuts = false;
        }
        // Taken here so the search field can take focus the frame it was asked for.
        let focus_search = std::mem::take(&mut self.state.focus_search);

        // Topbar
        Panel::top("topbar")
            .frame(Frame::new().fill(ui.visuals().panel_fill))
            .show(ui, |ui| {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    // Menu button (hamburger) to toggle sidebar
                    if ui.button("☰").on_hover_text("Thu gọn/Mở rộng thanh bên (Ctrl+B)").clicked() {
                        self.sidebar_collapsed = !self.sidebar_collapsed;
                    }
                    ui.add_space(8.0);
                    ui.strong("TM App Manager");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("?").on_hover_text("Phím tắt (F1)").clicked() {
                            self.state.show_shortcuts = !self.state.show_shortcuts;
                        }
                        ui.add_space(8.0);
                        let theme_icon = match self.state.theme().as_str() {
                            "light" => "☀",
                            "dark" => "☾",
                            _ => "◐",
                        };
                        if ui
                            .button(theme_icon)
                            .on_hover_text(format!("Đổi giao diện sáng/tối (hiện: {}) — cần lưu ở Cài đặt", self.state.theme()))
                            .clicked()
                        {
                            self.state.cycle_theme();
                        }
                        ui.add_space(8.0);
                        if ui.button("⟳ Làm mới").on_hover_text("Ctrl+R").clicked() {
                            self.state.refresh();
                        }
                        ui.add_space(8.0);
                        let search = ui.add(
                            egui::TextEdit::singleline(&mut self.state.search_query)
                                .hint_text("Tìm kiếm ứng dụng… (Ctrl+F)")
                                .desired_width(220.0),
                        );
                        if focus_search {
                            search.request_focus();
                        }
                        if self.state.search_active()
                            && ui.button("✕").on_hover_text("Xoá tìm kiếm").clicked()
                        {
                            self.state.search_query.clear();
                        }
                    });
                });
                ui.add_space(4.0);
            });

        // Sidebar
        let sidebar_width = if self.sidebar_collapsed { 56.0 } else { 184.0 };
        Panel::left("nav")
            .resizable(false)
            .exact_size(sidebar_width)
            .frame(Frame::side_top_panel(ui.style()))
            .show(ui, |ui| {
                if self.sidebar_collapsed {
                    // Collapsed: show only icons
                    ui.add_space(10.0);
                    ui.vertical_centered(|ui| {
                        ui.label(egui::RichText::new("TM").size(14.0).strong());
                    });
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(6.0);
                    for screen in crate::navigation::Screen::ALL {
                        let active = selected == screen;
                        if ui.selectable_label(active, screen.icon()).on_hover_text(screen.title()).clicked() && !active {
                            selected = screen;
                        }
                    }
                } else {
                    // Expanded: show icons + labels
                    crate::navigation::rail(ui, &mut selected);
                }
            });

        // Main content
        egui::CentralPanel::default()
            .frame(Frame::central_panel(ui.style()))
            .show(ui, |ui| self.state.screen_ui(ui));

        // Bottom operation strip
        let (status_text, status_color) = self.state.status_line();
        Panel::bottom("bottom_strip")
            .frame(Frame::new().fill(ui.visuals().panel_fill).inner_margin(Margin::symmetric(16, 8)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(status_text).color(status_color).weak());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("⚙ Cài đặt").clicked() {
                            selected = crate::navigation::Screen::Settings;
                        }
                        ui.add_space(8.0);
                        let unavailable = "Phase này chưa có build — Core mới chỉ quét và kiểm tra ứng dụng";
                        ui.add_enabled(false, egui::Button::new("🚀 Triển khai"))
                            .on_disabled_hover_text("Phase này chưa có triển khai");
                        ui.add_space(8.0);
                        ui.add_enabled(false, egui::Button::new("📦 Build"))
                            .on_disabled_hover_text(unavailable);
                    });
                });
            });

        self.state.navigation.selected = selected;

        if self.state.show_shortcuts {
            let mut open = true;
            egui::Window::new("Phím tắt")
                .open(&mut open)
                .resizable(false)
                .default_pos([220.0, 140.0])
                .show(ui, |ui| {
                    egui::Grid::new("shortcut-help")
                        .num_columns(2)
                        .spacing([14.0, 4.0])
                        .striped(true)
                        .show(ui, |ui| {
                            for (keys, what) in SHORTCUTS {
                                ui.label(egui::RichText::new(keys).monospace());
                                ui.label(what);
                                ui.end_row();
                            }
                        });
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("Esc đóng bảng này.")
                            .weak()
                            .small(),
                    );
                });
            if !open {
                self.state.show_shortcuts = false;
            }
        }
    }
}

/// Every binding the shell actually implements, for the F1 reference.
const SHORTCUTS: [(&str, &str); 5] = [
    ("Ctrl + 1…4", "Chuyển màn hình"),
    ("Ctrl + B", "Thu gọn / mở thanh bên"),
    ("Ctrl + F", "Tìm kiếm ứng dụng"),
    ("Ctrl + R", "Làm mới dữ liệu Core"),
    ("F1", "Bảng phím tắt này"),
];
