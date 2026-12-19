use crate::{QTheme, Size, Variant, icon, metrics, theme::dp};
use gpui_kit::{
    AnyElement, App, Bounds, Context, CursorStyle, DispatchPhase, Div, ElementId, Entity,
    EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Role, SharedString, TestSupportExt, Window, base::Button,
    canvas, component::tooltip::Tooltip, div, fill, point, prelude::*, px, size,
};
use std::{cell::Cell, rc::Rc};

/// Logical-width window size class for cross-device adaptive layouts.
///
/// Drive structure from window size rather than platform or device checks so
/// desktop split-screen, tablets, and mobile viewports share one layout system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SizeClass {
    /// Narrow phone or floating companion width (`< 600px`).
    /// Uses a single-column layout and a bottom floating capsule dock.
    Compact,
    /// Tablet or compact desktop window (`600px..940px`).
    /// Keeps the left floating capsule dock and collapses the secondary sidebar.
    Medium,
    /// Standard desktop workspace (`>= 940px`).
    /// Displays the left floating dock, optional secondary sidebar, and framed panel.
    Expanded,
}

impl SizeClass {
    /// Width threshold below which the layout enters [`SizeClass::Compact`].
    pub const COMPACT_MAX: f32 = 600.;
    /// Width threshold at or above which the layout enters [`SizeClass::Expanded`].
    pub const EXPANDED_MIN: f32 = 940.;

    /// Classify an arbitrary logical width into a [`SizeClass`].
    pub fn from_width(width: Pixels) -> Self {
        if width < px(Self::COMPACT_MAX) {
            Self::Compact
        } else if width < px(Self::EXPANDED_MIN) {
            Self::Medium
        } else {
            Self::Expanded
        }
    }

    /// Read the active window's viewport width and return its [`SizeClass`].
    pub fn of(window: &Window) -> Self {
        Self::from_width(window.viewport_size().width)
    }

    pub const fn is_compact(self) -> bool {
        matches!(self, Self::Compact)
    }

    pub const fn is_medium(self) -> bool {
        matches!(self, Self::Medium)
    }

    pub const fn is_expanded(self) -> bool {
        matches!(self, Self::Expanded)
    }

    /// Preferred floating dock axis for this size class.
    pub const fn dock_orientation(self) -> DockOrientation {
        match self {
            Self::Compact => DockOrientation::Horizontal,
            Self::Medium | Self::Expanded => DockOrientation::Vertical,
        }
    }

    /// Recommended horizontal page padding in logical pixels.
    pub fn content_padding_x(self) -> Pixels {
        match self {
            Self::Compact => px(14.),
            Self::Medium => px(22.),
            Self::Expanded => px(36.),
        }
    }

    /// Choose a responsive column count across Expanded, Medium, and Compact widths.
    pub const fn columns(self, expanded: u16, medium: u16, compact: u16) -> u16 {
        match self {
            Self::Expanded => expanded,
            Self::Medium => medium,
            Self::Compact => compact,
        }
    }
}

/// Orientation of Qoder's signature floating capsule dock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DockOrientation {
    /// Desktop and tablet left-edge vertical floating capsule rail.
    Vertical,
    /// Phone and compact-width bottom horizontal floating capsule bar.
    Horizontal,
}

impl DockOrientation {
    pub const fn is_horizontal(self) -> bool {
        matches!(self, Self::Horizontal)
    }

    pub const fn is_vertical(self) -> bool {
        matches!(self, Self::Vertical)
    }
}

/// Independent dock surface appearance matching Qoder 0.6.11's dock settings.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DockAppearance {
    /// Follow the active window theme (`forest-light` / `forest-dark`, etc.).
    #[default]
    FollowTheme,
    /// Force a light floating capsule even on a dark canvas.
    Light,
    /// Force a dark floating capsule even on a light canvas.
    Dark,
}

/// Change notification emitted by [`DockState`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockEvent {
    Changed,
}

#[derive(Debug, Clone, Copy)]
enum DockDrag {
    Resize {
        start_x: f32,
        start_width: f32,
        moved: bool,
    },
    Move {
        start_x: f32,
        start_y: f32,
        start_position: f32,
        moved: bool,
    },
}

/// Persistent state for Qoder 0.6.11's split/joinable, resizable, vertically
/// movable, auto-hideable floating Dock.
///
/// Create once in your view (`cx.new(DockState::new)`) and pass to
/// [`QTheme::split_dock`] on desktop/tablet widths while reusing its
/// [`DockAppearance`] and navigation items on compact mobile bottom bars.
pub struct DockState {
    joined: bool,
    width: f32,
    position: f32,
    auto_hide: bool,
    auto_hide_expanded: bool,
    appearance: DockAppearance,
    guide_hidden: bool,
    handle_focus: FocusHandle,
    rail_height: Rc<Cell<f32>>,
    capsule_height: Rc<Cell<f32>>,
    drag: Option<DockDrag>,
}

impl EventEmitter<DockEvent> for DockState {}

impl Focusable for DockState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.handle_focus.clone()
    }
}

impl DockState {
    /// Qoder 0.6.11 default Dock width (`w-9` = 36px: 28px slots + 4px padding × 2).
    pub const MIN_WIDTH: f32 = 36.;
    /// Qoder 0.6.11 maximum Dock width (48px, 1.333× scale).
    pub const MAX_WIDTH: f32 = 48.;
    /// Keyboard step when adjusting Dock width with Left/Right arrow keys.
    pub const WIDTH_STEP: f32 = 2.;
    /// Horizontal pointer threshold in px distinguishing grip click (split) from drag (resize).
    pub const RESIZE_THRESHOLD: f32 = 2.;
    /// Euclidean pointer threshold in px distinguishing avatar click (menu) from drag (move).
    pub const MOVE_THRESHOLD: f32 = 4.;

    /// Create a new Dock state matching Qoder 0.6.11 defaults:
    /// split (`joined = false`), `36px` wide, centered join position (`0.5`).
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            joined: false,
            width: Self::MIN_WIDTH,
            position: 0.5,
            auto_hide: false,
            auto_hide_expanded: false,
            appearance: DockAppearance::FollowTheme,
            guide_hidden: false,
            handle_focus: cx.focus_handle(),
            rail_height: Rc::new(Cell::new(0.)),
            capsule_height: Rc::new(Cell::new(0.)),
            drag: None,
        }
    }

    pub fn with_joined(mut self, joined: bool) -> Self {
        self.joined = joined;
        self
    }

    pub fn with_width(mut self, width: f32) -> Self {
        self.width = Self::clamp_width(width);
        self
    }

    pub fn with_position(mut self, position: f32) -> Self {
        self.position = Self::clamp_position(position);
        self
    }

    pub fn with_appearance(mut self, appearance: DockAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn with_auto_hide(mut self, auto_hide: bool) -> Self {
        self.auto_hide = auto_hide;
        self
    }

    pub fn clamp_width(width: f32) -> f32 {
        if width.is_finite() {
            width.clamp(Self::MIN_WIDTH, Self::MAX_WIDTH)
        } else {
            Self::MIN_WIDTH
        }
    }

    pub fn clamp_position(position: f32) -> f32 {
        if position.is_finite() {
            position.clamp(0., 1.)
        } else {
            0.5
        }
    }

    pub fn is_joined(&self) -> bool {
        self.joined
    }

    pub fn width(&self) -> f32 {
        self.width
    }

    /// Proportional zoom factor (`1.0..=1.333`) derived from `width / 36.0`.
    pub fn scale(&self) -> f32 {
        self.width / Self::MIN_WIDTH
    }

    /// Vertical alignment fraction (`0.0` top .. `1.0` bottom) when joined.
    pub fn position(&self) -> f32 {
        self.position
    }

    pub fn is_auto_hide(&self) -> bool {
        self.auto_hide
    }

    pub fn is_auto_hide_expanded(&self) -> bool {
        self.auto_hide_expanded
    }

    pub fn appearance(&self) -> DockAppearance {
        self.appearance
    }

    pub fn is_guide_hidden(&self) -> bool {
        self.guide_hidden
    }

    pub fn is_resizing(&self) -> bool {
        matches!(self.drag, Some(DockDrag::Resize { .. }))
    }

    pub fn is_moving(&self) -> bool {
        matches!(self.drag, Some(DockDrag::Move { .. }))
    }

    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    pub fn set_joined(&mut self, joined: bool, cx: &mut Context<Self>) {
        if self.joined != joined {
            self.joined = joined;
            self.drag = None;
            cx.emit(DockEvent::Changed);
            cx.notify();
        }
    }

    pub fn toggle_joined(&mut self, cx: &mut Context<Self>) {
        self.set_joined(!self.joined, cx);
    }

    pub fn set_width(&mut self, width: f32, cx: &mut Context<Self>) {
        let clamped = Self::clamp_width(width);
        if (self.width - clamped).abs() > f32::EPSILON {
            self.width = clamped;
            cx.emit(DockEvent::Changed);
            cx.notify();
        }
    }

    pub fn step_width(&mut self, delta: f32, cx: &mut Context<Self>) {
        self.set_width(self.width + delta, cx);
    }

    pub fn reset_width(&mut self, cx: &mut Context<Self>) {
        self.set_width(Self::MIN_WIDTH, cx);
    }

    pub fn set_position(&mut self, position: f32, cx: &mut Context<Self>) {
        let clamped = Self::clamp_position(position);
        if (self.position - clamped).abs() > f32::EPSILON {
            self.position = clamped;
            cx.emit(DockEvent::Changed);
            cx.notify();
        }
    }

    pub fn set_appearance(&mut self, appearance: DockAppearance, cx: &mut Context<Self>) {
        if self.appearance != appearance {
            self.appearance = appearance;
            cx.emit(DockEvent::Changed);
            cx.notify();
        }
    }

    pub fn set_auto_hide(&mut self, auto_hide: bool, cx: &mut Context<Self>) {
        if self.auto_hide != auto_hide {
            self.auto_hide = auto_hide;
            self.auto_hide_expanded = false;
            self.drag = None;
            cx.emit(DockEvent::Changed);
            cx.notify();
        }
    }

    pub fn set_auto_hide_expanded(&mut self, expanded: bool, cx: &mut Context<Self>) {
        if self.auto_hide_expanded != expanded {
            self.auto_hide_expanded = expanded;
            cx.emit(DockEvent::Changed);
            cx.notify();
        }
    }

    pub fn hide_guide(&mut self, cx: &mut Context<Self>) {
        if !self.guide_hidden {
            self.guide_hidden = true;
            cx.emit(DockEvent::Changed);
            cx.notify();
        }
    }

    pub fn show_guide(&mut self, cx: &mut Context<Self>) {
        if self.guide_hidden {
            self.guide_hidden = false;
            cx.emit(DockEvent::Changed);
            cx.notify();
        }
    }

    fn begin_resize(&mut self, start_x: f32, cx: &mut Context<Self>) {
        self.drag = Some(DockDrag::Resize {
            start_x,
            start_width: self.width,
            moved: false,
        });
        cx.notify();
    }

    fn update_resize(&mut self, current_x: f32, cx: &mut Context<Self>) {
        let Some(DockDrag::Resize {
            start_x,
            start_width,
            moved,
        }) = &mut self.drag
        else {
            return;
        };
        let dx = current_x - *start_x;
        if !*moved && dx.abs() < Self::RESIZE_THRESHOLD {
            return;
        }
        *moved = true;
        let next = Self::clamp_width(*start_width + dx);
        if (self.width - next).abs() > 0.05 {
            self.width = next;
            cx.emit(DockEvent::Changed);
            cx.notify();
        }
    }

    fn finish_resize(&mut self, current_x: f32, cx: &mut Context<Self>) {
        let Some(DockDrag::Resize {
            start_x,
            start_width,
            moved,
        }) = self.drag.take()
        else {
            return;
        };
        let dx = current_x - start_x;
        if !moved && dx.abs() < Self::RESIZE_THRESHOLD {
            // Short click on the horizontal grip bar splits the joined dock.
            self.joined = false;
            cx.emit(DockEvent::Changed);
            cx.notify();
        } else {
            self.width = Self::clamp_width(start_width + dx);
            cx.emit(DockEvent::Changed);
            cx.notify();
        }
    }

    fn begin_move(&mut self, start_x: f32, start_y: f32, cx: &mut Context<Self>) {
        if !self.joined {
            return;
        }
        self.drag = Some(DockDrag::Move {
            start_x,
            start_y,
            start_position: self.position,
            moved: false,
        });
        cx.notify();
    }

    fn update_move(&mut self, current_x: f32, current_y: f32, cx: &mut Context<Self>) {
        let Some(DockDrag::Move {
            start_x,
            start_y,
            start_position,
            moved,
        }) = &mut self.drag
        else {
            return;
        };
        let dx = current_x - *start_x;
        let dy = current_y - *start_y;
        if !*moved && dx.hypot(dy) < Self::MOVE_THRESHOLD {
            return;
        }
        *moved = true;
        let travel = (self.rail_height.get() - self.capsule_height.get()).max(1.);
        let next = Self::clamp_position(*start_position + dy / travel);
        if (self.position - next).abs() > 0.001 {
            self.position = next;
            cx.emit(DockEvent::Changed);
            cx.notify();
        }
    }

    /// Returns `true` if the gesture was a short click (`< 4px`) so the avatar
    /// should open its menu, or `false` if the user dragged to move the Dock.
    fn finish_move(&mut self, current_x: f32, current_y: f32, cx: &mut Context<Self>) -> bool {
        let Some(DockDrag::Move {
            start_x,
            start_y,
            start_position,
            moved,
        }) = self.drag.take()
        else {
            return false;
        };
        let dx = current_x - start_x;
        let dy = current_y - start_y;
        if !moved && dx.hypot(dy) < Self::MOVE_THRESHOLD {
            cx.notify();
            return true;
        }
        let travel = (self.rail_height.get() - self.capsule_height.get()).max(1.);
        self.position = Self::clamp_position(start_position + dy / travel);
        cx.emit(DockEvent::Changed);
        cx.notify();
        false
    }

    #[cfg(test)]
    fn cancel_drag(&mut self, cx: &mut Context<Self>) {
        match self.drag.take() {
            Some(DockDrag::Resize { start_width, .. }) => {
                self.width = start_width;
                cx.emit(DockEvent::Changed);
                cx.notify();
            }
            Some(DockDrag::Move { start_position, .. }) => {
                self.position = start_position;
                cx.emit(DockEvent::Changed);
                cx.notify();
            }
            None => {}
        }
    }
}

impl QTheme {
    /// Resolve the palette used to paint the Dock according to [`DockAppearance`].
    pub fn dock_palette(self, appearance: DockAppearance) -> Self {
        match appearance {
            DockAppearance::FollowTheme => self,
            DockAppearance::Light => {
                if self.is_dark() {
                    self.toggled()
                } else {
                    self
                }
            }
            DockAppearance::Dark => {
                if self.is_dark() {
                    self
                } else {
                    self.toggled()
                }
            }
        }
    }

    /// Qoder's signature floating capsule dock container.
    ///
    /// Uses `bg-spotlight`, hairline `border-tertiary`, and subtle elevation so
    /// the vertical desktop rail and the horizontal mobile bottom bar share the
    /// exact same visual identity.
    pub fn floating_dock(self, orientation: DockOrientation) -> Div {
        let shadow = match orientation {
            DockOrientation::Vertical => self.shadows("shadow-border"),
            DockOrientation::Horizontal => self.shadows("shadow-raised"),
        };
        let mut capsule = div()
            .flex()
            .items_center()
            .flex_shrink_0()
            .bg(self.role("bg-spotlight"))
            .text_color(self.text())
            .border_1()
            .border_color(self.border());
        if let Some(layers) = shadow {
            capsule = capsule.shadow(layers);
        }
        match orientation {
            DockOrientation::Vertical => capsule.flex_col().gap(px(4.)).p(px(4.)).rounded(px(16.)),
            DockOrientation::Horizontal => capsule
                .flex_row()
                .justify_around()
                .w_full()
                .max_w(px(420.))
                .gap(px(4.))
                .px(px(6.))
                .py(px(5.))
                .rounded(px(22.)),
        }
    }

    /// Signature high-contrast inverted action button inside a floating dock
    /// (for example, quick create / compose).
    ///
    /// Matches Qoder's first dock slot (`text` fill, `bg-spotlight` foreground)
    /// and scales to a 44px touch target in horizontal mobile mode.
    pub fn dock_action(
        self,
        id: impl Into<ElementId>,
        glyph: &str,
        label: impl Into<SharedString>,
        orientation: DockOrientation,
    ) -> Button {
        match orientation {
            DockOrientation::Vertical => self.scaled_dock_action(id, glyph, label, 1.),
            DockOrientation::Horizontal => {
                let label = label.into();
                let bg = self.text();
                let ink = self.role("bg-spotlight");
                let hover = bg.opacity(0.86);
                let active = bg.opacity(0.76);
                self.button(id, Variant::Primary, Size::Medium)
                    .size(px(44.))
                    .px_0()
                    .rounded(px(16.))
                    .bg(bg)
                    .text_color(ink)
                    .hover(move |s| s.bg(hover))
                    .active(move |s| s.bg(active))
                    .accessibility_label(label.clone())
                    .tooltip(move |window, cx| Tooltip::new(label.clone()).build(window, cx))
                    .child(icon(glyph).size(px(18.)))
            }
        }
    }

    /// Inverted action button scaled to a resizable vertical Dock (`scale = width / 36.0`).
    pub fn scaled_dock_action(
        self,
        id: impl Into<ElementId>,
        glyph: &str,
        label: impl Into<SharedString>,
        scale: f32,
    ) -> Button {
        let label = label.into();
        let bg = self.text();
        let ink = self.role("bg-spotlight");
        let hover = bg.opacity(0.86);
        let active = bg.opacity(0.76);
        self.button(id, Variant::Primary, Size::Medium)
            .size(px((28. * scale).round()))
            .px_0()
            .rounded(px((12. * scale).round()))
            .bg(bg)
            .text_color(ink)
            .hover(move |s| s.bg(hover))
            .active(move |s| s.bg(active))
            .accessibility_label(label.clone())
            .tooltip(move |window, cx| Tooltip::new(label.clone()).build(window, cx))
            .child(icon(glyph).size(px((16. * scale).round())))
    }

    /// A destination item for [`QTheme::floating_dock`].
    ///
    /// Renders a compact icon button with tooltip in [`DockOrientation::Vertical`]
    /// mode, and a touch-friendly (`>= 44px`) icon-plus-caption tab pill in
    /// [`DockOrientation::Horizontal`] mobile mode.
    pub fn dock_item(
        self,
        id: impl Into<ElementId>,
        glyph: &str,
        label: impl Into<SharedString>,
        active: bool,
        orientation: DockOrientation,
    ) -> Button {
        match orientation {
            DockOrientation::Vertical => self.scaled_dock_item(id, glyph, label, active, 1.),
            DockOrientation::Horizontal => {
                let label = label.into();
                let active_bg = self.role("sidebar-active");
                self.button(id, Variant::Ghost, Size::Medium)
                    .accessibility_label(label.clone())
                    .selected(active)
                    .text_color(if active { self.text() } else { self.subtle() })
                    .when(active, |b| b.bg(active_bg))
                    .flex_1()
                    .min_w(px(48.))
                    .h(px(46.))
                    .px(px(6.))
                    .py(px(4.))
                    .gap(px(2.))
                    .flex_col()
                    .justify_center()
                    .rounded(px(16.))
                    .child(
                        icon(glyph)
                            .size(px(18.))
                            .when(active, |el| el.text_color(self.primary())),
                    )
                    .child(
                        div()
                            .text_size(px(10.))
                            .line_height(px(12.))
                            .truncate()
                            .child(label),
                    )
            }
        }
    }

    /// Destination icon button scaled to a resizable vertical Dock (`scale = width / 36.0`).
    pub fn scaled_dock_item(
        self,
        id: impl Into<ElementId>,
        glyph: &str,
        label: impl Into<SharedString>,
        active: bool,
        scale: f32,
    ) -> Button {
        let label = label.into();
        let active_bg = self.role("sidebar-active");
        self.button(id, Variant::Ghost, Size::Medium)
            .accessibility_label(label.clone())
            .selected(active)
            .text_color(if active { self.text() } else { self.subtle() })
            .when(active, |b| b.bg(active_bg))
            .size(px((28. * scale).round()))
            .px_0()
            .rounded(px((11. * scale).round()))
            .tooltip(move |window, cx| Tooltip::new(label.clone()).build(window, cx))
            .child(
                icon(glyph)
                    .size(px((16. * scale).round()))
                    .when(active, |el| el.text_color(self.primary())),
            )
    }

    /// Hairline separator between groups inside a [`QTheme::floating_dock`].
    pub fn dock_divider(self, orientation: DockOrientation) -> Div {
        match orientation {
            DockOrientation::Vertical => div()
                .w(px(20.))
                .h(px(1.))
                .my(px(2.))
                .flex_shrink_0()
                .bg(self.border()),
            DockOrientation::Horizontal => div()
                .w(px(1.))
                .h(px(22.))
                .mx(px(2.))
                .flex_shrink_0()
                .bg(self.border()),
        }
    }

    /// Interactive avatar trigger for the bottom slot of [`SplitDock`].
    ///
    /// - When the Dock is **joined**: pressing and dragging vertically (`>= 4px`)
    ///   slides the entire Dock along the left rail (`0.0..=1.0`); a short click
    ///   (`< 4px`) invokes `on_click`.
    /// - When the Dock is **split**: behaves as a regular click button.
    pub fn dock_avatar(
        self,
        state: &Entity<DockState>,
        id: impl Into<ElementId>,
        initials: impl Into<SharedString>,
        label: impl Into<SharedString>,
        cx: &App,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        let snap = state.read(cx);
        let scale = snap.scale();
        let joined = snap.is_joined();
        let moving = snap.is_moving();
        let dock_ui = self.dock_palette(snap.appearance());
        let label = label.into();
        let tooltip_text: SharedString = if joined {
            format!("{label} · 按住上下拖动移动 Dock").into()
        } else {
            label.clone()
        };
        let side = px((28. * scale).round());
        let inner = px((22. * scale).round());
        let on_click = Rc::new(on_click);
        let drag_state = state.clone();
        let click_for_split = on_click.clone();
        div()
            .id(id)
            .role(Role::Button)
            .aria_label(label)
            .test_support()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .size(side)
            .rounded(px((11. * scale).round()))
            .cursor(if !joined {
                CursorStyle::PointingHand
            } else if moving {
                CursorStyle::ClosedHand
            } else {
                CursorStyle::OpenHand
            })
            .hover(move |s| s.bg(dock_ui.role("sidebar-hover")))
            .tooltip(move |window, cx| Tooltip::new(tooltip_text.clone()).build(window, cx))
            .when(joined, move |el| {
                let st = drag_state.clone();
                el.on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, _, cx| {
                    let x = f32::from(event.position.x);
                    let y = f32::from(event.position.y);
                    st.update(cx, |s, cx| s.begin_move(x, y, cx));
                })
            })
            .when(!joined, move |el| {
                let cb = click_for_split.clone();
                el.on_click(move |_, window, cx| cb(window, cx))
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(inner)
                    .rounded(px((7. * scale).round()))
                    .bg(dock_ui.role("primary-bg"))
                    .text_color(dock_ui.role("primary-text"))
                    .text_size(px((11. * scale).round()))
                    .child(initials.into()),
            )
    }

    /// Build Qoder 0.6.11's full-featured Split/Joined/Resizable/Movable Dock rail.
    ///
    /// Supply upper navigation elements via [`SplitDock::navigation`] and lower
    /// account/usage/avatar elements via [`SplitDock::account`].
    pub fn split_dock(self, id: impl Into<ElementId>, state: &Entity<DockState>) -> SplitDock {
        SplitDock {
            theme: self,
            id: id.into(),
            state: state.clone(),
            navigation: Vec::new(),
            account: Vec::new(),
            dot_count: 0,
            active_dot: None,
            on_avatar_click: None,
        }
    }

    /// Adaptive Qoder application frame that shares one floating dock across
    /// desktop, tablet, and phone widths.
    ///
    /// - [`SizeClass::Expanded`]: left floating dock + optional sidebar + framed panel.
    /// - [`SizeClass::Medium`]: left floating dock + framed panel (sidebar omitted).
    /// - [`SizeClass::Compact`]: full-width content surface + bottom floating capsule bar.
    pub fn adaptive_shell(
        self,
        size_class: SizeClass,
        dock: impl IntoElement,
        sidebar: Option<AnyElement>,
        content: impl IntoElement,
    ) -> Div {
        match size_class {
            SizeClass::Compact => div()
                .flex()
                .flex_col()
                .size_full()
                .overflow_hidden()
                .text_color(self.text())
                .text_size(dp(metrics::FONT_LABEL))
                .line_height(px(20.))
                .bg(self.surface())
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .overflow_hidden()
                        .child(content),
                )
                .child(
                    div()
                        .flex()
                        .justify_center()
                        .flex_shrink_0()
                        .w_full()
                        .px(px(12.))
                        .pt(px(6.))
                        .pb(px(12.))
                        .bg(self.surface())
                        .child(dock),
                ),
            SizeClass::Medium | SizeClass::Expanded => {
                let mut shell = self
                    .shell()
                    .p(px(6.))
                    .gap(px(6.))
                    .child(div().flex().flex_col().h_full().flex_shrink_0().child(dock));
                if size_class.is_expanded()
                    && let Some(aside) = sidebar
                {
                    shell = shell.child(aside);
                }
                shell.child(content)
            }
        }
    }
}

type AvatarClickHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Interactive Qoder 0.6.11 vertical Split Dock rail.
///
/// Supports:
/// - **Split / Merge**: short click on the horizontal grip bar (or `Enter`/`Space`)
///   splits navigation to the top and account/usage to the bottom; clicking the
///   connector's merge button rejoins them.
/// - **Resize (`36px..=48px`)**: horizontal drag on the grip bar (`>= 2px`), or
///   `ArrowLeft`/`ArrowRight`/`Home`/`End` when focused.
/// - **Move (`0.0..=1.0`)**: vertical drag on the avatar (`>= 4px`) when joined.
/// - **Auto-Hide**: collapses to a `12px` edge dot capsule when enabled.
#[derive(gpui_kit::IntoElement)]
pub struct SplitDock {
    theme: QTheme,
    id: ElementId,
    state: Entity<DockState>,
    navigation: Vec<AnyElement>,
    account: Vec<AnyElement>,
    dot_count: usize,
    active_dot: Option<usize>,
    on_avatar_click: Option<AvatarClickHandler>,
}

impl SplitDock {
    pub fn navigation(mut self, item: impl IntoElement) -> Self {
        self.navigation.push(item.into_any_element());
        self
    }

    pub fn navigation_children(mut self, items: impl IntoIterator<Item = AnyElement>) -> Self {
        self.navigation.extend(items);
        self
    }

    pub fn account(mut self, item: impl IntoElement) -> Self {
        self.account.push(item.into_any_element());
        self
    }

    pub fn account_children(mut self, items: impl IntoIterator<Item = AnyElement>) -> Self {
        self.account.extend(items);
        self
    }

    /// Supply destination dot metadata for the `auto_hide` collapsed pill.
    pub fn dots(mut self, count: usize, active: Option<usize>) -> Self {
        self.dot_count = count;
        self.active_dot = active;
        self
    }

    /// Callback triggered when the avatar in joined mode receives a short click (`< 4px`).
    pub fn on_avatar_click(mut self, cb: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_avatar_click = Some(Rc::new(cb));
        self
    }

    fn capsule_shell(dock_ui: QTheme, scale: f32, width: f32) -> Div {
        let mut cap = div()
            .flex()
            .flex_col()
            .items_center()
            .flex_shrink_0()
            .w(px(width.round()))
            .p(px((4. * scale).round()))
            .gap(px((4. * scale).round()))
            .rounded(px((16. * scale).round()))
            .bg(dock_ui.role("bg-spotlight"))
            .text_color(dock_ui.text())
            .border_1()
            .border_color(dock_ui.border());
        if let Some(layers) = dock_ui.shadows("shadow-border") {
            cap = cap.shadow(layers);
        }
        cap
    }
}

impl RenderOnce for SplitDock {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let snap = self.state.read(cx);
        let joined = snap.is_joined();
        let width = snap.width();
        let scale = snap.scale();
        let position = snap.position();
        let auto_hide = snap.is_auto_hide();
        let expanded = snap.is_auto_hide_expanded();
        let resizing = snap.is_resizing();
        let appearance = snap.appearance();
        let handle_focus = snap.handle_focus.clone();
        let rail_height_cell = snap.rail_height.clone();
        let capsule_height_cell = snap.capsule_height.clone();
        let dock_ui = self.theme.dock_palette(appearance);

        // Auto-hide collapsed state: 12px-wide vertical dot capsule.
        if auto_hide && !expanded {
            let dot_total = self.dot_count.max(3);
            let st = self.state.clone();
            let mut pill = div()
                .id("dock-peek")
                .role(Role::Button)
                .aria_label("展开侧边导航坞")
                .test_support()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .w(px(12.))
                .py(px(7.))
                .gap(px(4.))
                .rounded_full()
                .cursor(CursorStyle::PointingHand)
                .bg(dock_ui.role("bg-spotlight"))
                .border_1()
                .border_color(dock_ui.border())
                .tooltip(|w, cx| Tooltip::new("展开侧边导航坞").build(w, cx))
                .on_click(move |_, _, cx| {
                    st.update(cx, |s, cx| s.set_auto_hide_expanded(true, cx));
                })
                .children((0..dot_total).map(|i| {
                    let is_active = self.active_dot == Some(i);
                    div().size(px(4.)).rounded_full().bg(if is_active {
                        dock_ui.primary()
                    } else {
                        dock_ui.subtle().opacity(0.45)
                    })
                }));
            if let Some(layers) = dock_ui.shadows("shadow-border") {
                pill = pill.shadow(layers);
            }
            return div()
                .id(self.id)
                .h_full()
                .flex()
                .flex_col()
                .justify_center()
                .items_center()
                .flex_shrink_0()
                .child(pill);
        }

        // Window-level drag tracker + rail height observer.
        let state_for_move = self.state.clone();
        let state_for_up = self.state.clone();
        let avatar_cb = self.on_avatar_click.clone();
        let rail_tracker = canvas(
            move |bounds: Bounds<Pixels>, _, _| {
                rail_height_cell.set(f32::from(bounds.size.height));
            },
            move |_, _, window, _| {
                let st_move = state_for_move.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                    if phase != DispatchPhase::Bubble {
                        return;
                    }
                    let drag = st_move.read(cx).drag;
                    match drag {
                        Some(DockDrag::Resize { .. }) => {
                            let x = f32::from(event.position.x);
                            st_move.update(cx, |s, cx| s.update_resize(x, cx));
                        }
                        Some(DockDrag::Move { .. }) => {
                            let x = f32::from(event.position.x);
                            let y = f32::from(event.position.y);
                            st_move.update(cx, |s, cx| s.update_move(x, y, cx));
                        }
                        None => {}
                    }
                });
                let st_up = state_for_up.clone();
                let cb = avatar_cb.clone();
                window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                    if phase != DispatchPhase::Bubble || event.button != MouseButton::Left {
                        return;
                    }
                    let drag = st_up.read(cx).drag;
                    match drag {
                        Some(DockDrag::Resize { .. }) => {
                            let x = f32::from(event.position.x);
                            st_up.update(cx, |s, cx| s.finish_resize(x, cx));
                        }
                        Some(DockDrag::Move { .. }) => {
                            let x = f32::from(event.position.x);
                            let y = f32::from(event.position.y);
                            let was_click = st_up.update(cx, |s, cx| s.finish_move(x, y, cx));
                            if was_click && let Some(cb) = &cb {
                                cb(window, cx);
                            }
                        }
                        None => {}
                    }
                });
            },
        )
        .absolute()
        .inset_0()
        .size_full();

        let mut rail = div()
            .id(self.id)
            .relative()
            .flex()
            .flex_col()
            .items_center()
            .h_full()
            .w(px(width.round()))
            .flex_shrink_0()
            .child(rail_tracker);

        if joined {
            let grip_state = self.state.clone();
            let key_state = self.state.clone();
            let bar_color = dock_ui.text().opacity(if resizing { 0.65 } else { 0.24 });
            let bar_hover = dock_ui.text().opacity(0.60);
            let grip_handle = div()
                .id("dock-handle")
                .role(Role::Slider)
                .aria_label("左右拖动调整 Dock 大小，点按拆分")
                .test_support()
                .track_focus(&handle_focus)
                .w_full()
                .h(px((12. * scale).round()))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .cursor(CursorStyle::ResizeLeftRight)
                .tooltip(|w, cx| Tooltip::new("左右拖动调整 Dock 大小，点按拆分").build(w, cx))
                .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, w, cx| {
                    let x = f32::from(event.position.x);
                    grip_state.update(cx, |s, cx| {
                        s.handle_focus.focus(w, cx);
                        s.begin_resize(x, cx);
                    });
                })
                .on_key_down(move |event: &KeyDownEvent, _, cx| {
                    match event.keystroke.key.as_str() {
                        "enter" | "space" => {
                            key_state.update(cx, |s, cx| s.set_joined(false, cx));
                            cx.stop_propagation();
                        }
                        "right" => {
                            key_state.update(cx, |s, cx| s.step_width(DockState::WIDTH_STEP, cx));
                            cx.stop_propagation();
                        }
                        "left" => {
                            key_state.update(cx, |s, cx| s.step_width(-DockState::WIDTH_STEP, cx));
                            cx.stop_propagation();
                        }
                        "home" => {
                            key_state.update(cx, |s, cx| s.set_width(DockState::MIN_WIDTH, cx));
                            cx.stop_propagation();
                        }
                        "end" => {
                            key_state.update(cx, |s, cx| s.set_width(DockState::MAX_WIDTH, cx));
                            cx.stop_propagation();
                        }
                        _ => {}
                    }
                })
                .child(
                    div()
                        .w(px((20. * scale).round()))
                        .h(px(2.))
                        .rounded_full()
                        .bg(bar_color)
                        .hover(move |s| s.bg(bar_hover)),
                );

            let capsule_measurer = canvas(
                move |bounds: Bounds<Pixels>, _, _| {
                    capsule_height_cell.set(f32::from(bounds.size.height));
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0()
            .size_full();

            let mut capsule = Self::capsule_shell(dock_ui, scale, width)
                .id("dock-joined-capsule")
                .relative()
                .child(capsule_measurer)
                .children(self.navigation)
                .child(grip_handle)
                .children(self.account);

            if auto_hide {
                let st_collapse = self.state.clone();
                capsule = capsule.child(
                    dock_ui
                        .scaled_dock_item("dock-collapse", "minus", "收起为圆点", false, scale)
                        .on_click(move |_, _, cx| {
                            st_collapse.update(cx, |s, cx| s.set_auto_hide_expanded(false, cx));
                        }),
                );
            }

            rail = rail
                .child(div().flex_grow(position).min_h_0())
                .child(capsule)
                .child(div().flex_grow(1. - position).min_h_0());
        } else {
            // Split mode (Qoder 0.6.11 default): Navigation top, dashed connector + Merge button middle, Account bottom.
            let nav_capsule = Self::capsule_shell(dock_ui, scale, width)
                .id("dock-nav-capsule")
                .children(self.navigation);

            let dash_color = dock_ui.border();
            let dashed_line = canvas(
                |_, _, _| {},
                move |bounds: Bounds<Pixels>, _, window, _| {
                    let x = bounds.origin.x + bounds.size.width * 0.5 - px(0.5);
                    let top = f32::from(bounds.origin.y) + 6.;
                    let bottom = f32::from(bounds.origin.y + bounds.size.height) - 6.;
                    let mid = (top + bottom) * 0.5;
                    let mut y = top;
                    while y + 3. <= bottom {
                        // Leave clean breathing space around the centered Merge button.
                        if (y + 1.5 - mid).abs() > 16. {
                            window.paint_quad(fill(
                                Bounds::new(point(x, px(y)), size(px(1.), px(3.))),
                                dash_color,
                            ));
                        }
                        y += 10.;
                    }
                },
            )
            .absolute()
            .inset_0()
            .size_full();

            let st_merge = self.state.clone();
            let merge_btn = dock_ui
                .button("dock-merge", Variant::Outline, Size::Small)
                .size(px((24. * scale).round()))
                .px_0()
                .rounded_full()
                .bg(dock_ui.role("bg-container"))
                .border_color(dock_ui.border())
                .text_color(dock_ui.subtle())
                .accessibility_label("合并 Dock")
                .tooltip(|w, cx| Tooltip::new("合并 Dock").build(w, cx))
                .child(icon("link").size(px((12. * scale).round())))
                .on_click(move |_, w, cx| {
                    st_merge.update(cx, |s, cx| {
                        s.set_joined(true, cx);
                        s.handle_focus.focus(w, cx);
                    });
                });

            let connector = div()
                .relative()
                .flex_1()
                .min_h(px(32.))
                .w_full()
                .flex()
                .items_center()
                .justify_center()
                .child(dashed_line)
                .child(merge_btn);

            let mut account_capsule = Self::capsule_shell(dock_ui, scale, width)
                .id("dock-account-capsule")
                .children(self.account);

            if auto_hide {
                let st_collapse = self.state.clone();
                account_capsule = account_capsule.child(
                    dock_ui
                        .scaled_dock_item("dock-collapse", "minus", "收起为圆点", false, scale)
                        .on_click(move |_, _, cx| {
                            st_collapse.update(cx, |s, cx| s.set_auto_hide_expanded(false, cx));
                        }),
                );
            }

            rail = rail
                .child(nav_capsule)
                .child(connector)
                .child(account_capsule);
        }

        rail
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{AppContext, TestAppContext};

    #[gpui_kit::test]
    fn dock_state_split_resize_move_and_cancel_follow_qoder_thresholds(cx: &mut TestAppContext) {
        let state = cx.new(DockState::new);
        state.update(cx, |s, cx| {
            assert!(!s.is_joined());
            assert_eq!(s.width(), 36.);
            assert_eq!(s.position(), 0.5);

            // Merge and test short click (< 2px) on grip bar splits the dock.
            s.set_joined(true, cx);
            assert!(s.is_joined());
            s.begin_resize(20., cx);
            s.update_resize(21., cx);
            s.finish_resize(21., cx);
            assert!(!s.is_joined());

            // Merge and drag horizontally (>= 2px) resizes within 36..=48px.
            s.set_joined(true, cx);
            s.begin_resize(20., cx);
            s.update_resize(28., cx);
            assert_eq!(s.width(), 44.);
            s.finish_resize(40., cx);
            assert_eq!(s.width(), 48.);
            assert!(s.is_joined());

            // Cancel restores original width.
            s.begin_resize(20., cx);
            s.update_resize(12., cx);
            assert_eq!(s.width(), 40.);
            s.cancel_drag(cx);
            assert_eq!(s.width(), 48.);

            // Avatar short click (< 4px) returns true; drag (>= 4px) moves position.
            s.rail_height.set(600.);
            s.capsule_height.set(200.);
            s.begin_move(10., 300., cx);
            assert!(s.finish_move(11., 302., cx));
            assert_eq!(s.position(), 0.5);

            s.begin_move(10., 300., cx);
            s.update_move(10., 400., cx);
            assert!((s.position() - 0.75).abs() < 0.01);
            assert!(!s.finish_move(10., 500., cx));
            assert_eq!(s.position(), 1.0);
        });
    }
}
