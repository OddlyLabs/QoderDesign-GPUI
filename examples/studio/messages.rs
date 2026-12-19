use super::*;
use gpui_kit::{
    SharedString,
    component::{message::MessageAlignment, message_scroller::MessageScrollerState},
};

struct Entry {
    mine: bool,
    text: SharedString,
    attachment: bool,
}

pub(super) struct Messages {
    entries: Vec<Entry>,
    list: Entity<MessageScrollerState>,
    draft: Entity<InputState>,
    attached: bool,
}

impl Messages {
    pub(super) fn new(w: &mut Window, cx: &mut Context<Studio>) -> Self {
        let entries = vec![
            Entry {
                mine: false,
                text: "手册封面选山脊还是湖岸？".into(),
                attachment: false,
            },
            Entry {
                mine: true,
                text: "山脊。湖岸那张放在扉页吧。".into(),
                attachment: false,
            },
            Entry {
                mine: false,
                text: "好，我把校样放在这里了。".into(),
                attachment: true,
            },
        ];
        let list = cx.new(|cx| MessageScrollerState::new(entries.len(), cx));
        let draft = cx.new(|cx| InputState::new(w, cx).placeholder("写下回复"));
        cx.subscribe_in(
            &draft,
            w,
            |this, _, event: &InputEvent, w, cx| match event {
                InputEvent::Change => cx.notify(),
                InputEvent::PressEnter { .. } => this.messages.submit(w, cx),
                _ => {}
            },
        )
        .detach();
        Self {
            entries,
            list,
            draft,
            attached: false,
        }
    }

    fn submit(&mut self, w: &mut Window, cx: &mut Context<Studio>) {
        let text = self.draft.read(cx).value().trim().to_owned();
        if !self.attached && text.is_empty() {
            return;
        }
        self.entries.push(Entry {
            mine: true,
            text: text.into(),
            attachment: std::mem::take(&mut self.attached),
        });
        self.list.update(cx, |list, cx| {
            list.append(1, cx);
            list.scroll_to_end(cx);
        });
        self.draft.update(cx, |s, cx| s.set_value("", w, cx));
        self.draft.focus_handle(cx).focus(w, cx);
        cx.notify();
    }

    pub(super) fn render(&self, cx: &mut Context<Studio>) -> Div {
        let ui = cx.qoder();
        let view = cx.entity();
        let thread = ui.message_scroller("thread", &self.list, move |index, _, cx| {
            let item = &view.read(cx).messages.entries[index];
            let (name, alignment) = if item.mine {
                ("我", MessageAlignment::End)
            } else {
                ("方舟", MessageAlignment::Start)
            };
            let content = column()
                .gap(px(6.))
                .when(!item.text.is_empty(), |c| c.child(item.text.clone()))
                .when(item.attachment, |c| {
                    c.child(
                        ui.attachment(("proof", index), "山林手册.pdf", "校样 · 2.4 MB")
                            .w(px(200.)),
                    )
                });
            div().py(px(6.)).px(px(10.)).child(ui.message(
                ("message", index),
                name,
                alignment,
                content,
            ))
        });
        let actions = ui
            .action_bar("composer-actions")
            .content(
                ui.button("attach", Variant::Ghost, Size::Small)
                    .child("附上校样")
                    .disabled(self.attached)
                    .on_click(cx.listener(|app, _, _, cx| {
                        app.messages.attached = true;
                        cx.notify();
                    })),
            )
            .content(
                ui.primary_button("send-message", "发送")
                    .disabled(!self.attached && self.draft.read(cx).value().trim().is_empty())
                    .on_click(cx.listener(|app, _, w, cx| app.messages.submit(w, cx))),
            );
        column()
            .gap(px(14.))
            .child(
                row()
                    .gap(px(10.))
                    .child(ui.counter(self.entries.len()).child(icon("book-2")))
                    .child(label("山林手册 · 校样讨论")),
            )
            .child(ui.marker("review-day", "今天"))
            .child(div().w_full().h(px(342.)).child(thread))
            .when(self.attached, |c| {
                c.child(
                    ui.attachment("proof-draft", "山林手册.pdf", "校样 · 2.4 MB")
                        .w(px(244.))
                        .on_remove(cx.listener(|app, _, _, cx| {
                            app.messages.attached = false;
                            cx.notify();
                        })),
                )
            })
            .child(
                row()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(ui.input("reply", &self.draft, "回复").cleanable(true)),
                    )
                    .child(actions),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{TestAppContext, test::TestWindowExt};

    #[gpui_kit::test]
    fn local_replies_update_the_scroller_once(cx: &mut TestAppContext) {
        let (handle, view) = crate::tests::studio_with_view(cx, 1180.);
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            w.click(("nav", Page::Controls as usize), cx);
            w.within("catalog-tabs")
                .click(catalog::Section::Messages as usize, cx);
            w.click("reply", cx);
            w.input("   ", cx);
            w.press("enter", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, w, cx| {
            assert_eq!(view.read(cx).messages.entries.len(), 3);
            w.input("定稿", cx);
            assert_eq!(view.read(cx).messages.draft.read(cx).value().trim(), "定稿");
            w.press("enter", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            assert_eq!(view.read(cx).messages.entries.len(), 4);
            assert_eq!(view.read(cx).messages.entries[3].text.as_ref(), "定稿");
            w.click("attach", cx);
            w.click("send-message", cx);
            let messages = &view.read(cx).messages;
            assert_eq!(messages.list.read(cx).item_count(), 5);
            assert!(messages.entries[4].attachment);
            assert!(!messages.attached);
            assert!(messages.draft.read(cx).value().is_empty());
        })
        .unwrap();
    }
}
