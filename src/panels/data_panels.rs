use crate::app::IDEApplication;
use gpui::{div, prelude::*};

pub struct DataPanels<'a> {
    #[allow(dead_code)]
    app: &'a IDEApplication,
}

impl<'a> DataPanels<'a> {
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
            .gap_2()
            .p_2()
            .child(self.render_data_panel("Database", vec!["Users", "Products", "Orders"], &colors))
            .child(self.render_data_panel("API Endpoints", vec!["/api/users", "/api/products"], &colors))
            .child(self.render_data_panel("Environment", vec!["Development", "Staging", "Production"], &colors))
    }

    fn render_data_panel(&self, title: &str, items: Vec<&str>, colors: &std::sync::Arc<crate::app::ThemeColors>) -> impl IntoElement {
        let title = title.to_string();
        let items: Vec<String> = items.into_iter().map(|s| s.to_string()).collect();
        div()
            .flex()
            .flex_col()
            .bg(colors.background)
            .border_1()
            .border_color(colors.border)
            .rounded_md()
            .child(
                div()
                    .p_2()
                    .bg(colors.panel_background)
                    .text_sm()
                    .text_color(colors.text_active)
                    .child(title)
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .p_2()
                    .children(items.into_iter().map(move |item| {
                        div()
                            .py_1()
                            .px_2()
                            .hover(|style| style.bg(colors.hover_background))
                            .text_sm()
                            .text_color(colors.text_normal)
                            .child(item)
                    }))
            )
    }
}
