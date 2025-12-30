use crate::app::IDEApplication;
use gpui::{div, prelude::*};

pub struct InputPanel<'a> {
    #[allow(dead_code)]
    app: &'a IDEApplication,
}

impl<'a> InputPanel<'a> {
    pub fn new(app: &'a IDEApplication) -> Self {
        Self { app }
    }

    pub fn render(&self) -> impl IntoElement {
        let colors = self.app.get_theme_colors();
        div()
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .p_4()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .text_color(colors.text_active)
                            .child("Project Settings")
                    )
                    .child(self.render_input_field("Project Name", "scriipto", &colors))
                    .child(self.render_input_field("Version", "0.1.0", &colors))
            )
    }

    fn render_input_field(&self, label: &str, value: &str, colors: &std::sync::Arc<crate::app::ThemeColors>) -> impl IntoElement {
        let label = label.to_string();
        let value = value.to_string();
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_xs()
                    .text_color(colors.text_normal)
                    .child(label)
            )
            .child(
                div()
                    .px_2()
                    .py_1()
                    .bg(colors.panel_background)
                    .border_1()
                    .border_color(colors.border)
                    .text_sm()
                    .text_color(colors.text_active)
                    .child(value)
            )
    }
}
