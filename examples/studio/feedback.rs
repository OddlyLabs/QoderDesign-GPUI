use super::*;
use gpui_kit::component::menu::PopupMenu;
use qoder_design_gpui::{
    ConfirmDialog, ContentDialog, ContentDialogVariant, DialogSize, QContextMenuExt, Tone,
};

const STAGES: [(Tone, &str, &str); 4] = [
    (Tone::Info, "待评审", "设计稿已提交，等待评审。"),
    (Tone::Warning, "需修改", "请补充窄窗口下的布局。"),
    (Tone::Success, "已通过", "评审通过，可以开始开发。"),
    (Tone::Danger, "未通过", "评审未通过，请检查缺失的交互状态。"),
];

pub(super) struct Feedback {
    stage: usize,
    visible: bool,
    loading: bool,
}

impl Feedback {
    pub(super) fn new(_: &mut Window, _: &mut Context<Studio>) -> Self {
        Self {
            stage: 0,
            visible: true,
            loading: true,
        }
    }
}

impl Studio {
    pub(super) fn feedback(&self, cx: &mut Context<Self>) -> Div {
        let ui = cx.qoder();
        let Feedback {
            stage,
            visible,
            loading,
        } = self.feedback;
        let (tone, status, message) = STAGES[stage];
        let owner = cx.weak_entity();
        let stage_menu =
            move |ui: QTheme, mut menu: PopupMenu, _: &mut Window, _: &mut Context<PopupMenu>| {
                for (i, (_, name, _)) in STAGES.iter().enumerate() {
                    let owner = owner.clone();
                    menu = menu.item(ui.menu_item(*name).checked(i == stage).on_click(
                        move |_, _, cx| {
                            let _ = owner.update(cx, |this, cx| {
                                this.feedback.stage = i;
                                this.feedback.visible = true;
                                cx.notify();
                            });
                        },
                    ));
                }
                menu
            };
        let menu = ui.dropdown_button("stage-menu", "评审状态", stage_menu.clone());
        let owner_more = cx.weak_entity();
        let more_menu = ui.icon_dropdown(
            "review-more",
            "dots",
            "更多评审操作",
            move |ui, menu, _, _| {
                let owner_ok = owner_more.clone();
                let owner_reset = owner_more.clone();
                menu.item(ui.menu_label("评审操作"))
                    .item(ui.menu_item_icon("circle-check", "标记为已通过").on_click(
                        move |_, _, cx| {
                            let _ = owner_ok.update(cx, |this, cx| {
                                this.feedback.stage = 2;
                                this.feedback.visible = true;
                                cx.notify();
                            });
                        },
                    ))
                    .item(ui.menu_separator())
                    .item(
                        ui.menu_danger_icon("trash", "重置评审状态")
                            .on_click(move |_, w, cx| {
                                let owner_confirm = owner_reset.clone();
                                ConfirmDialog::new(
                                    "重置评审状态",
                                    "将当前评审恢复为「待评审」，并重新显示提示条。",
                                )
                                .destructive(true)
                                .icon("alert-triangle", Tone::Danger)
                                .actions("取消", "确认重置")
                                .open(w, cx, move |_, cx| {
                                    let _ = owner_confirm.update(cx, |this, cx| {
                                        this.feedback.stage = 0;
                                        this.feedback.visible = true;
                                        cx.notify();
                                    });
                                    true
                                });
                            }),
                    )
            },
        );
        let controls = row()
            .gap(px(10.))
            .flex_wrap()
            .child(ui.tag(tone).child(status))
            .child(menu)
            .child(more_menu)
            .child(
                ui.button("preview-notice", Variant::Outline, Size::Medium)
                    .child("预览通知")
                    .accessibility_label("预览通知")
                    .tooltip(|w, cx| {
                        cx.qoder()
                            .shortcut_tooltip("在本窗口显示当前评审结果", "N")
                            .build(w, cx)
                    })
                    .on_click(move |_, w, cx| {
                        w.push_notification(
                            cx.qoder().notification(message, tone).title(status),
                            cx,
                        );
                    }),
            )
            .when(!visible, |el| {
                el.child(
                    ui.button("restore-alert", Variant::Ghost, Size::Medium)
                        .child("显示提示")
                        .accessibility_label("显示提示")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.feedback.visible = true;
                            cx.notify();
                        })),
                )
            });
        let popover = ui
            .popover("review-result")
            .w(px(240.))
            .trigger(
                ui.button("open-result", Variant::Outline, Size::Medium)
                    .child("评审结果")
                    .accessibility_label("评审结果"),
            )
            .content(move |_, _, cx| {
                column()
                    .gap(px(10.))
                    .child(label(status))
                    .child(message)
                    .child(
                        cx.qoder()
                            .primary_button("dismiss-result", "知道了")
                            .on_click(cx.listener(|state, _, w, cx| state.dismiss(w, cx))),
                    )
            });
        let details = ui
            .button("open-sheet", Variant::Outline, Size::Medium)
            .child("查看详情")
            .accessibility_label("查看详情")
            .on_click(move |_, w, cx| {
                w.open_sheet(cx, move |sheet, _, cx| {
                    let ui = cx.qoder();
                    ui.sheet(sheet)
                        .title("评审详情")
                        .size(px(340.))
                        .child(
                            column()
                                .p(px(16.))
                                .gap(px(16.))
                                .child(label("松间笔记"))
                                .child(row().child(ui.tag(tone).child(status)))
                                .child(message),
                        )
                        .footer(
                            ui.primary_button("dismiss-sheet", "完成")
                                .on_click(|_, w, cx| w.close_sheet(cx)),
                        )
                });
            });
        let owner_confirm = cx.weak_entity();
        let confirm_btn = ui
            .button("open-confirm", Variant::Outline, Size::Medium)
            .child("确认弹窗")
            .accessibility_label("打开确认弹窗")
            .on_click(move |_, w, cx| {
                let owner = owner_confirm.clone();
                ConfirmDialog::new(
                    "重置评审状态",
                    "确认后将恢复为「待评审」，并保留现有评审记录。",
                )
                .destructive(true)
                .icon("alert-triangle", Tone::Danger)
                .actions("取消", "确认重置")
                .open(w, cx, move |_, cx| {
                    let _ = owner.update(cx, |this, cx| {
                        this.feedback.stage = 0;
                        this.feedback.visible = true;
                        cx.notify();
                    });
                    true
                });
            });
        let content_dialog_btn = ui
            .button("open-content-dialog", Variant::Outline, Size::Medium)
            .child("内容弹窗")
            .accessibility_label("打开内容弹窗")
            .on_click(move |_, w, cx| {
                ContentDialog::new("评审详情")
                    .description("Qoder 0.6.11 ContentDialog 分层弹窗容器")
                    .variant(ContentDialogVariant::Standard)
                    .size(DialogSize::Default)
                    .actions("关闭", "知道了")
                    .footer_leading(|ui, _, _| {
                        div()
                            .text_size(px(12.))
                            .text_color(ui.subtle())
                            .child("支持键盘 Esc 与 Enter")
                            .into_any_element()
                    })
                    .open(w, cx, move |ui, _, _| {
                        column()
                            .gap(px(10.))
                            .child(
                                row()
                                    .gap(px(8.))
                                    .child(label("松间笔记"))
                                    .child(ui.tag(tone).child(status)),
                            )
                            .child(div().text_color(ui.subtle()).child(message))
                            .into_any_element()
                    });
            });
        let summary = ui
            .hover_card("review-card")
            .w(px(220.))
            .trigger(
                row()
                    .id("review-project")
                    .gap(px(8.))
                    .child(icon("folder"))
                    .child("松间笔记")
                    .qoder_context_menu(stage_menu),
            )
            .content(move |_, _, cx| {
                column()
                    .gap(px(8.))
                    .child(label("松间笔记"))
                    .child(cx.qoder().live_region("review-stage", status))
                    .child(message)
            });
        let loading_name = if loading {
            "完成加载"
        } else {
            "重新加载"
        };
        let loading_row = row()
            .gap(px(14.))
            .h(px(62.))
            .when(loading, |el| {
                el.child(ui.spinner())
                    .child(
                        column()
                            .flex_1()
                            .gap(px(10.))
                            .child(ui.skeleton())
                            .child(ui.skeleton().w_2_3()),
                    )
                    .child(ui.shimmer("loading-text", "正在加载"))
            })
            .when(!loading, |el| {
                el.child(
                    row()
                        .flex_1()
                        .gap(px(10.))
                        .child(icon("folder"))
                        .child("松间笔记")
                        .child(ui.tag(tone).child(status)),
                )
            })
            .child(
                ui.live_region(
                    "loading-status",
                    if loading { "正在加载" } else { "已加载" },
                )
                .when(loading, |el| el.absolute().size_0().overflow_hidden()),
            )
            .child(
                ui.button("toggle-loading", Variant::Outline, Size::Medium)
                    .child(loading_name)
                    .accessibility_label(loading_name)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.feedback.loading = !this.feedback.loading;
                        cx.notify();
                    })),
            );
        column()
            .gap(px(18.))
            .child(label("评审反馈"))
            .child(controls)
            .when(visible, |el| {
                el.child(
                    ui.alert("review-alert", message, tone)
                        .on_close(cx.listener(|this, _, _, cx| {
                            this.feedback.visible = false;
                            cx.notify();
                        })),
                )
            })
            .child(
                row()
                    .border_t_1()
                    .border_color(ui.border())
                    .pt(px(18.))
                    .gap(px(10.))
                    .flex_wrap()
                    .child(summary)
                    .child(div().flex_1())
                    .child(popover)
                    .child(confirm_btn)
                    .child(content_dialog_btn)
                    .child(details),
            )
            .child(
                column()
                    .border_t_1()
                    .border_color(ui.border())
                    .pt(px(18.))
                    .gap(px(12.))
                    .child(label("加载状态"))
                    .child(loading_row),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::studio_with_view;
    use gpui_kit::{
        TestAppContext,
        test::{TestAppContextExt, TestWindowExt},
    };

    fn open_feedback(w: &mut Window, cx: &mut gpui_kit::App) {
        w.render_frame(cx);
        w.click(("nav", Page::Controls as usize), cx);
        w.within("catalog-tabs")
            .click(catalog::Section::Feedback as usize, cx);
    }

    #[gpui_kit::test]
    fn feedback_alert_and_loading_follow_user_actions(cx: &mut TestAppContext) {
        let (handle, view) = studio_with_view(cx, 720.);
        cx.update_window(handle.into(), |_, w, cx| {
            open_feedback(w, cx);
            w.click("close", cx);
            assert!(!view.read(cx).feedback.visible);
            w.click("restore-alert", cx);
            assert!(view.read(cx).feedback.visible);
            w.click("toggle-loading", cx);
            w.click("mode", cx);
            assert_eq!(w.find("toggle-loading").label(), Some("重新加载"));
            w.click("toggle-loading", cx);
            assert_eq!(w.find("toggle-loading").label(), Some("完成加载"));
            assert!(w.notifications(cx).is_empty());
            w.click("preview-notice", cx);
            assert_eq!(w.notifications(cx).len(), 1);
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn feedback_menu_commits_keyboard_selection(cx: &mut TestAppContext) {
        let (handle, view) = studio_with_view(cx, 720.);
        cx.update_window(handle.into(), |_, w, cx| {
            open_feedback(w, cx);
            w.click("stage-menu", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            w.press("up", cx);
            assert_eq!(view.read(cx).feedback.stage, 0);
            w.press("enter", cx);
            assert_eq!(view.read(cx).feedback.stage, STAGES.len() - 1);
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn feedback_popover_and_sheet_are_dismissible(cx: &mut TestAppContext) {
        let (handle, _) = studio_with_view(cx, 720.);
        cx.update_window(handle.into(), |_, w, cx| {
            open_feedback(w, cx);
            w.click("open-result", cx);
            w.render_frame(cx);
            w.click("dismiss-result", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            assert!(w.try_find("dismiss-result").is_none());
            w.click("open-sheet", cx);
            assert!(w.has_active_sheet(cx));
            w.render_frame(cx);
            w.click("dismiss-sheet", cx);
            assert!(!w.has_active_sheet(cx));
        })
        .unwrap();
    }

    #[gpui_kit::test]
    async fn feedback_confirm_and_content_dialogs_update_stage(cx: &mut TestAppContext) {
        let (handle, view) = studio_with_view(cx, 960.);
        cx.update_window(handle.into(), |_, w, cx| {
            cx.set_reduce_motion(true);
            open_feedback(w, cx);
            view.update(cx, |s, cx| {
                s.feedback.stage = 3;
                cx.notify();
            });
            w.render_frame(cx);
            w.click("open-confirm", cx);
        })
        .unwrap();
        cx.wait_for(handle.into(), std::time::Duration::from_secs(1), |w, _| {
            w.try_find("confirm-ok").is_some()
        })
        .await;
        cx.update_window(handle.into(), |_, w, cx| {
            w.within("dialog").click("confirm-ok", cx);
        })
        .unwrap();
        cx.wait_for(handle.into(), std::time::Duration::from_secs(1), |w, _| {
            w.try_find("dialog").is_none()
        })
        .await;
        assert_eq!(cx.read_entity(&view, |s, _| s.feedback.stage), 0);

        cx.update_window(handle.into(), |_, w, cx| {
            w.click("open-content-dialog", cx);
        })
        .unwrap();
        cx.wait_for(handle.into(), std::time::Duration::from_secs(1), |w, _| {
            w.try_find("content-dialog-ok").is_some()
        })
        .await;
        cx.update_window(handle.into(), |_, w, cx| {
            w.within("dialog").click("content-dialog-ok", cx);
        })
        .unwrap();
        cx.wait_for(handle.into(), std::time::Duration::from_secs(1), |w, _| {
            w.try_find("dialog").is_none()
        })
        .await;
    }
}
