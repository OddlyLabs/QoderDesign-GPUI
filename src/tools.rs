use crate::{QTheme, theme::dp};
use gpui_kit::{
    ElementId, Entity, ParentElement, SharedString, Styled,
    component::{
        command::{Command, CommandState},
        empty::{Empty, EmptyDescription, EmptyHeader, EmptyTitle},
        questionnaire::{Questionnaire, QuestionnaireState},
        setting::{Settings, SettingsState},
        speech::{SpeechButton, SpeechState, SpeechWaveform},
    },
};

impl QTheme {
    /// Use the original index returned by `on_confirm` to resolve filtered actions.
    pub fn command(
        self,
        state: &Entity<CommandState>,
        placeholder: impl Into<SharedString>,
    ) -> Command {
        let placeholder = placeholder.into();
        Command::new(state)
            .searchable(true)
            .highlight_matches(true)
            .aria_label(placeholder.clone())
            .placeholder(placeholder)
            .bordered(true)
            .rounded(dp(8))
            .text_color(self.text())
            .border_color(self.border())
    }

    /// A native empty state. Add actions in an `EmptyContent` slot.
    pub fn empty_state(
        self,
        title: impl Into<SharedString>,
        detail: impl Into<SharedString>,
    ) -> Empty {
        Empty::new().header(
            EmptyHeader::new()
                .title(
                    EmptyTitle::new()
                        .text_color(self.text())
                        .child(title.into()),
                )
                .description(
                    EmptyDescription::new()
                        .text_color(self.subtle())
                        .child(detail.into()),
                ),
        )
    }

    pub fn settings(self, id: impl Into<ElementId>, state: &Entity<SettingsState>) -> Settings {
        Settings::new(id)
            .state(state)
            .searchable(true)
            .sidebar_width(dp(170))
            .sidebar_size_range(dp(140)..dp(260))
    }

    pub fn questionnaire(self, state: &Entity<QuestionnaireState>) -> Questionnaire {
        Questionnaire::new(state)
            .w_full()
            .gap(dp(14))
            .text_color(self.text())
    }

    /// The host provides the recognizer and audio input on `SpeechState`.
    /// The button stays hidden when recognition is unavailable.
    pub fn speech_button(self, state: &Entity<SpeechState>) -> SpeechButton {
        SpeechButton::new(state)
            .show_when_unsupported(false)
            .text_color(self.primary())
    }

    pub fn speech_waveform(self, state: &Entity<SpeechState>) -> SpeechWaveform {
        SpeechWaveform::new(state)
            .text_color(self.primary())
            .h(dp(24))
    }
}
