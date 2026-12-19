use crate::{QTheme, Size, State, icon, theme::dp};
use gpui_kit::{
    ElementId, Entity, SharedString, Styled,
    component::{
        Sizable,
        calendar::{Calendar, CalendarState},
        color_picker::{ColorPicker, ColorPickerState, ColorSelect},
        combobox::{Combobox, ComboboxState},
        date_picker::{DatePicker, DatePickerState},
        form::{Field, Form},
        input::{InputState, NumberInput, OtpInput, OtpState},
        radio::{Radio, RadioGroup},
        rating::Rating,
        searchable_list::{SearchableListDelegate, SearchableListItem},
        time_field::{TimeField, TimeFieldState},
    },
};

impl QTheme {
    /// Vertical form with the same label size as the other Qoder fields.
    pub fn form(self) -> Form {
        Form::vertical().gap(dp(16)).text_color(self.text())
    }

    pub fn field(self, label: impl Into<SharedString>) -> Field {
        Field::new()
            .label(label.into())
            .text_color(self.text())
            .min_w_0()
    }

    /// Use within a radio group for arrow navigation and one tab stop.
    pub fn radio(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        checked: bool,
    ) -> Radio {
        let label = label.into();
        Radio::new(id)
            .label(label.clone())
            .accessibility_label(label)
            .checked(checked)
            .text_color(self.text())
    }

    /// Controlled, zero-based selection. Pass disabled radios as children to skip them.
    pub fn radio_group(self, id: impl Into<ElementId>, selected: Option<usize>) -> RadioGroup {
        RadioGroup::horizontal(id)
            .selected_index(selected)
            .gap(dp(16))
            .text_color(self.text())
    }

    /// Configure step, min, max and validation on the input state.
    pub fn number_input(
        self,
        state: &Entity<InputState>,
        label: impl Into<SharedString>,
    ) -> NumberInput {
        let style = self.source().input(Size::Medium, State::Idle);
        NumberInput::new(state)
            .accessibility_label(label)
            .h(dp(style.height))
            .rounded(dp(style.radius))
            .text_size(dp(style.font_size))
    }

    /// Grouped numeric input. Length and masking are properties of the state.
    pub fn otp_input(self, state: &Entity<OtpState>) -> OtpInput {
        let style = self.source().input(Size::Medium, State::Idle);
        OtpInput::new(state).groups(2).with_size(dp(style.height))
    }

    /// Searchable selection. Configure single or multiple selection on the state.
    pub fn combobox<D: SearchableListDelegate + 'static>(
        self,
        state: &Entity<ComboboxState<D>>,
        placeholder: impl Into<SharedString>,
    ) -> Combobox<D>
    where
        <D::Item as SearchableListItem>::Value: PartialEq + Clone,
    {
        let style = self.source().input(Size::Medium, State::Idle);
        Combobox::new(state)
            .placeholder(placeholder)
            .icon(icon("chevron-down"))
            .min_h(dp(style.height))
            .rounded(dp(style.radius))
            .text_size(dp(style.font_size))
    }

    pub fn rating(self, id: impl Into<ElementId>, value: usize) -> Rating {
        Rating::new(id).color(self.role("warning")).value(value)
    }

    fn swatches(self) -> Vec<gpui_kit::Hsla> {
        [
            "primary",
            "accent-teal",
            "info",
            "accent-purple",
            "error",
            "warning",
            "success",
            "text",
        ]
        .map(|role| self.role(role))
        .into()
    }

    pub fn color_picker(
        self,
        state: &Entity<ColorPickerState>,
        label: impl Into<SharedString>,
    ) -> ColorPicker {
        ColorPicker::new(state)
            .featured_colors(self.swatches())
            .accessibility_label(label)
    }

    pub fn color_select(
        self,
        state: &Entity<ColorPickerState>,
        label: impl Into<SharedString>,
    ) -> ColorSelect {
        let style = self.source().input(Size::Medium, State::Idle);
        ColorSelect::new(state)
            .featured_colors(self.swatches())
            .accessibility_label(label)
            .rounded(dp(style.radius))
            .h(dp(style.height))
    }

    /// Inline calendar. The same state owns month navigation and selection.
    pub fn calendar(self, state: &Entity<CalendarState>) -> Calendar {
        Calendar::new(state)
            .text_color(self.text())
            .bg(self.surface())
    }

    /// Works with both single and range states, including date-time mode.
    pub fn date_picker(
        self,
        state: &Entity<DatePickerState>,
        placeholder: impl Into<SharedString>,
    ) -> DatePicker {
        let style = self.source().input(Size::Medium, State::Idle);
        DatePicker::new(state)
            .placeholder(placeholder)
            .h(dp(style.height))
            .rounded(dp(style.radius))
            .text_size(dp(style.font_size))
    }

    pub fn time_field(self, state: &Entity<TimeFieldState>) -> TimeField {
        let style = self.source().input(Size::Medium, State::Idle);
        TimeField::new(state)
            .h(dp(style.height))
            .rounded(dp(style.radius))
            .text_size(dp(style.font_size))
    }
}
