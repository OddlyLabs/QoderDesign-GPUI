use crate::{QTheme, Size, Variant, icon, theme::dp};
use gpui_kit::{
    App, ElementId, IntoElement, Role, SharedString, Styled, Window,
    component::{
        Sizable,
        accordion::Accordion,
        avatar::{Avatar, AvatarGroup},
        breadcrumb::Breadcrumb,
        collapsible::Collapsible,
        description_list::DescriptionList,
        group_box::GroupBox,
        label::Label,
        link::Link,
        separator::Separator,
        stepper::Stepper,
        tab::TabBar,
    },
    div,
    prelude::*,
    px,
};
use std::rc::Rc;

impl QTheme {
    /// Controlled tabs. Use `on_click` to store the selected index in the view.
    pub fn tabs(self, id: impl Into<ElementId>, selected: usize) -> TabBar {
        TabBar::new(id)
            .underline()
            .selected_index(selected)
            .text_color(self.subtle())
            .text_size(dp(14))
    }

    pub fn breadcrumb(self, id: impl Into<ElementId>) -> Breadcrumb {
        Breadcrumb::new()
            .id(id)
            .text_color(self.subtle())
            .text_size(dp(13))
    }

    /// Controlled steps. The selected index and the callback index are zero based.
    pub fn stepper(self, id: impl Into<ElementId>, selected: usize) -> Stepper {
        Stepper::new(id)
            .selected_index(selected)
            .text_color(self.text())
            .text_size(dp(14))
    }

    /// Set each item's open state in the view and update it in `on_toggle_click`.
    pub fn accordion(self, id: impl Into<ElementId>) -> Accordion {
        Accordion::new(id)
            .bordered(true)
            .border_color(self.border())
            .text_color(self.text())
    }

    pub fn collapsible(self, id: impl Into<ElementId>, open: bool) -> Collapsible {
        Collapsible::new()
            .motion_id(id)
            .open(open)
            .text_color(self.text())
    }

    pub fn group_box(self, id: impl Into<ElementId>, title: impl IntoElement) -> GroupBox {
        GroupBox::new()
            .id(id)
            .title(title)
            .text_color(self.text())
            .text_size(dp(14))
    }

    pub fn separator(self) -> Separator {
        Separator::horizontal().color(self.border())
    }

    pub fn label(self, text: impl Into<SharedString>) -> Label {
        Label::new(text).text_color(self.text()).text_size(dp(14))
    }

    /// Set an `href` or route within the application in `on_click`.
    pub fn link(self, id: impl Into<ElementId>, text: impl Into<SharedString>) -> Link {
        use gpui_kit::ParentElement;
        Link::new(id).text_color(self.primary()).child(text.into())
    }

    pub fn avatar(self, name: impl Into<SharedString>) -> Avatar {
        Avatar::new()
            .name(name)
            .with_size(dp(32))
            .bg(self.role("fill-secondary"))
            .text_color(self.text())
    }

    pub fn avatar_group(self, limit: usize) -> AvatarGroup {
        AvatarGroup::new().limit(limit.max(1)).with_size(dp(32))
    }

    pub fn description_list(self, columns: usize) -> DescriptionList {
        DescriptionList::horizontal()
            .columns(columns.max(1))
            .label_width(dp(86))
            .bordered(true)
    }

    /// Qoder 0.6.11 segmented control (`SlidingTabs` `variant="segmented"`):
    /// `fill-tertiary` track with `2px` inset and elevated `content` active pill.
    pub fn segmented(self, id: impl Into<SharedString>, selected: usize) -> SegmentedControl {
        SegmentedControl {
            theme: self,
            id: id.into(),
            selected,
            size: SegmentedSize::Medium,
            fill: false,
            items: Vec::new(),
            on_change: None,
        }
    }
}

/// Height preset matching Qoder 0.6.11's `SlidingTabsList` (`sm: 24px`, `md: 28px`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SegmentedSize {
    Small,
    #[default]
    Medium,
}

struct SegmentItem {
    glyph: Option<&'static str>,
    label: SharedString,
    disabled: bool,
}

type SegmentChange = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// Controlled segmented tab switcher modeled on Qoder 0.6.11's `SlidingTabs`.
#[derive(gpui_kit::IntoElement)]
pub struct SegmentedControl {
    theme: QTheme,
    id: SharedString,
    selected: usize,
    size: SegmentedSize,
    fill: bool,
    items: Vec<SegmentItem>,
    on_change: Option<SegmentChange>,
}

impl SegmentedControl {
    pub fn size(mut self, size: SegmentedSize) -> Self {
        self.size = size;
        self
    }

    /// Stretch segments evenly to fill the container width.
    pub fn fill(mut self, fill: bool) -> Self {
        self.fill = fill;
        self
    }

    pub fn item(mut self, label: impl Into<SharedString>) -> Self {
        self.items.push(SegmentItem {
            glyph: None,
            label: label.into(),
            disabled: false,
        });
        self
    }

    pub fn item_with_icon(mut self, glyph: &'static str, label: impl Into<SharedString>) -> Self {
        self.items.push(SegmentItem {
            glyph: Some(glyph),
            label: label.into(),
            disabled: false,
        });
        self
    }

    pub fn disabled_item(mut self, label: impl Into<SharedString>) -> Self {
        self.items.push(SegmentItem {
            glyph: None,
            label: label.into(),
            disabled: true,
        });
        self
    }

    pub fn items<I, S>(mut self, labels: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        for label in labels {
            self = self.item(label);
        }
        self
    }

    pub fn on_change(mut self, cb: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(cb));
        self
    }
}

impl RenderOnce for SegmentedControl {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let ui = self.theme;
        let (height, pad_x, text_size) = match self.size {
            SegmentedSize::Small => (px(24.), px(8.), px(12.)),
            SegmentedSize::Medium => (px(28.), px(12.), px(12.)),
        };
        let active_shadow = ui.shadows("shadow-border");
        let on_change = self.on_change;
        let base_id = self.id.clone();

        div()
            .id(self.id)
            .role(Role::TabList)
            .flex()
            .flex_row()
            .items_center()
            .when(self.fill, |el| el.w_full())
            .gap(px(2.))
            .p(px(2.))
            .rounded(px(10.))
            .bg(ui.role("fill-tertiary"))
            .children(self.items.into_iter().enumerate().map(|(ix, item)| {
                let active = ix == self.selected;
                let cb = on_change.clone();
                let seg_id: ElementId = (base_id.clone(), ix).into();
                let mut btn = ui
                    .button(seg_id, Variant::Ghost, Size::Small)
                    .h(height)
                    .px(pad_x)
                    .rounded(px(8.))
                    .text_size(text_size)
                    .accessibility_label(item.label.clone())
                    .selected(active)
                    .disabled(item.disabled)
                    .when(self.fill, |b| b.flex_1().min_w_0())
                    .text_color(if active {
                        ui.text()
                    } else {
                        ui.role("text-tertiary")
                    })
                    .when(active, |b| {
                        let b = b.bg(ui.surface()).hover(move |s| s.bg(ui.surface()));
                        if let Some(layers) = active_shadow.clone() {
                            b.shadow(layers)
                        } else {
                            b
                        }
                    })
                    .when(!active && !item.disabled, |b| {
                        b.hover(move |s| s.text_color(ui.subtle()).bg(ui.role("sidebar-hover")))
                    })
                    .when_some(item.glyph, |b, glyph| b.child(icon(glyph).size(px(14.))))
                    .child(div().truncate().child(item.label));
                if let Some(cb) = cb
                    && !item.disabled
                {
                    btn = btn.on_click(move |_, w, cx| cb(&ix, w, cx));
                }
                btn
            }))
    }
}
