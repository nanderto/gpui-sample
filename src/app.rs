use crate::state::{AppState, TabState, Theme};
use crate::ui::{BottomPanel, MainContent, MenuBar, Sidebar, StatusBar};
use gpui::{
    Context, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Window, div,
    prelude::*, px, rgb,
};
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct ThemeColors {
    pub background: gpui::Rgba,
    pub panel_background: gpui::Rgba,
    pub tab_background: gpui::Rgba,
    pub border: gpui::Rgba,
    pub active_accent: gpui::Rgba,
    pub text_active: gpui::Rgba,
    pub text_normal: gpui::Rgba,
    pub text_inactive: gpui::Rgba,
    pub hover_background: gpui::Rgba,
    pub divider_default: gpui::Rgba,
    pub divider_drag: gpui::Rgba,
    pub terminal_background: gpui::Rgba,
    pub terminal_text: gpui::Rgba,
}

impl ThemeColors {
    pub fn dark() -> Self {
        Self {
            background: rgb(0x1e1e1e),
            panel_background: rgb(0x2d2d30),
            tab_background: rgb(0x252526),
            border: rgb(0x3e3e42),
            active_accent: rgb(0x007acc),
            text_active: rgb(0xffffff),
            text_normal: rgb(0xcccccc),
            text_inactive: rgb(0x999999),
            hover_background: rgb(0x323233),
            divider_default: rgb(0x3e3e42),
            divider_drag: rgb(0x007acc),
            terminal_background: rgb(0x0c0c0c),
            terminal_text: rgb(0x00ff00),
        }
    }

    pub fn light() -> Self {
        Self {
            background: rgb(0xffffff),
            panel_background: rgb(0xf3f3f3),
            tab_background: rgb(0xe8e8e8),
            border: rgb(0xe4e4e4),
            active_accent: rgb(0x007acc),
            text_active: rgb(0x000000),
            text_normal: rgb(0x333333),
            text_inactive: rgb(0x666666),
            hover_background: rgb(0xe8e8e8),
            divider_default: rgb(0xe4e4e4),
            divider_drag: rgb(0x007acc),
            terminal_background: rgb(0xf5f5f5),
            terminal_text: rgb(0x006400),
        }
    }

    pub fn abys() -> Self {
        // Abys theme: Deep dark blue/purple tones inspired by ocean depths
        Self {
            background: rgb(0x000c18),          // Very dark blue-black
            panel_background: rgb(0x1a1a2e),    // Dark purple-blue surface
            tab_background: rgb(0x2a2a40),      // Slightly lighter dark purple
            border: rgb(0x3a3a5a),              // Muted purple-gray border
            active_accent: rgb(0x5a189a),       // Deep purple accent
            text_active: rgb(0xe0e0ff),         // Light blue-white text
            text_normal: rgb(0x8a8a9a),         // Muted purple-gray text
            text_inactive: rgb(0x6b6b7a),       // Darker purple-gray
            hover_background: rgb(0x252540),    // Dark purple hover
            divider_default: rgb(0x3a3a5a),     // Same as border
            divider_drag: rgb(0x5a189a),        // Deep purple on drag
            terminal_background: rgb(0x000810), // Very dark terminal
            terminal_text: rgb(0xe0e0ff),       // Light blue-white terminal text
        }
    }

    pub fn gruvbox() -> Self {
        // Gruvbox Dark theme
        Self {
            background: rgb(0x1d2021),
            panel_background: rgb(0x32302f),
            tab_background: rgb(0x282828),
            border: rgb(0x504945),
            active_accent: rgb(0x83a598),
            text_active: rgb(0xfbf1c7),
            text_normal: rgb(0xebdbb2),
            text_inactive: rgb(0xa89984),
            hover_background: rgb(0x665c54),
            divider_default: rgb(0x504945),
            divider_drag: rgb(0x83a598),
            terminal_background: rgb(0x1d2021),
            terminal_text: rgb(0xebdbb2),
        }
    }
}

#[derive(Debug)]
pub struct IDEApplication {
    pub selected_left_tab: usize,
    pub selected_main_tab: usize,
    pub selected_bottom_tab: usize,
    pub left_panel_width: f32,
    pub bottom_panel_height: f32,
    pub is_dragging_left_divider: bool,
    pub is_dragging_bottom_divider: bool,
    pub drag_start_x: Option<f32>,
    pub drag_start_y: Option<f32>,
    pub open_tabs: Vec<TabState>,
    pub app_state: AppState,
    cached_theme_colors: Arc<ThemeColors>,
}

impl IDEApplication {
    pub const MENU_BAR_HEIGHT: f32 = 30.0;
    pub const STATUS_BAR_HEIGHT: f32 = 22.0;

    pub fn new() -> Self {
        let app_state = AppState::load();
        let theme = app_state.theme;
        Self {
            selected_left_tab: app_state.panel_state.selected_left_tab,
            selected_main_tab: app_state.panel_state.selected_main_tab,
            selected_bottom_tab: app_state.panel_state.selected_bottom_tab,
            left_panel_width: app_state.panel_state.left_panel_width,
            bottom_panel_height: app_state.panel_state.bottom_panel_height,
            is_dragging_left_divider: false,
            is_dragging_bottom_divider: false,
            drag_start_x: None,
            drag_start_y: None,
            open_tabs: app_state.open_tabs.clone(),
            app_state,
            cached_theme_colors: Arc::new(Self::get_theme_colors_for_theme(theme)),
        }
    }

    fn get_theme_colors_for_theme(theme: Theme) -> ThemeColors {
        match theme {
            Theme::Dark => ThemeColors::dark(),
            Theme::Light => ThemeColors::light(),
            Theme::Abys => ThemeColors::abys(),
            Theme::Gruvbox => ThemeColors::gruvbox(),
        }
    }

    pub fn get_theme(&self) -> Theme {
        self.app_state.theme
    }

    pub fn get_theme_colors(&self) -> Arc<ThemeColors> {
        // Return Arc for efficient sharing without cloning
        Arc::clone(&self.cached_theme_colors)
    }

    pub fn set_theme(&mut self, theme: Theme) {
        self.app_state.update_theme(theme);
        // Update cache immediately
        self.cached_theme_colors = Arc::new(Self::get_theme_colors_for_theme(theme));
    }

    pub fn get_window_bounds(&self) -> (f32, f32, f32, f32, bool) {
        let wb = &self.app_state.window_bounds;
        (wb.x, wb.y, wb.width, wb.height, wb.is_maximized)
    }

    pub fn start_left_divider_drag(&mut self, x: f32) {
        self.is_dragging_left_divider = true;
        self.drag_start_x = Some(x);
    }

    pub fn start_bottom_divider_drag(&mut self, y: f32) {
        self.is_dragging_bottom_divider = true;
        self.drag_start_y = Some(y);
    }

    pub fn update_left_panel_width(&mut self, x: f32) {
        if self.is_dragging_left_divider {
            let delta = x - self.drag_start_x.unwrap_or(x);
            let new_width = (self.left_panel_width + delta)
                .max(150.0) // Minimum width - enough to show icons
                .min(800.0); // Maximum width - don't take over the whole screen
            self.left_panel_width = new_width;
            self.drag_start_x = Some(x);
        }
    }

    pub fn update_bottom_panel_height(&mut self, y: f32) {
        if self.is_dragging_bottom_divider {
            let delta = self.drag_start_y.unwrap_or(y) - y; // Inverted because dragging up decreases y
            let new_height = (self.bottom_panel_height + delta)
                .max(80.0) // Minimum height - enough to show tabs
                .min(500.0); // Maximum height - don't take over the whole screen
            self.bottom_panel_height = new_height;
            self.drag_start_y = Some(y);
        }
    }

    pub fn stop_dragging(&mut self) {
        self.is_dragging_left_divider = false;
        self.is_dragging_bottom_divider = false;
        self.drag_start_x = None;
        self.drag_start_y = None;
        self.update_app_state();
    }

    pub fn update_app_state(&mut self) {
        self.app_state.update_panel_state(
            self.left_panel_width,
            self.bottom_panel_height,
            self.selected_left_tab,
            self.selected_main_tab,
            self.selected_bottom_tab,
        );
    }

    fn render_vertical_divider(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.get_theme_colors();
        let is_dragging = self.is_dragging_left_divider;
        div()
            .w(px(4.0))
            .h_full()
            .bg(if is_dragging {
                colors.divider_drag
            } else {
                colors.divider_default
            })
            .hover(|style| style.bg(colors.divider_drag))
            .cursor_col_resize()
            .flex()
            .justify_center()
            .items_center()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|app, event: &MouseDownEvent, _window, _cx| {
                    app.start_left_divider_drag(event.position.x.into());
                }),
            )
            .child(
                div()
                    .w(px(1.0))
                    .h(px(20.0))
                    .bg(if is_dragging {
                        colors.text_active
                    } else {
                        colors.text_inactive
                    })
                    .rounded_sm(),
            )
    }

    fn render_horizontal_divider(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.get_theme_colors();
        let is_dragging = self.is_dragging_bottom_divider;
        div()
            .w_full()
            .h(px(4.0))
            .bg(if is_dragging {
                colors.divider_drag
            } else {
                colors.divider_default
            })
            .hover(|style| style.bg(colors.divider_drag))
            .cursor_row_resize()
            .flex()
            .justify_center()
            .items_center()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|app, event: &MouseDownEvent, _window, _cx| {
                    app.start_bottom_divider_drag(event.position.y.into());
                }),
            )
            .child(
                div()
                    .w(px(20.0))
                    .h(px(1.0))
                    .bg(if is_dragging {
                        colors.text_active
                    } else {
                        colors.text_inactive
                    })
                    .rounded_sm(),
            )
    }
}

/// Creates an IDEApplication with default state for testing purposes.
/// Avoids loading from disk so tests are deterministic.
#[cfg(test)]
impl IDEApplication {
    pub fn new_for_test() -> Self {
        let app_state = AppState::default();
        let theme = app_state.theme;
        Self {
            selected_left_tab: app_state.panel_state.selected_left_tab,
            selected_main_tab: app_state.panel_state.selected_main_tab,
            selected_bottom_tab: app_state.panel_state.selected_bottom_tab,
            left_panel_width: app_state.panel_state.left_panel_width,
            bottom_panel_height: app_state.panel_state.bottom_panel_height,
            is_dragging_left_divider: false,
            is_dragging_bottom_divider: false,
            drag_start_x: None,
            drag_start_y: None,
            open_tabs: app_state.open_tabs.clone(),
            app_state,
            cached_theme_colors: Arc::new(Self::get_theme_colors_for_theme(theme)),
        }
    }
}

impl Render for IDEApplication {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.get_theme_colors();
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(colors.background)
            .on_mouse_move(cx.listener(|app, event: &MouseMoveEvent, _window, _cx| {
                if app.is_dragging_left_divider {
                    app.update_left_panel_width(event.position.x.into());
                }
                if app.is_dragging_bottom_divider {
                    app.update_bottom_panel_height(event.position.y.into());
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|app, _event: &MouseUpEvent, window, _cx| {
                    app.stop_dragging();
                    // Save state after dragging operations
                    let bounds = window.bounds();
                    app.app_state.update_window_bounds(
                        bounds.origin.x.into(),
                        bounds.origin.y.into(),
                        bounds.size.width.into(),
                        bounds.size.height.into(),
                        window.is_maximized(),
                    );
                    app.update_app_state();
                    let state_to_save = app.app_state.clone();
                    std::thread::spawn(move || {
                        if let Err(e) = state_to_save.save_blocking() {
                            eprintln!("Failed to save app state after drag: {}", e);
                        }
                    });
                }),
            )
            .on_key_down(cx.listener(|app, event: &KeyDownEvent, window, _cx| {
                // Ctrl+S to save state manually
                if event.keystroke.modifiers.control && event.keystroke.key == "s" {
                    let bounds = window.bounds();
                    app.app_state.update_window_bounds(
                        bounds.origin.x.into(),
                        bounds.origin.y.into(),
                        bounds.size.width.into(),
                        bounds.size.height.into(),
                        window.is_maximized(),
                    );
                    app.update_app_state();
                    let state_to_save = app.app_state.clone();
                    std::thread::spawn(move || {
                        if let Err(e) = state_to_save.save_blocking() {
                            eprintln!("Failed to save app state manually: {}", e);
                        }
                    });
                    println!("State save triggered manually via Ctrl+S");
                }
            }))
            .child(MenuBar::new(self).render(window, cx))
            .child(
                div().flex().flex_1().child(
                    div()
                        .flex()
                        .flex_1()
                        .child(Sidebar::new(self).render(cx))
                        .child(self.render_vertical_divider(cx))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .child(MainContent::new(self).render())
                                .child(self.render_horizontal_divider(cx))
                                .child(BottomPanel::new(self).render()),
                        ),
                ),
            )
            .child(StatusBar::new(self).render())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Theme;

    // ── IDEApplication unit tests (no GPUI context needed) ──

    #[test]
    fn test_app_creates_with_defaults() {
        let app = IDEApplication::new_for_test();
        assert_eq!(app.selected_left_tab, 0);
        assert_eq!(app.selected_main_tab, 0);
        assert_eq!(app.selected_bottom_tab, 0);
        assert_eq!(app.left_panel_width, 300.0);
        assert_eq!(app.bottom_panel_height, 200.0);
        assert!(!app.is_dragging_left_divider);
        assert!(!app.is_dragging_bottom_divider);
        assert_eq!(app.open_tabs.len(), 3);
    }

    #[test]
    fn test_theme_switching_updates_colors() {
        let mut app = IDEApplication::new_for_test();

        // Default is Gruvbox
        let gruvbox_bg = app.get_theme_colors().background;

        app.set_theme(Theme::Dark);
        let dark_colors = app.get_theme_colors();
        assert_eq!(dark_colors.background, ThemeColors::dark().background);

        app.set_theme(Theme::Light);
        let light_colors = app.get_theme_colors();
        assert_eq!(light_colors.background, ThemeColors::light().background);

        app.set_theme(Theme::Abys);
        let abys_colors = app.get_theme_colors();
        assert_eq!(abys_colors.background, ThemeColors::abys().background);

        app.set_theme(Theme::Gruvbox);
        let restored = app.get_theme_colors();
        assert_eq!(restored.background, gruvbox_bg);
    }

    #[test]
    fn test_theme_colors_are_distinct() {
        let dark = ThemeColors::dark();
        let light = ThemeColors::light();
        let abys = ThemeColors::abys();
        let gruvbox = ThemeColors::gruvbox();

        // Each theme should have a unique background
        assert_ne!(dark.background, light.background);
        assert_ne!(dark.background, abys.background);
        assert_ne!(dark.background, gruvbox.background);
        assert_ne!(light.background, abys.background);
    }

    #[test]
    fn test_theme_colors_arc_sharing() {
        let app = IDEApplication::new_for_test();
        let colors1 = app.get_theme_colors();
        let colors2 = app.get_theme_colors();
        // Should be the same Arc instance (pointer equality)
        assert!(Arc::ptr_eq(&colors1, &colors2));
    }

    #[test]
    fn test_theme_switch_creates_new_arc() {
        let mut app = IDEApplication::new_for_test();
        let before = app.get_theme_colors();
        app.set_theme(Theme::Dark);
        let after = app.get_theme_colors();
        // Different Arc after theme change
        assert!(!Arc::ptr_eq(&before, &after));
    }

    // ── Left panel drag tests ──

    #[test]
    fn test_left_panel_drag_basic() {
        let mut app = IDEApplication::new_for_test();
        assert_eq!(app.left_panel_width, 300.0);

        app.start_left_divider_drag(300.0);
        assert!(app.is_dragging_left_divider);
        assert_eq!(app.drag_start_x, Some(300.0));

        // Drag right by 50px
        app.update_left_panel_width(350.0);
        assert_eq!(app.left_panel_width, 350.0);

        app.stop_dragging();
        assert!(!app.is_dragging_left_divider);
        assert_eq!(app.drag_start_x, None);
    }

    #[test]
    fn test_left_panel_min_constraint() {
        let mut app = IDEApplication::new_for_test();
        app.left_panel_width = 160.0;
        app.start_left_divider_drag(160.0);

        // Try to drag below minimum (150)
        app.update_left_panel_width(100.0); // -60px delta
        assert_eq!(app.left_panel_width, 150.0); // Clamped to min
    }

    #[test]
    fn test_left_panel_max_constraint() {
        let mut app = IDEApplication::new_for_test();
        app.left_panel_width = 790.0;
        app.start_left_divider_drag(790.0);

        // Try to drag above maximum (800)
        app.update_left_panel_width(850.0); // +60px delta
        assert_eq!(app.left_panel_width, 800.0); // Clamped to max
    }

    #[test]
    fn test_left_panel_no_update_when_not_dragging() {
        let mut app = IDEApplication::new_for_test();
        let original = app.left_panel_width;
        // Don't start drag, just try to update
        app.update_left_panel_width(500.0);
        assert_eq!(app.left_panel_width, original); // Unchanged
    }

    // ── Bottom panel drag tests ──

    #[test]
    fn test_bottom_panel_drag_basic() {
        let mut app = IDEApplication::new_for_test();
        assert_eq!(app.bottom_panel_height, 200.0);

        app.start_bottom_divider_drag(400.0);
        assert!(app.is_dragging_bottom_divider);

        // Drag up by 50px (y decreases → height increases)
        app.update_bottom_panel_height(350.0);
        assert_eq!(app.bottom_panel_height, 250.0);

        app.stop_dragging();
        assert!(!app.is_dragging_bottom_divider);
    }

    #[test]
    fn test_bottom_panel_min_constraint() {
        let mut app = IDEApplication::new_for_test();
        app.bottom_panel_height = 90.0;
        app.start_bottom_divider_drag(300.0);

        // Drag down (y increases → height decreases)
        app.update_bottom_panel_height(330.0); // -30px delta on height
        assert_eq!(app.bottom_panel_height, 80.0); // Clamped to min
    }

    #[test]
    fn test_bottom_panel_max_constraint() {
        let mut app = IDEApplication::new_for_test();
        app.bottom_panel_height = 490.0;
        app.start_bottom_divider_drag(200.0);

        // Drag up (y decreases → height increases)
        app.update_bottom_panel_height(140.0); // +60px delta on height
        assert_eq!(app.bottom_panel_height, 500.0); // Clamped to max
    }

    #[test]
    fn test_bottom_panel_no_update_when_not_dragging() {
        let mut app = IDEApplication::new_for_test();
        let original = app.bottom_panel_height;
        app.update_bottom_panel_height(100.0);
        assert_eq!(app.bottom_panel_height, original);
    }

    // ── State sync tests ──

    #[test]
    fn test_update_app_state_syncs() {
        let mut app = IDEApplication::new_for_test();
        app.selected_left_tab = 2;
        app.selected_main_tab = 1;
        app.selected_bottom_tab = 2;
        app.left_panel_width = 400.0;
        app.bottom_panel_height = 150.0;

        app.update_app_state();

        assert_eq!(app.app_state.panel_state.selected_left_tab, 2);
        assert_eq!(app.app_state.panel_state.selected_main_tab, 1);
        assert_eq!(app.app_state.panel_state.selected_bottom_tab, 2);
        assert_eq!(app.app_state.panel_state.left_panel_width, 400.0);
        assert_eq!(app.app_state.panel_state.bottom_panel_height, 150.0);
    }

    #[test]
    fn test_window_bounds_getter() {
        let app = IDEApplication::new_for_test();
        let (x, y, w, h, maximized) = app.get_window_bounds();
        assert_eq!(x, 100.0);
        assert_eq!(y, 100.0);
        assert_eq!(w, 1200.0);
        assert_eq!(h, 800.0);
        assert!(!maximized);
    }

    // NOTE: GPUI render tests using #[gpui::test] and TestAppContext are not
    // available on Windows because the `test-support` feature in gpui 0.2.2
    // unconditionally enables `wayland` + `x11` (Linux-only crates).
    // These tests should be added once gpui makes test-support platform-aware,
    // or when we switch to a path dependency on the Zed repo's gpui crate.
    //
    // Planned tests (blocked on test-support):
    // - test_app_renders_without_panic
    // - test_tab_selection_renders
    // - test_theme_change_in_window
}
