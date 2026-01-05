use crate::app::IDEApplication;
use gpui::{div, prelude::*, px, rgb, svg, Window, WindowControlArea, Context, MouseButton, MouseDownEvent};

pub struct MenuBar<'a> {
    #[allow(dead_code)]
    app: &'a IDEApplication,
}

impl<'a> MenuBar<'a> {
    pub fn new(app: &'a IDEApplication) -> Self {
        Self { app }
    }

    pub fn render(&self, window: &mut Window, cx: &mut Context<IDEApplication>) -> impl IntoElement {
        let colors = self.app.get_theme_colors();
        div()
            .flex()
            .items_center()
            .w_full()
            .h(px(IDEApplication::MENU_BAR_HEIGHT))
            .bg(colors.panel_background)
            .border_b_1()
            .border_color(colors.border)
            .child(
                div()
                    .flex()
                    .gap_4()
                    .pl_2()
                    .child(self.render_menu_item("File", &colors))
                    .child(self.render_menu_item("Edit", &colors))
                    .child(self.render_menu_item("View", &colors))
                    .child(self.render_menu_item("Go", &colors))
                    .child(self.render_menu_item("Run", &colors))
                    .child(self.render_menu_item("Terminal", &colors))
                    .child(self.render_menu_item("Help", &colors))
            )
            .child(
                // Draggable area in the middle
                div()
                    .flex_1()
                    .h_full()
                    .bg(colors.background)
                    .window_control_area(WindowControlArea::Drag)
            )
            .child(
                // Settings icon and window controls
                div()
                    .flex()
                    .child(self.render_settings_button(cx, &colors))
                    .child(self.render_minimize_button(&colors))
                    .child(self.render_maximize_button(window, &colors))
                    .child(self.render_close_button(&colors))
            )
    }

    fn render_menu_item(&self, label: &str, colors: &std::sync::Arc<crate::app::ThemeColors>) -> impl IntoElement {
        let label = label.to_string();
        div()
            .px_3()
            .py_1()
            .hover(|style| style.bg(colors.hover_background))
            .text_sm()
            .text_color(colors.text_normal)
            .child(label)
    }

    fn render_minimize_button(&self, colors: &std::sync::Arc<crate::app::ThemeColors>) -> impl IntoElement {
        div()
            .flex()
            .justify_center()
            .items_center()
            .w(px(30.0))
            .h(px(30.0))
            .window_control_area(WindowControlArea::Min)
            .hover(|style| style.bg(colors.hover_background))
            .text_sm()
            .text_color(colors.text_normal)
            .child("−")
    }

    fn render_maximize_button(&self, window: &mut Window, colors: &std::sync::Arc<crate::app::ThemeColors>) -> impl IntoElement {
        let is_maximized = window.is_maximized();
        
        div()
            .flex()
            .justify_center()
            .items_center()
            .w(px(30.0))
            .h(px(30.0))
            .window_control_area(WindowControlArea::Max)
            .hover(|style| style.bg(colors.hover_background))
            .child(
                div()
                    .flex()
                    .justify_center()
                    .items_center()
                    .child(
                        if is_maximized {
                            div().child(self.render_restore_icon(colors))
                        } else {
                            div().child(self.render_maximize_icon(colors))
                        }
                    )
            )
    }

    fn render_restore_icon(&self, colors: &std::sync::Arc<crate::app::ThemeColors>) -> impl IntoElement {
        div()
            .relative()
            .w(px(16.0))
            .h(px(16.0))
            .child(
                div()
                    .absolute()
                    .top(px(2.0))
                    .left(px(2.0))
                    .w(px(8.0))
                    .h(px(10.0))
                    .border_1()
                    .border_color(colors.text_normal)
                    .bg(colors.panel_background)
            )
            .child(
                div()
                    .absolute()
                    .top(px(0.0))
                    .left(px(6.0))
                    .w(px(8.0))
                    .h(px(10.0))
                    .border_1()
                    .border_color(colors.text_normal)
                    .bg(colors.background)
            )
    }

    fn render_maximize_icon(&self, colors: &std::sync::Arc<crate::app::ThemeColors>) -> impl IntoElement {
        div()
            .w(px(10.0))
            .h(px(10.0))
            .border_1()
            .border_color(colors.text_normal)
            .bg(colors.background)
    }

    fn render_close_button(&self, colors: &std::sync::Arc<crate::app::ThemeColors>) -> impl IntoElement {
        div()
            .flex()
            .justify_center()
            .items_center()
            .w(px(30.0))
            .h(px(30.0))
            .window_control_area(WindowControlArea::Close)
            .hover(|style| style.bg(rgb(0xe74c3c)))
            .text_sm()
            .text_color(colors.text_normal)
            .child("×")
    }

    fn render_settings_button(&self, cx: &mut Context<IDEApplication>, colors: &std::sync::Arc<crate::app::ThemeColors>) -> impl IntoElement {
        div()
            .flex()
            .justify_center()
            .items_center()
            .w(px(30.0))
            .h(px(30.0))
            .hover(|style| style.bg(colors.hover_background))
            .on_mouse_down(MouseButton::Left, cx.listener(|app, _event: &MouseDownEvent, _window, _cx| {
                app.selected_left_tab = 3;
                app.update_app_state();
            }))
            .child(
                svg()
                    .path("icons/settings_24.svg")
                    .size_4()
                    .text_color(colors.text_normal)
            )
    }
}
