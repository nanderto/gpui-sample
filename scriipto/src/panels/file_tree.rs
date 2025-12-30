use crate::app::IDEApplication;
use gpui::{div, prelude::*, px};

pub struct FileTree<'a> {
    #[allow(dead_code)]
    app: &'a IDEApplication,
}

impl<'a> FileTree<'a> {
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
            .bg(colors.background)
            .child(
                // Horizontal tab bar for Explorer/Connections
                div()
                    .flex()
                    .h(px(35.0))
                    .bg(colors.panel_background)
                    .border_b_1()
                    .border_color(colors.border)
                    .child(self.render_explorer_tab("Explorer", 0, true, &colors))
                    .child(self.render_explorer_tab("Connections", 1, false, &colors))
            )
            .child(
                // Tab content
                div()
                    .flex_1()
                    .p_2()
                    .child(match 0 {
                        0 => div().child(self.render_explorer_content(&colors)),
                        1 => div().child(self.render_connections_content(&colors)),
                        _ => div().child("Unknown tab"),
                    })
            )
    }

    fn render_explorer_tab(&self, title: &str, _index: usize, is_active: bool, colors: &std::sync::Arc<crate::app::ThemeColors>) -> impl IntoElement {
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
            .text_sm()
            .text_color(if is_active { colors.text_active } else { colors.text_normal })
            .child(title)
    }

    fn render_explorer_content(&self, colors: &std::sync::Arc<crate::app::ThemeColors>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .child(
                div()
                    .text_sm()
                    .text_color(colors.text_normal)
                    .mb_2()
                    .child("FILES")
            )
            .child(
                div()
                    .text_sm()
                    .text_color(colors.text_inactive)
                    .child("📁 src/\n  📄 main.rs\n  📄 lib.rs\n  📄 app.rs\n  📁 ui/\n  📁 panels/\n📄 Cargo.toml\n📄 .gitignore")
            )
    }

    fn render_connections_content(&self, colors: &std::sync::Arc<crate::app::ThemeColors>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .child(
                div()
                    .text_sm()
                    .text_color(colors.text_normal)
                    .mb_2()
                    .child("CONNECTIONS")
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .p_2()
                            .bg(colors.panel_background)
                            .rounded_md()
                            .hover(|style| style.bg(colors.hover_background))
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(colors.text_normal)
                                    .child("🔗 Database Connection")
                            )
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .p_2()
                            .bg(colors.panel_background)
                            .rounded_md()
                            .hover(|style| style.bg(colors.hover_background))
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(colors.text_normal)
                                    .child("🌐 API Endpoint")
                            )
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .p_2()
                            .bg(colors.panel_background)
                            .rounded_md()
                            .hover(|style| style.bg(colors.hover_background))
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(colors.text_normal)
                                    .child("☁️ Cloud Service")
                            )
                    )
            )
    }
}
