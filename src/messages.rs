use crate::{QTheme, theme::dp};
use gpui_kit::{
    App, ElementId, Entity, IntoElement, ParentElement, SharedString, Styled, Window,
    component::{
        attachment::{Attachment, AttachmentContent, AttachmentDescription, AttachmentTitle},
        badge::Badge,
        bubble::{Bubble, BubbleVariant},
        kbd::Kbd,
        marker::{Marker, MarkerContent, MarkerVariant},
        message::{Message, MessageAlignment, MessageContent, MessageHeader},
        message_scroller::{MessageScroller, MessageScrollerState},
        toolbar::Toolbar,
    },
};

impl QTheme {
    /// A counter to place on a child such as an icon or avatar.
    pub fn counter(self, count: usize) -> Badge {
        Badge::new().count(count).max(99).color(self.primary())
    }

    pub fn keycap(self, label: impl Into<SharedString>) -> Kbd {
        Kbd::label(label).outline().text_color(self.subtle())
    }

    /// Use `content` for Qoder buttons or `child` for Kit's sizable controls.
    pub fn action_bar(self, id: impl Into<ElementId>) -> Toolbar {
        Toolbar::new(id).gap(dp(8)).text_color(self.text())
    }

    pub fn marker(self, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Marker {
        Marker::new()
            .id(id)
            .with_variant(MarkerVariant::Separator)
            .content(MarkerContent::new().text(label).text_color(self.subtle()))
    }

    pub fn attachment(
        self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        detail: impl Into<SharedString>,
    ) -> Attachment {
        Attachment::new()
            .id(id)
            .border_color(self.border())
            .content(
                AttachmentContent::new()
                    .title(AttachmentTitle::new(name).text_color(self.text()))
                    .description(AttachmentDescription::new(detail).text_color(self.subtle())),
            )
    }

    pub fn bubble(self, alignment: MessageAlignment) -> Bubble {
        let variant = match alignment {
            MessageAlignment::Start => BubbleVariant::Secondary,
            MessageAlignment::End => BubbleVariant::Tinted,
        };
        Bubble::new()
            .alignment(alignment)
            .with_variant(variant)
            .text_color(self.text())
    }

    /// Use the same alignment for the sender, content and bubble in RTL layouts.
    pub fn message(
        self,
        id: impl Into<ElementId>,
        sender: impl Into<SharedString>,
        alignment: MessageAlignment,
        content: impl IntoElement,
    ) -> Message {
        let sender = sender.into();
        Message::new()
            .id(id)
            .alignment(alignment)
            .avatar(self.avatar(sender.clone()))
            .header(MessageHeader::new().child(sender).text_color(self.subtle()))
            .content(MessageContent::new().bubble(self.bubble(alignment).child(content)))
    }

    /// Update the state's item count whenever the underlying model changes.
    pub fn message_scroller<E: IntoElement>(
        self,
        id: impl Into<ElementId>,
        state: &Entity<MessageScrollerState>,
        render: impl FnMut(usize, &mut Window, &mut App) -> E + 'static,
    ) -> MessageScroller {
        MessageScroller::new(id, state.clone(), render)
            .with_bottom_fade(self.surface())
            .with_jump_button_label("回到最新消息")
    }
}
