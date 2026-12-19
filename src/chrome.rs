use crate::{QTheme, QThemeExt, Size, Variant, icon, metrics, row, theme::dp};
use gpui_kit::{
    AnyElement, App, Bounds, ClickEvent, ElementId, IntoElement, Pixels, SharedString, Window,
    WindowBounds, WindowOptions,
    component::{TitleBar, WindowBorder, window_border, window_corner_radii},
    div,
    prelude::*,
    px, size,
};
use std::rc::Rc;

/// Build [`WindowOptions`] for a Qoder-styled frameless desktop window with a custom
/// [`TitleBar`].
///
/// Uses [`TitleBar::window_options`] so macOS traffic lights, Windows/Linux native window
/// buttons, titlebar dragging, and double-click maximize all work seamlessly. Defaults
/// `window_min_size` to `360×540` so compact layouts can also be resized interactively.
pub fn window_options(window_size: gpui_kit::Size<Pixels>, cx: &App) -> WindowOptions {
    let bounds = Bounds::centered(None, window_size, cx);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(360.), px(540.))),
        ..TitleBar::window_options()
    }
}

impl QTheme {
    /// Qoder 0.6.11 frameless desktop title bar (`40px` height matching `h-10` /
    /// [`metrics::TITLEBAR_HEIGHT`]), using the opaque shell background and native
    /// Windows/Linux window controls or macOS traffic-light safe inset.
    pub fn title_bar(self) -> TitleBar {
        TitleBar::new()
            .h(dp(metrics::TITLEBAR_HEIGHT))
            .bg(self.opaque_shell())
            .text_color(self.text())
            .border_color(self.border())
            .text_size(dp(metrics::FONT_LABEL))
    }

    /// Wrap the root window content in [`WindowBorder`] with Qoder's rounded frame corners
    /// and Linux client-side decoration shadow / resize hit bands.
    pub fn window_frame(
        self,
        window: &Window,
        cx: &App,
        content: impl IntoElement,
    ) -> WindowBorder {
        let radii = window_corner_radii(window, cx);
        window_border().child(
            div()
                .flex()
                .flex_col()
                .size_full()
                .overflow_hidden()
                .bg(self.opaque_shell())
                .text_color(self.text())
                .rounded_tl(radii.top_left)
                .rounded_tr(radii.top_right)
                .rounded_bl(radii.bottom_left)
                .rounded_br(radii.bottom_right)
                .child(content),
        )
    }

    /// Desktop workbench title-bar control cluster modeled on Qoder 0.6.11's `LayoutChrome`
    /// (sidebar toggle + back / forward navigation buttons with optional shortcut tooltips
    /// and trailing menu/slot).
    pub fn workbench_controls(self, id: impl Into<ElementId>) -> WorkbenchControls {
        WorkbenchControls {
            theme: self,
            id: id.into(),
            show_sidebar_toggle: true,
            sidebar_open: true,
            sidebar_shortcut: None,
            on_toggle_sidebar: None,
            can_back: false,
            can_forward: false,
            back_shortcut: None,
            forward_shortcut: None,
            on_back: None,
            on_forward: None,
            trailing: None,
        }
    }
}

type ClickAction = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Qoder 0.6.11 `LayoutChrome` control cluster: sidebar collapse/expand button,
/// back/forward history buttons, and an optional trailing slot (such as an `AppMenuBar`
/// or workspace switcher).
#[derive(gpui_kit::IntoElement)]
pub struct WorkbenchControls {
    theme: QTheme,
    id: ElementId,
    show_sidebar_toggle: bool,
    sidebar_open: bool,
    sidebar_shortcut: Option<SharedString>,
    on_toggle_sidebar: Option<ClickAction>,
    can_back: bool,
    can_forward: bool,
    back_shortcut: Option<SharedString>,
    forward_shortcut: Option<SharedString>,
    on_back: Option<ClickAction>,
    on_forward: Option<ClickAction>,
    trailing: Option<AnyElement>,
}

impl WorkbenchControls {
    pub fn show_sidebar_toggle(mut self, show: bool) -> Self {
        self.show_sidebar_toggle = show;
        self
    }

    pub fn sidebar_open(mut self, open: bool) -> Self {
        self.sidebar_open = open;
        self
    }

    pub fn sidebar_shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.sidebar_shortcut = Some(shortcut.into());
        self
    }

    pub fn on_toggle_sidebar(
        mut self,
        cb: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle_sidebar = Some(Rc::new(cb));
        self
    }

    pub fn can_back(mut self, enabled: bool) -> Self {
        self.can_back = enabled;
        self
    }

    pub fn can_forward(mut self, enabled: bool) -> Self {
        self.can_forward = enabled;
        self
    }

    pub fn back_shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.back_shortcut = Some(shortcut.into());
        self
    }

    pub fn forward_shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.forward_shortcut = Some(shortcut.into());
        self
    }

    pub fn on_back(mut self, cb: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_back = Some(Rc::new(cb));
        self
    }

    pub fn on_forward(mut self, cb: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_forward = Some(Rc::new(cb));
        self
    }

    /// Optional trailing element (e.g. [`gpui_kit::component::menu::AppMenuBar`] or menu trigger).
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }

    fn nav_button(
        ui: QTheme,
        id: ElementId,
        glyph: &str,
        label: SharedString,
        shortcut: Option<SharedString>,
        disabled: bool,
        on_click: Option<ClickAction>,
    ) -> gpui_kit::base::Button {
        let tip_label = label.clone();
        ui.button(id, Variant::Ghost, Size::Small)
            .size(px(28.))
            .px_0()
            .rounded(dp(metrics::RADII_LG))
            .accessibility_label(label)
            .disabled(disabled)
            .tooltip(move |w, cx| {
                let ui = cx.qoder();
                match &shortcut {
                    Some(key) => ui
                        .shortcut_tooltip(tip_label.clone(), key.clone())
                        .build(w, cx),
                    None => ui.tooltip(tip_label.clone()).build(w, cx),
                }
            })
            .when_some(on_click, |btn, cb| {
                btn.on_click(move |ev, w, cx| cb(ev, w, cx))
            })
            .child(icon(glyph).size(px(15.)))
    }
}

impl RenderOnce for WorkbenchControls {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let ui = self.theme;
        let sidebar_glyph = if self.sidebar_open {
            "layout-sidebar-left-collapse"
        } else {
            "layout-sidebar-left-expand"
        };
        let sidebar_label: SharedString = if self.sidebar_open {
            "收起侧边栏".into()
        } else {
            "展开侧边栏".into()
        };
        let back_disabled = !self.can_back || self.on_back.is_none();
        let forward_disabled = !self.can_forward || self.on_forward.is_none();

        let toggle_id: ElementId = (self.id.clone(), "sidebar-toggle").into();
        let back_id: ElementId = (self.id.clone(), "back").into();
        let forward_id: ElementId = (self.id.clone(), "forward").into();

        row()
            .id(self.id)
            .gap(px(2.))
            .flex_shrink_0()
            .when(self.show_sidebar_toggle, |el| {
                el.child(Self::nav_button(
                    ui,
                    toggle_id,
                    sidebar_glyph,
                    sidebar_label,
                    self.sidebar_shortcut,
                    self.on_toggle_sidebar.is_none(),
                    self.on_toggle_sidebar,
                ))
            })
            .child(Self::nav_button(
                ui,
                back_id,
                "arrow-left",
                "后退".into(),
                self.back_shortcut,
                back_disabled,
                self.on_back,
            ))
            .child(Self::nav_button(
                ui,
                forward_id,
                "arrow-right",
                "前进".into(),
                self.forward_shortcut,
                forward_disabled,
                self.on_forward,
            ))
            .when_some(self.trailing, |el, extra| {
                el.child(div().ml(px(6.)).child(extra))
            })
    }
}
