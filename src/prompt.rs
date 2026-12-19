use crate::{QThemeExt, Size, Variant, column};
use gpui_kit::{
    App, AppContext, Focusable, Role, SharedString, TestSupportExt, Window,
    component::{
        WindowExt,
        dialog::{DialogAction, DialogClose, DialogFooter, DialogId},
        input::{InputEvent, InputState},
    },
    div,
    prelude::*,
    px,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

type Validator = Rc<dyn Fn(&str) -> Result<(), SharedString>>;

/// A single-field modal. Each opening owns a fresh editor, kept across renders.
///
/// ```no_run
/// use qoder_design_gpui::{TextPrompt, gpui::{App, Window}};
/// fn rename(window: &mut Window, cx: &mut App) {
///     TextPrompt::new("Rename", "File name")
///         .value("draft.md").select_all_on_open(true)
///         .actions("Cancel", "Rename")
///         .validate(|text| {
///             if text.trim().is_empty() { Err("Enter a name".into()) } else { Ok(()) }
///         })
///         .open(window, cx, |value, _, _| {
///             println!("{}", value.trim());
///             true
///         });
/// }
/// ```
pub struct TextPrompt {
    title: SharedString,
    label: SharedString,
    value: SharedString,
    cancel: SharedString,
    confirm: SharedString,
    select_all: bool,
    validate: Option<Validator>,
}

impl TextPrompt {
    pub fn new(title: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            label: label.into(),
            value: "".into(),
            cancel: "取消".into(),
            confirm: "保存".into(),
            select_all: false,
            validate: None,
        }
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    /// Select the initial text once so typing replaces it. Defaults to false.
    pub fn select_all_on_open(mut self, select: bool) -> Self {
        self.select_all = select;
        self
    }

    /// Check the unmodified text before submission. An error keeps focus in the
    /// field and appears below it until the user edits the text.
    pub fn validate(
        mut self,
        validate: impl Fn(&str) -> Result<(), SharedString> + 'static,
    ) -> Self {
        self.validate = Some(Rc::new(validate));
        self
    }

    pub fn actions(
        mut self,
        cancel: impl Into<SharedString>,
        confirm: impl Into<SharedString>,
    ) -> Self {
        self.cancel = cancel.into();
        self.confirm = confirm.into();
        self
    }

    /// The callback receives unmodified text. Return `true` to close the dialog.
    pub fn open(
        self,
        window: &mut Window,
        cx: &mut App,
        submit: impl Fn(&str, &mut Window, &mut App) -> bool + 'static,
    ) -> DialogId {
        let input = cx.new(|cx| {
            let mut state = InputState::new(window, cx)
                .placeholder(self.label.clone())
                .default_value(self.value);
            if self.select_all {
                state.select_all(window, cx);
            }
            state
        });
        let error = Rc::new(RefCell::new(None::<(SharedString, SharedString)>));
        if self.validate.is_some() {
            let error = error.clone();
            window
                .subscribe(&input, cx, move |input, event: &InputEvent, w, cx| {
                    // A change queued before submit may arrive after validation.
                    if matches!(event, InputEvent::Change)
                        && error
                            .borrow_mut()
                            .take_if(|(rejected, _)| input.read(cx).value() != *rejected)
                            .is_some()
                    {
                        w.refresh();
                    }
                })
                .detach();
        }
        let first = Cell::new(true);
        let submit = Rc::new(submit);
        window.open_dialog(cx, move |dialog, w, cx| {
            let ui = cx.qoder();
            if first.replace(false) {
                input.focus_handle(cx).focus(w, cx);
            }
            let input = input.clone();
            let submit = submit.clone();
            let validate = self.validate.clone();
            let error = error.clone();
            let message = error.borrow().as_ref().map(|(_, message)| message.clone());
            dialog
                .centered()
                .w(px(400.))
                .title(self.title.clone())
                .child(
                    column()
                        .gap(px(6.))
                        .child(
                            ui.input("prompt-input", &input, self.label.clone())
                                .size(Size::Large)
                                .invalid(message.is_some()),
                        )
                        .when_some(message, |field, message| {
                            field.child(
                                div()
                                    .id("prompt-error")
                                    .role(Role::Alert)
                                    .aria_label(message.clone())
                                    .test_support()
                                    .text_color(ui.role("error"))
                                    .text_size(px(12.))
                                    .child(message),
                            )
                        }),
                )
                .footer(
                    DialogFooter::new()
                        .child(
                            DialogClose::new().child(
                                ui.button("cancel", Variant::Ghost, Size::Medium)
                                    .accessibility_label(self.cancel.clone())
                                    .child(self.cancel.clone()),
                            ),
                        )
                        .child(
                            DialogAction::new()
                                .child(ui.primary_button("confirm", self.confirm.clone())),
                        ),
                )
                .on_ok(move |_, window, cx| {
                    let value = input.read(cx).value();
                    if let Some(validate) = &validate
                        && let Err(message) = validate(&value)
                    {
                        error.replace(Some((value, message)));
                        window.refresh();
                    } else if submit(&value, window, cx) {
                        return true;
                    }
                    input.focus_handle(cx).focus(window, cx);
                    false
                })
        })
    }
}
