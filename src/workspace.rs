use crate::{QTheme, QThemeExt, icon, row, theme::dp};
use gpui_kit::{
    AnyElement, App, AppContext, Context, Div, ElementId, Entity, EventEmitter, FocusHandle,
    Focusable, IntoElement, Render, SharedString, Styled, Window,
    component::{
        carousel::{Carousel, CarouselState},
        dock::{
            BasePanel, BasePanelView, DockArea, DockSkin, Panel, PanelEvent, TitleStyle,
            panel_handle,
        },
        grid_layout::{GridLayout, GridLayoutState, grid_layout},
        scroll::{Scrollable, ScrollableElement},
        sidebar::{Sidebar, SidebarItem},
    },
    prelude::*,
    px,
};
use std::{rc::Rc, sync::Arc};

impl QTheme {
    /// The item type determines the sidebar's content, for example
    /// `SidebarMenu` or `SidebarGroup<SidebarMenu>`.
    pub fn sidebar<E: SidebarItem + 'static>(
        self,
        id: impl Into<ElementId>,
        collapsed: bool,
    ) -> Sidebar<E> {
        Sidebar::new(id)
            .collapsed(collapsed)
            .bg(self.opaque_shell())
            .text_color(self.text())
            .border_color(self.border())
    }

    /// A focusable carousel with the native arrow, Home and End bindings.
    pub fn carousel(
        self,
        id: impl Into<ElementId>,
        state: &Entity<CarouselState>,
        label: impl Into<SharedString>,
    ) -> Carousel {
        Carousel::new(id, state)
            .accessibility_label(label)
            .text_color(self.text())
            .rounded(dp(8))
    }

    /// A responsive editing surface. The state owns column counts and item positions.
    pub fn grid_layout(
        self,
        id: impl Into<ElementId>,
        state: &Entity<GridLayoutState>,
        cx: &App,
    ) -> GridLayout {
        grid_layout(id, state, cx)
            .gap(dp(10))
            .text_color(self.text())
    }

    /// Attach a vertical scrollbar to the original container.
    pub fn scroll_y(self, id: impl Into<ElementId>, body: Div) -> Scrollable<Div> {
        body.text_color(self.text()).overflow_y_scrollbar().id(id)
    }

    /// Return from a dock panel's `title_style` callback.
    pub fn dock_title(self) -> TitleStyle {
        TitleStyle {
            background: self.role("bg-layout"),
            foreground: self.text(),
        }
    }

    /// Create an IDE-style multi-pane [`DockArea`] with GPUI Kit's [`DockSkin`] installed.
    ///
    /// Populate the center and edge docks with [`DockPanel`] or any custom [`Panel`].
    pub fn dock_area(
        self,
        id: impl Into<SharedString>,
        version: Option<usize>,
        window: &mut Window,
        cx: &mut App,
    ) -> (Entity<DockArea>, Rc<DockSkin>) {
        DockSkin::dock_area(id, version, window, cx)
    }
}

type PanelRenderFn = Rc<dyn Fn(QTheme, &mut Window, &mut Context<DockPanel>) -> AnyElement>;

/// Builder for a ready-to-dock Qoder [`DockPanel`] that implements [`BasePanel`],
/// [`Panel`], [`Focusable`], and [`EventEmitter<PanelEvent>`] without boilerplate.
pub struct DockPanelBuilder {
    name: &'static str,
    title: SharedString,
    tab_name: Option<SharedString>,
    glyph: Option<&'static str>,
    closable: bool,
    zoomable: bool,
}

impl DockPanelBuilder {
    pub fn tab_name(mut self, name: impl Into<SharedString>) -> Self {
        self.tab_name = Some(name.into());
        self
    }

    pub fn icon(mut self, glyph: &'static str) -> Self {
        self.glyph = Some(glyph);
        self
    }

    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    pub fn zoomable(mut self, zoomable: bool) -> Self {
        self.zoomable = zoomable;
        self
    }

    /// Instantiate the [`DockPanel`] entity.
    pub fn build(
        self,
        cx: &mut App,
        render: impl Fn(QTheme, &mut Window, &mut Context<DockPanel>) -> AnyElement + 'static,
    ) -> Entity<DockPanel> {
        let render: PanelRenderFn = Rc::new(render);
        cx.new(|cx| DockPanel {
            name: self.name,
            title: self.title,
            tab_name: self.tab_name,
            glyph: self.glyph,
            closable: self.closable,
            zoomable: self.zoomable,
            focus: cx.focus_handle(),
            render,
        })
    }

    /// Instantiate the [`DockPanel`] and immediately wrap it in a panel view handle ready
    /// for `DockLayout::tabs().panel_view(...)`.
    pub fn handle(
        self,
        cx: &mut App,
        render: impl Fn(QTheme, &mut Window, &mut Context<DockPanel>) -> AnyElement + 'static,
    ) -> Arc<dyn BasePanelView> {
        panel_handle(self.build(cx, render))
    }
}

/// Reusable Qoder-styled dockable panel for [`DockArea`].
///
/// Use [`DockPanel::new`] or [`DockPanel::builder`] to turn any render closure into a
/// draggable, splittable, focusable IDE pane.
pub struct DockPanel {
    name: &'static str,
    title: SharedString,
    tab_name: Option<SharedString>,
    glyph: Option<&'static str>,
    closable: bool,
    zoomable: bool,
    focus: FocusHandle,
    render: PanelRenderFn,
}

impl DockPanel {
    pub fn builder(name: &'static str, title: impl Into<SharedString>) -> DockPanelBuilder {
        DockPanelBuilder {
            name,
            title: title.into(),
            tab_name: None,
            glyph: None,
            closable: false,
            zoomable: true,
        }
    }

    /// Create a non-closable [`DockPanel`] entity with a single call.
    pub fn new(
        name: &'static str,
        title: impl Into<SharedString>,
        cx: &mut App,
        render: impl Fn(QTheme, &mut Window, &mut Context<DockPanel>) -> AnyElement + 'static,
    ) -> Entity<Self> {
        Self::builder(name, title).build(cx, render)
    }

    /// Create a [`DockPanel`] and wrap it as a panel view handle ready for `DockLayout`.
    pub fn handle(
        name: &'static str,
        title: impl Into<SharedString>,
        cx: &mut App,
        render: impl Fn(QTheme, &mut Window, &mut Context<DockPanel>) -> AnyElement + 'static,
    ) -> Arc<dyn BasePanelView> {
        Self::builder(name, title).handle(cx, render)
    }
}

impl BasePanel for DockPanel {
    fn panel_name(&self) -> &'static str {
        self.name
    }

    fn closable(&self, _: &App) -> bool {
        self.closable
    }

    fn zoomable(&self, _: &App) -> bool {
        self.zoomable
    }
}

impl Panel for DockPanel {
    fn tab_name(&self, _: &App) -> Option<SharedString> {
        Some(self.tab_name.clone().unwrap_or_else(|| self.title.clone()))
    }

    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        row()
            .gap(px(6.))
            .when_some(self.glyph, |el, glyph| el.child(icon(glyph).size(px(14.))))
            .child(self.title.clone())
    }

    fn title_style(&self, cx: &App) -> Option<TitleStyle> {
        Some(cx.qoder().dock_title())
    }
}

impl Focusable for DockPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl EventEmitter<PanelEvent> for DockPanel {}

impl Render for DockPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = cx.qoder();
        (self.render)(ui, window, cx)
    }
}
