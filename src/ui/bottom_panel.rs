use crate::app::IDEApplication;
use gpui::{div, prelude::*, px};

pub struct BottomPanel<'a> {
    app: &'a IDEApplication,
}

impl<'a> BottomPanel<'a> {
    pub fn new(app: &'a IDEApplication) -> Self {
        Self { app }
    }

    pub fn render(&self) -> impl IntoElement {
        let colors = self.app.get_theme_colors();
        div()
            .flex()
            .flex_col()
            .h(px(self.app.bottom_panel_height))
            .bg(colors.tab_background)
            .border_t_1()
            .border_color(colors.border)
            .child(
                // Bottom tab bar
                div()
                    .flex()
                    .h(px(35.0))
                    .bg(colors.panel_background)
                    .child(self.render_bottom_tab("Terminal", 0, &colors))
                    .child(self.render_bottom_tab("Problems", 1, &colors))
                    .child(self.render_bottom_tab("Output", 2, &colors)),
            )
            .child(
                // Bottom content
                div().flex_1().child(match self.app.selected_bottom_tab {
                    0 => div().child(self.render_terminal(&colors)),
                    1 => div().child(self.render_problems_panel(&colors)),
                    2 => div().child(self.render_output_panel(&colors)),
                    _ => div(),
                }),
            )
    }

    fn render_bottom_tab(
        &self,
        title: &str,
        index: usize,
        colors: &std::sync::Arc<crate::app::ThemeColors>,
    ) -> impl IntoElement {
        let is_active = self.app.selected_bottom_tab == index;
        let title = title.to_string();
        div()
            .flex()
            .items_center()
            .px_3()
            .h_full()
            .bg(if is_active {
                colors.background
            } else {
                colors.panel_background
            })
            .border_r_1()
            .border_color(colors.border)
            .hover(|style| {
                if !is_active {
                    style.bg(colors.hover_background)
                } else {
                    style
                }
            })
            .text_sm()
            .text_color(if is_active {
                colors.text_active
            } else {
                colors.text_normal
            })
            .child(title)
    }

    fn render_terminal(
        &self,
        colors: &std::sync::Arc<crate::app::ThemeColors>,
    ) -> impl IntoElement {
        div()
            .w_full()
            .h_full()
            .bg(colors.terminal_background)
            .p_2()
            .text_sm()
            .text_color(colors.terminal_text)
                               .child("PS C:\\dev\\tmp\\gpui-sample> cargo run\n   Compiling gpui-sample v0.1.0\n    Finished dev [unoptimized + debuginfo] target(s)")
    }

    fn render_problems_panel(
        &self,
        colors: &std::sync::Arc<crate::app::ThemeColors>,
    ) -> impl IntoElement {
        div()
            .w_full()
            .h_full()
            .p_2()
            .text_sm()
            .text_color(colors.text_normal)
            .child("No problems detected")
    }

    fn render_output_panel(
        &self,
        colors: &std::sync::Arc<crate::app::ThemeColors>,
    ) -> impl IntoElement {
        div()
            .w_full()
            .h_full()
            .p_2()
            .text_sm()
            .text_color(colors.text_normal)
            .child("Build output will appear here")
    }
}
