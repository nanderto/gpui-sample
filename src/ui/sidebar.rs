use crate::app::IDEApplication;
use crate::panels::{FileTree, DataPanels, InputPanel, SettingsPanel};
use gpui::{div, prelude::*, px, svg, Context, MouseButton, MouseDownEvent};

pub struct Sidebar<'a> {
    app: &'a IDEApplication,
}

impl<'a> Sidebar<'a> {
    pub fn new(app: &'a IDEApplication) -> Self {
        Self { app }
    }

    pub fn render(&self, cx: &mut Context<IDEApplication>) -> impl IntoElement {
        let colors = self.app.get_theme_colors();
        div()
            .flex()
            .w(px(self.app.left_panel_width))
            .h_full()
            .bg(colors.panel_background)
            .border_r_1()
            .border_color(colors.border)
            .child(
                // Vertical tab bar (fixed width)
                div()
                    .flex()
                    .flex_col()
                    .w(px(72.0))
                    .h_full()
                    .bg(colors.tab_background)
                    .child(self.render_vertical_tab("icons/file.svg", 0, cx, &colors))
                    .child(self.render_vertical_tab("icons/home.svg", 1, cx, &colors))
                    .child(self.render_vertical_tab("icons/search.svg", 2, cx, &colors))
                    .child(self.render_vertical_tab("icons/settings_24.svg", 3, cx, &colors))
            )
            .child(
                // Expandable content panel - only render the active panel for performance
                // This matches Svelte's compile-time optimization: only render what's visible
                div()
                    .flex_1()
                    .h_full()
                    .child(match self.app.selected_left_tab {
                        0 => FileTree::new(self.app).render().into_any_element(),
                        1 => DataPanels::new(self.app).render().into_any_element(),
                        2 => InputPanel::new(self.app).render().into_any_element(),
                        3 => SettingsPanel::new(self.app).render(cx).into_any_element(),
                        _ => div().child("Unknown tab").into_any_element(),
                    })
            )
    }

    fn render_vertical_tab(&self, icon_path: &str, index: usize, cx: &mut Context<IDEApplication>, colors: &std::sync::Arc<crate::app::ThemeColors>) -> impl IntoElement {
        let is_active = self.app.selected_left_tab == index;
        let icon_path = icon_path.to_string();
        div()
            .flex()
            .justify_center()
            .items_center()
            .w_full()
            .h(px(48.0))
            .bg(if is_active { colors.background } else { colors.tab_background })
            .border_r_2()
            .border_color(if is_active { colors.active_accent } else { colors.tab_background })
            .hover(|style| {
                if !is_active {
                    style.bg(colors.hover_background)
                } else {
                    style
                }
            })
            .on_mouse_down(MouseButton::Left, cx.listener(move |app, _event: &MouseDownEvent, _window, _cx| {
                app.selected_left_tab = index;
                // Don't call update_app_state() here - it's just a UI state change
                // State will be saved on window close or manual save
            }))
            .child(
                svg()
                    .path(icon_path)
                    .size_5()
                    .text_color(if is_active { colors.text_active } else { colors.text_inactive })
            )
    }
}