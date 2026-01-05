use crate::app::IDEApplication;
use gpui::{div, prelude::*, px};

pub struct MainContent<'a> {
    app: &'a IDEApplication,
}

impl<'a> MainContent<'a> {
    pub fn new(app: &'a IDEApplication) -> Self {
        Self { app }
    }

    pub fn render(&self) -> impl IntoElement {
        let colors = self.app.get_theme_colors();
        div()
            .flex()
            .flex_col()
            .flex_1()
            .child(
                // Horizontal tab bar
                div()
                    .flex()
                    .h(px(35.0))
                    .bg(colors.panel_background)
                    .border_b_1()
                    .border_color(colors.border)
                    .children(
                        self.app.open_tabs.iter().enumerate().map(|(index, tab)| {
                            self.render_horizontal_tab(
                                &tab.name,
                                index,
                                index == self.app.selected_main_tab,
                                &colors
                            )
                        })
                    )
            )
            .child(
                // Content area
                div()
                    .flex_1()
                    .bg(colors.background)
                    .child(self.render_text_editor(&colors))
            )
    }

    fn render_horizontal_tab(&self, title: &str, _index: usize, is_active: bool, colors: &std::sync::Arc<crate::app::ThemeColors>) -> impl IntoElement {
        let title = title.to_string();
        div()
            .flex()
            .items_center()
            .px_3()
            .h_full()
            .bg(if is_active { colors.background } else { colors.panel_background })
            .border_r_1()
            .border_color(colors.border)
            .hover(|style| {
                if !is_active {
                    style.bg(colors.hover_background)
                } else {
                    style
                }
            })
            .child(
                div()
                    .text_sm()
                    .text_color(if is_active { colors.text_active } else { colors.text_normal })
                    .child(title)
            )
            .child(
                div()
                    .ml_2()
                    .w(px(16.0))
                    .h(px(16.0))
                    .hover(|style| style.bg(colors.hover_background))
                    .text_xs()
                    .text_color(colors.text_inactive)
                    .child("×")
            )
    }

    fn render_text_editor(&self, colors: &std::sync::Arc<crate::app::ThemeColors>) -> impl IntoElement {
        div()
            .w_full()
            .h_full()
            .p_4()
            .text_sm()
            .text_color(colors.text_normal)
            .child("// Welcome to the IDE!\n// This is where code editing will happen\n\nfn main() {\n    println!(\"Hello, IDE!\");\n}")
    }
}
