use crate::{QTheme, Size, State, theme::dp};
use gpui_kit::{
    ElementId, Entity, SharedString, StyleRefinement, Styled,
    component::{
        Sizable,
        clipboard::Clipboard,
        diff::{Diff, DiffState},
        input::{Editor, EditorState, GutterStyle},
        resizable::{ResizablePanel, resizable_panel},
        status_bar::StatusBar,
        text::TextView,
    },
};

impl QTheme {
    /// A selectable Markdown view. Keep the ID stable when updating the source.
    pub fn markdown(self, id: impl Into<ElementId>, source: impl Into<SharedString>) -> TextView {
        TextView::markdown(id, source)
            .selectable(true)
            .text_color(self.text())
            .text_size(dp(14))
            .line_height(dp(23))
            .inline_code_style(
                StyleRefinement::default()
                    .bg(self.role("primary-bg"))
                    .text_color(self.role("primary-text")),
            )
            .blockquote_style(
                StyleRefinement::default()
                    .border_color(self.role("primary-border"))
                    .text_color(self.subtle()),
            )
    }

    /// Configure the document language, wrapping and history on the editor state.
    pub fn editor(self, state: &Entity<EditorState>, label: impl Into<SharedString>) -> Editor {
        let gutter = GutterStyle::default()
            .with_line_number_color(self.subtle())
            .with_active_line_number_color(self.primary())
            .with_gap(dp(12));
        Editor::new(state)
            .aria_label(label)
            .gutter_style(gutter)
            .bg(self.surface())
            .text_color(self.text())
            .text_size(dp(13))
            .border_color(self.border())
            .rounded(dp(6))
    }

    /// Provide a bounded height for the virtualized viewer. Layout mode, file
    /// contents and selections are owned by the caller's `DiffState`.
    pub fn diff(self, state: &Entity<DiffState>) -> Diff {
        Diff::new(state)
            .soft_wrap(true)
            .line_number(true)
            .bg(self.surface())
            .text_color(self.text())
            .border_color(self.border())
    }

    /// The value may be supplied lazily via `Clipboard::value_fn`.
    pub fn clipboard(self, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Clipboard {
        let label = label.into();
        let style = self.source().primary_button(Size::Small, State::Idle);
        Clipboard::new(id)
            .accessibility_label(label.clone())
            .tooltip(label)
            .with_size(dp(style.height))
    }

    pub fn status_bar(self) -> StatusBar {
        StatusBar::new()
            .w_full()
            .px(dp(12))
            .py(dp(6))
            .bg(self.role("bg-layout"))
            .text_color(self.subtle())
            .text_size(dp(12))
            .border_color(self.border())
    }

    /// Add to a horizontal or vertical resizable group. Constrain panel
    /// extents with the native `size_range` builder.
    pub fn resizable_panel(self) -> ResizablePanel {
        resizable_panel()
            .overflow_hidden()
            .bg(self.surface())
            .text_color(self.text())
    }
}
