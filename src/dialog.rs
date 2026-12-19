use crate::{QTheme, QThemeExt, Size, Tone, Variant, column, icon, row, theme::dp};
use gpui_kit::{
    AnyElement, App, FontWeight, IntoElement, Pixels, SharedString, Window,
    component::{
        WindowExt,
        dialog::{AlertDialog, Dialog, DialogAction, DialogClose, DialogFooter, DialogId},
    },
    div,
    prelude::*,
    px,
};
use std::rc::Rc;

/// Preset dialog widths matching Qoder 0.6.11 (`max-w-sm`, `max-w-lg`, `max-w-2xl`, `max-w-4xl`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DialogSize {
    /// `384px` (`max-w-sm`) — compact confirmations and single-step prompts.
    Small,
    /// `512px` (`max-w-lg`) — default forms and content dialogs.
    #[default]
    Default,
    /// `672px` (`max-w-2xl`) — rich forms, pickers, and structured editors.
    Large,
    /// `896px` (`max-w-4xl`) — wide previews, comparisons, and multi-column layouts.
    ExtraLarge,
}

impl DialogSize {
    /// Logical width in pixels.
    pub fn width(self) -> Pixels {
        match self {
            Self::Small => px(384.),
            Self::Default => px(512.),
            Self::Large => px(672.),
            Self::ExtraLarge => px(896.),
        }
    }
}

/// Visual framing variant matching Qoder 0.6.11's `ContentDialog`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContentDialogVariant {
    /// Standard Qoder content dialog: subtle secondary frame wrapping an elevated content surface.
    #[default]
    Standard,
    /// Compact Qoder content dialog: tighter header/footer padding for utility sheets and pickers.
    Compact,
}

impl QTheme {
    /// Apply Qoder 0.6.11 centering, width, surface, and hairline border styling to a [`Dialog`].
    pub fn dialog(self, dialog: Dialog, size: DialogSize) -> Dialog {
        dialog
            .centered()
            .w(size.width())
            .bg(self.surface())
            .text_color(self.text())
            .border_color(self.border())
            .rounded(dp(12))
    }

    /// Apply Qoder 0.6.11 width and surface styling to an [`AlertDialog`].
    pub fn alert_dialog(self, dialog: AlertDialog, size: DialogSize) -> AlertDialog {
        dialog
            .width(size.width())
            .bg(self.surface())
            .text_color(self.text())
            .border_color(self.border())
            .rounded(dp(12))
    }

    /// Qoder 0.6.11 dialog heading (`14px / 22px` medium title + optional muted description).
    pub fn dialog_header(
        self,
        title: impl Into<SharedString>,
        description: Option<SharedString>,
    ) -> gpui_kit::Div {
        column()
            .gap(px(4.))
            .child(
                div()
                    .text_size(px(14.))
                    .line_height(px(22.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(self.text())
                    .child(title.into()),
            )
            .when_some(description, |el, desc| {
                el.child(
                    div()
                        .text_size(px(12.))
                        .line_height(px(18.))
                        .text_color(self.role("text-tertiary"))
                        .child(desc),
                )
            })
    }

    /// Right-aligned Qoder 0.6.11 dialog action footer (`gap: 8px`).
    pub fn dialog_footer(self) -> DialogFooter {
        DialogFooter::new().gap(px(8.))
    }

    /// Qoder 0.6.11 inset content card used inside [`ContentDialog`] to separate body
    /// content from the outer dialog chrome.
    pub fn content_dialog_surface(
        self,
        variant: ContentDialogVariant,
        body: impl IntoElement,
    ) -> gpui_kit::Div {
        let (outer_bg, outer_pad, inner_px, inner_py) = match variant {
            ContentDialogVariant::Standard => {
                (self.role("fill-secondary"), px(10.), px(16.), px(14.))
            }
            ContentDialogVariant::Compact => (self.role("bg-elevated"), px(6.), px(14.), px(12.)),
        };
        div()
            .w_full()
            .p(outer_pad)
            .rounded(px(14.))
            .bg(outer_bg)
            .border_1()
            .border_color(self.border())
            .child(
                div()
                    .w_full()
                    .px(inner_px)
                    .py(inner_py)
                    .rounded(px(10.))
                    .bg(self.surface())
                    .text_color(self.text())
                    .child(body),
            )
    }
}

type ConfirmCallback = Rc<dyn Fn(&mut Window, &mut App) -> bool>;
type CancelCallback = Rc<dyn Fn(&mut Window, &mut App)>;
type RenderSlot = Rc<dyn Fn(QTheme, &mut Window, &mut App) -> AnyElement>;

/// Confirmation / alert modal modeled on Qoder 0.6.11's `AlertDialog`.
///
/// Backdrop clicks are disabled by default so destructive decisions require an explicit
/// button click, `Enter`, or `Esc`.
///
/// ```no_run
/// use qoder_design_gpui::{ConfirmDialog, gpui::{App, Window}};
///
/// fn confirm_delete(window: &mut Window, cx: &mut App) {
///     ConfirmDialog::new("删除工作区", "此操作将移除当前本地配置，且无法撤销。")
///         .destructive(true)
///         .actions("取消", "删除")
///         .open(window, cx, |_, _| true);
/// }
/// ```
pub struct ConfirmDialog {
    title: SharedString,
    description: SharedString,
    size: DialogSize,
    destructive: bool,
    show_cancel: bool,
    overlay_closable: bool,
    cancel_label: SharedString,
    confirm_label: SharedString,
    glyph: Option<(&'static str, Tone)>,
    on_cancel: Option<CancelCallback>,
}

impl ConfirmDialog {
    pub fn new(title: impl Into<SharedString>, description: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            size: DialogSize::Small,
            destructive: false,
            show_cancel: true,
            overlay_closable: false,
            cancel_label: "取消".into(),
            confirm_label: "确认".into(),
            glyph: None,
            on_cancel: None,
        }
    }

    pub fn size(mut self, size: DialogSize) -> Self {
        self.size = size;
        self
    }

    /// Style the confirm button with Qoder's error/danger palette.
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    /// Show a leading semantic icon badge beside the title.
    pub fn icon(mut self, glyph: &'static str, tone: Tone) -> Self {
        self.glyph = Some((glyph, tone));
        self
    }

    /// Customize cancel and confirm button labels.
    pub fn actions(
        mut self,
        cancel: impl Into<SharedString>,
        confirm: impl Into<SharedString>,
    ) -> Self {
        self.cancel_label = cancel.into();
        self.confirm_label = confirm.into();
        self
    }

    /// Show or hide the secondary cancel button. Defaults to `true`.
    pub fn show_cancel(mut self, show: bool) -> Self {
        self.show_cancel = show;
        self
    }

    /// Allow closing when clicking outside the dialog. Defaults to `false`.
    pub fn overlay_closable(mut self, closable: bool) -> Self {
        self.overlay_closable = closable;
        self
    }

    /// Optional callback invoked when the user cancels or dismisses the dialog.
    pub fn on_cancel(mut self, cb: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_cancel = Some(Rc::new(cb));
        self
    }

    /// Open the confirmation dialog. Return `true` from `on_confirm` to close it.
    pub fn open(
        self,
        window: &mut Window,
        cx: &mut App,
        on_confirm: impl Fn(&mut Window, &mut App) -> bool + 'static,
    ) -> DialogId {
        let on_confirm: ConfirmCallback = Rc::new(on_confirm);
        let on_cancel = self.on_cancel;
        let confirm_variant = if self.destructive {
            Variant::Danger
        } else {
            Variant::Primary
        };
        window.open_dialog(cx, move |dialog, _, cx| {
            let ui = cx.qoder();
            let on_confirm = on_confirm.clone();
            let on_cancel = on_cancel.clone();
            let title_block = row()
                .gap(px(10.))
                .when_some(self.glyph, |el, (glyph, tone)| {
                    let (bg, ink) = ui.tone(tone);
                    el.child(
                        row()
                            .size(px(32.))
                            .rounded(px(8.))
                            .justify_center()
                            .flex_shrink_0()
                            .bg(bg)
                            .text_color(ink)
                            .child(icon(glyph).size(px(16.))),
                    )
                })
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(px(16.))
                        .line_height(px(24.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(ui.text())
                        .child(self.title.clone()),
                );

            let mut footer = ui.dialog_footer();
            if self.show_cancel {
                footer = footer.child(
                    DialogClose::new().child(
                        ui.button("confirm-cancel", Variant::Secondary, Size::Medium)
                            .accessibility_label(self.cancel_label.clone())
                            .child(self.cancel_label.clone()),
                    ),
                );
            }
            footer = footer.child(
                DialogAction::new().child(
                    ui.button("confirm-ok", confirm_variant, Size::Medium)
                        .accessibility_label(self.confirm_label.clone())
                        .child(self.confirm_label.clone()),
                ),
            );

            let mut dialog = ui
                .dialog(dialog, self.size)
                .close_button(false)
                .overlay_closable(self.overlay_closable)
                .child(
                    column().gap(px(8.)).child(title_block).child(
                        div()
                            .text_size(px(13.))
                            .line_height(px(21.))
                            .text_color(ui.subtle())
                            .child(self.description.clone()),
                    ),
                )
                .footer(footer)
                .on_ok(move |_, w, cx| on_confirm(w, cx));
            if let Some(cancel) = on_cancel {
                dialog = dialog.on_cancel(move |_, w, cx| {
                    cancel(w, cx);
                    true
                });
            }
            dialog
        })
    }
}

/// Multi-field / rich content modal modeled on Qoder 0.6.11's `ContentDialog`.
///
/// Supports `Standard` and `Compact` surface framing, an optional toolbar slot,
/// a leading footer slot (e.g. hints or toggles on the left), and custom or default actions.
///
/// ```no_run
/// use qoder_design_gpui::{
///     ContentDialog, DialogSize,
///     gpui::{App, IntoElement, ParentElement, Window, div},
/// };
///
/// fn open_settings(window: &mut Window, cx: &mut App) {
///     ContentDialog::new("导出配置")
///         .description("选择要包含的主题与快捷键配置")
///         .size(DialogSize::Default)
///         .actions("取消", "导出")
///         .open(window, cx, |_, _, _| div().child("自定义表单内容").into_any_element());
/// }
/// ```
pub struct ContentDialog {
    title: SharedString,
    description: Option<SharedString>,
    variant: ContentDialogVariant,
    size: DialogSize,
    close_button: bool,
    overlay_closable: bool,
    keyboard: bool,
    cancel_label: SharedString,
    confirm_label: Option<SharedString>,
    confirm_variant: Variant,
    toolbar: Option<RenderSlot>,
    footer_leading: Option<RenderSlot>,
    on_ok: Option<ConfirmCallback>,
}

impl ContentDialog {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            variant: ContentDialogVariant::Standard,
            size: DialogSize::Default,
            close_button: true,
            overlay_closable: true,
            keyboard: true,
            cancel_label: "取消".into(),
            confirm_label: Some("确定".into()),
            confirm_variant: Variant::Primary,
            toolbar: None,
            footer_leading: None,
            on_ok: None,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn variant(mut self, variant: ContentDialogVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: DialogSize) -> Self {
        self.size = size;
        self
    }

    pub fn close_button(mut self, show: bool) -> Self {
        self.close_button = show;
        self
    }

    pub fn overlay_closable(mut self, closable: bool) -> Self {
        self.overlay_closable = closable;
        self
    }

    pub fn keyboard(mut self, enabled: bool) -> Self {
        self.keyboard = enabled;
        self
    }

    /// Customize default footer labels (`cancel` on the left, `confirm` on the right).
    pub fn actions(
        mut self,
        cancel: impl Into<SharedString>,
        confirm: impl Into<SharedString>,
    ) -> Self {
        self.cancel_label = cancel.into();
        self.confirm_label = Some(confirm.into());
        self
    }

    /// Use a danger-styled confirm action for destructive forms.
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.confirm_variant = if destructive {
            Variant::Danger
        } else {
            Variant::Primary
        };
        self
    }

    /// Render a single close button without a confirm action.
    pub fn dismiss_only(mut self, label: impl Into<SharedString>) -> Self {
        self.cancel_label = label.into();
        self.confirm_label = None;
        self
    }

    /// Optional toolbar rendered directly above the inset content surface.
    pub fn toolbar(
        mut self,
        render: impl Fn(QTheme, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.toolbar = Some(Rc::new(render));
        self
    }

    /// Optional leading element anchored to the left side of the footer (e.g. a hint or checkbox).
    pub fn footer_leading(
        mut self,
        render: impl Fn(QTheme, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.footer_leading = Some(Rc::new(render));
        self
    }

    /// Callback invoked on confirm button click or `Enter`. Return `true` to close the dialog.
    pub fn on_ok(mut self, cb: impl Fn(&mut Window, &mut App) -> bool + 'static) -> Self {
        self.on_ok = Some(Rc::new(cb));
        self
    }

    /// Open the dialog with a body renderer and the configured default footer.
    pub fn open(
        self,
        window: &mut Window,
        cx: &mut App,
        render_body: impl Fn(QTheme, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> DialogId {
        let render_body: RenderSlot = Rc::new(render_body);
        window.open_dialog(cx, move |dialog, w, cx| {
            let ui = cx.qoder();
            let body = (render_body)(ui, w, cx);
            let toolbar = self.toolbar.as_ref().map(|f| f(ui, w, cx));
            let leading = self.footer_leading.as_ref().map(|f| f(ui, w, cx));

            let content = column()
                .gap(px(10.))
                .child(ui.dialog_header(self.title.clone(), self.description.clone()))
                .when_some(toolbar, |col, bar| col.child(bar))
                .child(ui.content_dialog_surface(self.variant, body));

            let mut actions = row().gap(px(8.)).child(
                DialogClose::new().child(
                    ui.button("content-dialog-cancel", Variant::Ghost, Size::Medium)
                        .accessibility_label(self.cancel_label.clone())
                        .child(self.cancel_label.clone()),
                ),
            );
            if let Some(confirm) = &self.confirm_label {
                actions = actions.child(
                    DialogAction::new().child(
                        ui.button("content-dialog-ok", self.confirm_variant, Size::Medium)
                            .accessibility_label(confirm.clone())
                            .child(confirm.clone()),
                    ),
                );
            }

            let footer = if let Some(left) = leading {
                DialogFooter::new()
                    .w_full()
                    .justify_between()
                    .child(div().min_w_0().child(left))
                    .child(actions)
            } else {
                ui.dialog_footer().child(actions)
            };

            let mut dialog = ui
                .dialog(dialog, self.size)
                .close_button(self.close_button)
                .overlay_closable(self.overlay_closable)
                .keyboard(self.keyboard)
                .child(content)
                .footer(footer);

            if let Some(on_ok) = &self.on_ok {
                let on_ok = on_ok.clone();
                dialog = dialog.on_ok(move |_, w, cx| on_ok(w, cx));
            }
            dialog
        })
    }
}
