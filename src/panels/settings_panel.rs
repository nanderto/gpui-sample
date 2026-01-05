use crate::app::IDEApplication;
use crate::state::Theme;
use gpui::{Context, MouseButton, MouseDownEvent, div, prelude::*, px, rgb};

pub struct SettingsPanel<'a> {
    app: &'a IDEApplication,
}

impl<'a> SettingsPanel<'a> {
    pub fn new(app: &'a IDEApplication) -> Self {
        Self { app }
    }

    pub fn render(&self, cx: &mut Context<IDEApplication>) -> impl IntoElement {
        let colors = self.app.get_theme_colors();
        div()
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .bg(colors.background)
            .child(
                // Header
                div()
                    .flex()
                    .h(px(35.0))
                    .bg(colors.panel_background)
                    .border_b_1()
                    .border_color(colors.border)
                    .items_center()
                    .px_3()
                    .child(
                        div()
                            .text_sm()
                            .text_color(colors.text_active)
                            .child("Settings"),
                    ),
            )
            .child(
                // Settings content
                div()
                    .flex_1()
                    .p_4()
                    .child(self.render_settings_content(cx, &colors)),
            )
    }

    fn render_settings_content(
        &self,
        cx: &mut Context<IDEApplication>,
        colors: &std::sync::Arc<crate::app::ThemeColors>,
    ) -> impl IntoElement {
        div().flex().flex_col().gap_4().child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_lg()
                        .text_color(colors.text_active)
                        .child("Appearance"),
                )
                .child(self.render_theme_selector(cx, colors)),
        )
    }

    fn render_theme_selector(
        &self,
        cx: &mut Context<IDEApplication>,
        colors: &std::sync::Arc<crate::app::ThemeColors>,
    ) -> impl IntoElement {
        let current_theme = self.app.get_theme();

        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_sm()
                    .text_color(colors.text_active)
                    .font_weight(gpui::FontWeight::BOLD)
                    .child("Theme"),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(self.render_theme_radio(
                        "Dark",
                        Theme::Dark,
                        current_theme == Theme::Dark,
                        cx,
                        colors,
                    ))
                    .child(self.render_theme_radio(
                        "Light",
                        Theme::Light,
                        current_theme == Theme::Light,
                        cx,
                        colors,
                    ))
                    .child(self.render_theme_radio(
                        "Abys",
                        Theme::Abys,
                        current_theme == Theme::Abys,
                        cx,
                        colors,
                    ))
                    .child(self.render_theme_radio(
                        "Gruvbox",
                        Theme::Gruvbox,
                        current_theme == Theme::Gruvbox,
                        cx,
                        colors,
                    )),
            )
    }

    fn render_theme_radio(
        &self,
        label: &str,
        theme: Theme,
        is_selected: bool,
        cx: &mut Context<IDEApplication>,
        colors: &std::sync::Arc<crate::app::ThemeColors>,
    ) -> impl IntoElement {
        let label = label.to_string();
        div()
            .flex()
            .items_center()
            .gap_2()
            .px_2()
            .py_1()
            .rounded_md()
            .hover(|style| style.bg(colors.hover_background))
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |app, _event: &MouseDownEvent, _window, _cx| {
                    app.set_theme(theme);
                    // Theme change will be saved on next natural save point (window close, etc.)
                    // This avoids blocking the UI thread with synchronous file I/O
                }),
            )
            .child(
                // Radio button circle
                div()
                    .flex()
                    .justify_center()
                    .items_center()
                    .w(px(16.0))
                    .h(px(16.0))
                    .border_1()
                    .border_color(if is_selected {
                        colors.active_accent
                    } else {
                        colors.border
                    })
                    .rounded_full()
                    .bg(if is_selected {
                        colors.active_accent
                    } else {
                        colors.panel_background
                    })
                    .child(
                        // Inner filled circle when selected
                        if is_selected {
                            div().w(px(8.0)).h(px(8.0)).rounded_full().bg(match theme {
                                Theme::Dark => colors.text_active,
                                Theme::Light => rgb(0xffffff), // White dot for light theme
                                Theme::Abys => colors.text_active,
                                Theme::Gruvbox => colors.text_active,
                            })
                        } else {
                            div()
                        },
                    ),
            )
            .child(div().text_sm().text_color(colors.text_normal).child(label))
    }
}
