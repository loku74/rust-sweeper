use gpui::*;

use super::theme::Theme;

pub fn bar_button(id: impl Into<ElementId>, theme: &Theme) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .line_height(relative(1.))
        .p_2()
        .border_1()
        .border_color(theme.border)
        .bg(theme.button_bg)
        .text_color(theme.text)
        .hover(|style| style.bg(theme.button_hover))
        .cursor_pointer()
}
