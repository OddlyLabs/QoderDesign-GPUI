use crate::{QTheme, QThemeExt, Size, State, icon, theme::dp};
use gpui_kit::{
    Anchor, App, Context, ElementId, Entity, InteractiveElement, IntoElement, ParentElement,
    SharedString, Styled, Window,
    component::{
        Side,
        button::{Button, ButtonVariants},
        menu::{AppMenuBar, ContextMenu, ContextMenuExt, DropdownMenu, PopupMenu, PopupMenuItem},
        tooltip::Tooltip,
    },
    px,
};

impl QTheme {
    /// Apply Qoder 0.6.11 menu geometry (`min-w: 144px`, `max-w: 288px`, `max-h: 360px`,
    /// right-aligned checkmarks) to a [`PopupMenu`].
    pub fn popup_menu(self, menu: PopupMenu) -> PopupMenu {
        menu.min_w(px(144.))
            .max_w(px(288.))
            .max_h(px(360.))
            .check_side(Side::Right)
    }

    /// Standard Qoder menu item.
    pub fn menu_item(self, label: impl Into<SharedString>) -> PopupMenuItem {
        PopupMenuItem::new(label)
    }

    /// Qoder menu item with a `14px` Tabler icon (matching Qoder 0.6.11 `[&_svg]:h-3.5`).
    pub fn menu_item_icon(self, glyph: &str, label: impl Into<SharedString>) -> PopupMenuItem {
        PopupMenuItem::new(label).icon(icon(glyph).size(px(14.)))
    }

    /// Destructive menu item tinted with Qoder's error palette (`data-variant="destructive"`).
    pub fn menu_danger(self, label: impl Into<SharedString>) -> PopupMenuItem {
        PopupMenuItem::new(label).danger()
    }

    /// Destructive menu item with a `14px` Tabler icon.
    pub fn menu_danger_icon(self, glyph: &str, label: impl Into<SharedString>) -> PopupMenuItem {
        PopupMenuItem::new(label)
            .icon(icon(glyph).size(px(14.)))
            .danger()
    }

    /// Non-interactive group heading inside a [`PopupMenu`].
    pub fn menu_label(self, label: impl Into<SharedString>) -> PopupMenuItem {
        PopupMenuItem::label(label)
    }

    /// Hairline separator between menu groups.
    pub fn menu_separator(self) -> PopupMenuItem {
        PopupMenuItem::separator()
    }

    /// Qoder-styled dropdown trigger button paired with a Qoder-styled [`PopupMenu`].
    pub fn dropdown_button(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        build: impl Fn(QTheme, PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
    ) -> impl IntoElement {
        self.dropdown_button_with_anchor(id, label, Anchor::TopLeft, build)
    }

    /// Qoder-styled dropdown trigger button anchored to a specific corner.
    pub fn dropdown_button_with_anchor(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        anchor: impl Into<Anchor>,
        build: impl Fn(QTheme, PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
    ) -> impl IntoElement {
        self.menu_button(id, label)
            .dropdown_menu_with_anchor(anchor, move |menu, w, cx| {
                let ui = cx.qoder();
                build(ui, ui.popup_menu(menu), w, cx)
            })
    }

    /// Ghost icon-only dropdown button (for example `dots` overflow or account menu triggers).
    pub fn icon_dropdown(
        self,
        id: impl Into<ElementId>,
        glyph: &str,
        label: impl Into<SharedString>,
        build: impl Fn(QTheme, PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
    ) -> impl IntoElement {
        let label = label.into();
        let style = self.source().primary_button(Size::Medium, State::Idle);
        Button::new(id)
            .ghost()
            .icon(icon(glyph).size(px(16.)))
            .accessibility_label(label.clone())
            .tooltip(label)
            .w(dp(style.height))
            .h(dp(style.height))
            .px_0()
            .rounded(dp(crate::metrics::RADII_LG))
            .text_color(self.text())
            .dropdown_menu(move |menu, w, cx| {
                let ui = cx.qoder();
                build(ui, ui.popup_menu(menu), w, cx)
            })
    }

    /// Create the Windows / Linux desktop application menu bar from menus installed on `App`.
    pub fn app_menu_bar(self, cx: &mut App) -> Entity<AppMenuBar> {
        AppMenuBar::new(cx)
    }

    /// Tooltip displaying an action label paired with a shortcut hint, modeled on
    /// Qoder 0.6.11's `ShortcutTooltipContent`.
    pub fn shortcut_tooltip(
        self,
        label: impl Into<SharedString>,
        shortcut: impl Into<SharedString>,
    ) -> Tooltip {
        self.tooltip(label).key_binding(Some(self.keycap(shortcut)))
    }
}

/// Attach a Qoder 0.6.11 styled right-click (`Shift+F10` keyboard-accessible) context menu
/// to any interactive element.
pub trait QContextMenuExt: InteractiveElement + ParentElement + Styled + Sized {
    /// Bind a right-click and `Shift+F10` context menu whose [`PopupMenu`] is automatically
    /// configured with [`QTheme::popup_menu`].
    #[track_caller]
    fn qoder_context_menu(
        self,
        build: impl Fn(QTheme, PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
    ) -> ContextMenu<Self> {
        self.context_menu(move |menu, w, cx| {
            let ui = cx.qoder();
            build(ui, ui.popup_menu(menu), w, cx)
        })
    }
}

impl<E: InteractiveElement + ParentElement + Styled + Sized> QContextMenuExt for E {}
