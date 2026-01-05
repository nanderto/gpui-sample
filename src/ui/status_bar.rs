use crate::app::IDEApplication;
use gpui::{div, prelude::*, px};

pub struct StatusBar<'a> {
    #[allow(dead_code)]
    app: &'a IDEApplication,
}

impl<'a> StatusBar<'a> {
    pub fn new(app: &'a IDEApplication) -> Self {
        Self { app }
    }

    pub fn render(&self) -> impl IntoElement {
        let colors = self.app.get_theme_colors();
        div()
            .flex()
            .items_center()
            .justify_between()
            .w_full()
            .h(px(IDEApplication::STATUS_BAR_HEIGHT))
            .bg(colors.active_accent)
            .px_3()
            .child(
                // Left side status items
                div()
                    .flex()
                    .gap_4()
                    .child(
                        div()
                            .text_xs()
                            .text_color(colors.text_active)
                            .child("main.rs")
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(colors.text_active)
                            .child("Ln 1, Col 1")
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(colors.text_active)
                            .child("UTF-8")
                    )
            )
            .child(
                // Right side status items
                div()
                    .flex()
                    .gap_4()
                    .child(
                        div()
                            .text_xs()
                            .text_color(colors.text_active)
                            .child("Rust")
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(colors.text_active)
                            .child("✓ Ready")
                    )
            )
    }
}
