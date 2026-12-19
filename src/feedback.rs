use crate::{QTheme, Size, State, Tone, theme::dp};
use gpui_kit::{
    ElementId, SharedString, Styled,
    component::{
        alert::Alert,
        button::Button,
        hover_card::HoverCard,
        live_region::LiveRegion,
        notification::{Notification, NotificationDelivery},
        popover::Popover,
        sheet::Sheet,
        shimmer::ShimmerText,
        skeleton::Skeleton,
        spinner::Spinner,
        tag::Tag,
        tooltip::Tooltip,
    },
};

impl QTheme {
    /// Inline status with the Kit's alert semantics and optional close callback.
    pub fn alert(
        self,
        id: impl Into<ElementId>,
        text: impl Into<SharedString>,
        tone: Tone,
    ) -> Alert {
        let text = text.into();
        let alert = match tone {
            Tone::Neutral | Tone::Accent => Alert::new(id, text),
            Tone::Success => Alert::success(id, text),
            Tone::Warning => Alert::warning(id, text),
            Tone::Danger => Alert::error(id, text),
            Tone::Info => Alert::info(id, text),
        };
        let (background, foreground) = self.tone(tone);
        alert
            .bg(background)
            .text_color(foreground)
            .border_color(foreground.opacity(0.28))
    }

    /// In-app notification for `WindowExt::push_notification`. Delivery can be
    /// changed on the returned builder by applications using OS notifications.
    pub fn notification(self, text: impl Into<SharedString>, tone: Tone) -> Notification {
        let notice = match tone {
            Tone::Neutral | Tone::Accent => Notification::new().message(text),
            Tone::Success => Notification::success(text),
            Tone::Warning => Notification::warning(text),
            Tone::Danger => Notification::error(text),
            Tone::Info => Notification::info(text),
        };
        notice
            .delivery(NotificationDelivery::InApp)
            .border_color(self.tone(tone).1.opacity(0.32))
    }

    /// A tag that accepts arbitrary children, including icons.
    pub fn tag(self, tone: Tone) -> Tag {
        let (background, foreground) = self.tone(tone);
        Tag::custom(background, foreground, foreground.opacity(0.25)).rounded(dp(6))
    }

    /// Polite announcement. Keep the ID stable as the status changes.
    pub fn live_region(
        self,
        id: impl Into<ElementId>,
        text: impl Into<SharedString>,
    ) -> LiveRegion {
        LiveRegion::new(id, text).text_color(self.subtle())
    }

    pub fn spinner(self) -> Spinner {
        Spinner::new().color(self.primary())
    }

    pub fn skeleton(self) -> Skeleton {
        Skeleton::new()
            .rounded(dp(5))
            .h(dp(12))
            .bg(self.role("fill-secondary"))
    }

    pub fn shimmer(self, id: impl Into<ElementId>, text: impl Into<SharedString>) -> ShimmerText {
        ShimmerText::new(text)
            .id(id)
            .text_color(self.subtle())
            .highlight_color(self.primary())
    }

    pub fn tooltip(self, text: impl Into<SharedString>) -> Tooltip {
        Tooltip::new(text.into())
            .text_color(self.text())
            .border_color(self.border())
            .py(dp(5))
    }

    pub fn popover(self, id: impl Into<ElementId>) -> Popover {
        Popover::new(id)
            .offset(dp(6))
            .bg(self.role("bg-elevated"))
            .text_color(self.text())
            .border_color(self.border())
            .p(dp(14))
    }

    pub fn hover_card(self, id: impl Into<ElementId>) -> HoverCard {
        HoverCard::new(id)
            .bg(self.role("bg-elevated"))
            .text_color(self.text())
            .border_color(self.border())
            .p(dp(14))
    }

    /// Kit button for `component::menu::DropdownMenu` and its native focus handling.
    pub fn menu_button(self, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
        let style = self.source().primary_button(Size::Medium, State::Idle);
        Button::new(id)
            .label(label)
            .dropdown_caret(true)
            .h(dp(style.height))
            .px(dp(style.padding_x))
            .text_size(dp(style.font_size))
            .border_color(self.border())
            .text_color(self.text())
    }

    /// Style the sheet supplied to a `WindowExt::open_sheet` render callback.
    pub fn sheet(self, sheet: Sheet) -> Sheet {
        sheet
            .bg(self.surface())
            .text_color(self.text())
            .border_color(self.border())
    }
}
