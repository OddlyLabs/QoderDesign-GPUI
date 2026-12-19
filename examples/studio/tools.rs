use super::*;
use catalog::Section;
use gpui_kit::component::{
    command::{CommandItem, CommandState},
    questionnaire::{
        QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoiceDefinition,
        QuestionnaireChoices, QuestionnaireError, QuestionnaireEvent, QuestionnaireItem,
        QuestionnaireItemDefinition, QuestionnaireNext, QuestionnairePrevious,
        QuestionnaireProgress, QuestionnaireState, QuestionnaireSubmit, QuestionnaireTitle,
    },
    setting::{SettingField, SettingGroup, SettingItem, SettingPage, SettingsState},
};

const QUESTIONS: [(&str, &str, [&str; 3]); 2] = [
    (
        "cover",
        "封面选用哪张照片？",
        ["山脊日出", "松林步道", "湖畔倒影"],
    ),
    (
        "formats",
        "需要哪些交付格式？",
        ["印刷版", "电子版", "封面图"],
    ),
];

pub(super) struct Tools {
    tab: usize,
    command: Entity<CommandState>,
    settings: Entity<SettingsState>,
    survey: Entity<QuestionnaireState>,
    result: Option<String>,
}

impl Tools {
    pub(super) fn new(w: &mut Window, cx: &mut Context<Studio>) -> Self {
        let survey = cx.new(|cx| {
            let items = QUESTIONS
                .into_iter()
                .map(|(key, title, options)| {
                    QuestionnaireItemDefinition::new(key, title)
                        .with_required(true)
                        .with_multiple(key == "formats")
                        .with_choices(
                            options.map(|name| QuestionnaireChoiceDefinition::new(name, name)),
                        )
                })
                .collect();
            QuestionnaireState::new(items, cx).expect("valid handout questionnaire")
        });
        cx.subscribe(&survey, |app, _, event: &QuestionnaireEvent, cx| {
            if let QuestionnaireEvent::Submit(answers) = event {
                app.tools.result = Some(
                    QUESTIONS
                        .iter()
                        .filter_map(|(key, _, _)| answers.answer(key))
                        .flat_map(|answer| answer.choices().iter().map(|item| item.as_ref()))
                        .collect::<Vec<&str>>()
                        .join(" · "),
                );
            }
            cx.notify();
        })
        .detach();
        Self {
            tab: 0,
            command: cx.new(|cx| CommandState::new(w, cx)),
            settings: cx.new(|cx| SettingsState::new(w, cx)),
            survey,
            result: None,
        }
    }

    pub(super) fn render(&self, cx: &mut Context<Studio>) -> Div {
        let ui = cx.qoder();
        let tabs = ui
            .tabs("tool-tabs", self.tab)
            .segmented()
            .children(["命令", "偏好", "评审"])
            .on_click(cx.listener(|app, &index, _, cx| {
                app.tools.tab = index;
                cx.notify();
            }));
        column()
            .gap(px(18.))
            .child(row().child(tabs))
            .child(match self.tab {
                0 => {
                    let view = cx.weak_entity();
                    div().max_w(px(560.)).child(
                        ui.command(&self.command, "搜索组件页")
                            .items(
                                Section::ALL
                                    .iter()
                                    .map(|(_, name)| CommandItem::new().label(*name)),
                            )
                            .max_h(px(342.))
                            .empty(move |_, _, _| ui.empty_state("没有匹配项", "组件目录"))
                            .on_confirm(move |index, _, cx| {
                                let _ = view.update(cx, |app, cx| {
                                    app.show_section(Section::ALL[index.row].0, cx)
                                });
                            }),
                    )
                }
                1 => {
                    let dense = cx.entity();
                    let set_dense = cx.weak_entity();
                    let sync = cx.entity();
                    let set_sync = cx.weak_entity();
                    let display = SettingItem::new(
                        "紧凑表格",
                        SettingField::switch(
                            move |cx| dense.read(cx).dense,
                            move |value, cx| {
                                let _ = set_dense.update(cx, |app, cx| {
                                    app.dense = value;
                                    cx.notify();
                                });
                            },
                        )
                        .default_value(false),
                    )
                    .id("dense-setting");
                    let sync = SettingItem::new(
                        "启用同步",
                        SettingField::checkbox(
                            move |cx| sync.read(cx).sync,
                            move |value, cx| {
                                let _ = set_sync.update(cx, |app, cx| {
                                    app.sync = value;
                                    cx.notify();
                                });
                            },
                        )
                        .default_value(true),
                    )
                    .id("sync-setting");
                    div().h(px(390.)).child(
                        ui.settings("preferences", &self.settings)
                            .page(
                                SettingPage::new("项目库")
                                    .group(SettingGroup::new().title("列表显示").item(display)),
                            )
                            .page(
                                SettingPage::new("工作区")
                                    .group(SettingGroup::new().title("项目状态").item(sync)),
                            ),
                    )
                }
                _ => self.questionnaire(cx),
            })
    }

    fn questionnaire(&self, cx: &mut Context<Studio>) -> Div {
        let ui = cx.qoder();
        let state = &self.survey;
        if let Some(summary) = &self.result {
            return column()
                .gap(px(14.))
                .child(label("交付方案"))
                .child(summary.clone())
                .child(
                    row().child(ui.primary_button("redo-survey", "重新选择").on_click(
                        cx.listener(|app, _, w, cx| {
                            app.tools.result = None;
                            app.tools
                                .survey
                                .update(cx, |survey, cx| survey.reset(w, cx));
                            cx.notify();
                        }),
                    )),
                );
        }
        let current = state.read(cx).current_ix().unwrap_or(0);
        let (key, _, choices) = QUESTIONS[current];
        div().max_w(px(520.)).child(
            ui.questionnaire(state)
                .child(QuestionnaireProgress::new(state))
                .child(
                    QuestionnaireItem::new(state, key)
                        .child(QuestionnaireTitle::new(state, key))
                        .child(QuestionnaireChoices::new(state, key).children(
                            choices.map(|choice| QuestionnaireChoice::new(state, key, choice)),
                        ))
                        .child(QuestionnaireError::new(state, key)),
                )
                .child(
                    QuestionnaireActions::new(state)
                        .child(QuestionnairePrevious::new(state))
                        .when(current == 0, |a| a.child(QuestionnaireNext::new(state)))
                        .when(current == 1, |a| a.child(QuestionnaireSubmit::new(state))),
                ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{TestAppContext, test::TestWindowExt};

    #[gpui_kit::test]
    fn survey_validates_answers_submits_and_resets(cx: &mut TestAppContext) {
        let (handle, view) = crate::tests::studio_with_view(cx, 720.);
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            w.click(("nav", Page::Controls as usize), cx);
            w.within("catalog-tabs").click(Section::Tools as usize, cx);
            w.within("tool-tabs").click(1usize, cx);
            let settings = view.read(cx).tools.settings.clone();
            settings.update(cx, |state, cx| state.set_query("紧凑表格", w, cx));
            w.render_frame(cx);
            assert_eq!(settings.read(cx).query(cx).as_ref(), "紧凑表格");
            w.within("tool-tabs").click(2usize, cx);
            let state = view.read(cx).tools.survey.clone();
            state.update(cx, |s, cx| {
                assert!(!s.confirm_current(w, cx));
                assert!(s.error("cover").is_some());
                s.activate_choice("cover", "山脊日出", cx).unwrap();
                assert!(s.confirm_current(w, cx));
            });
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            let state = view.read(cx).tools.survey.clone();
            state.update(cx, |s, cx| {
                assert_eq!(s.current_ix(), Some(1));
                s.activate_choice("formats", "电子版", cx).unwrap();
                s.activate_choice("formats", "封面图", cx).unwrap();
                assert!(s.submit(w, cx));
            });
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            assert_eq!(
                view.read(cx).tools.result.as_deref(),
                Some("山脊日出 · 电子版 · 封面图")
            );
            w.click("redo-survey", cx);
            let tools = &view.read(cx).tools;
            assert!(tools.result.is_none());
            assert_eq!(tools.survey.read(cx).current_ix(), Some(0));
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn filtered_commands_use_original_index_and_preserve_history(cx: &mut TestAppContext) {
        let (handle, view) = crate::tests::studio_with_view(cx, 720.);
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            w.click(("nav", Page::Controls as usize), cx);
            w.within("catalog-tabs").click(Section::Tools as usize, cx);
            let command = view.read(cx).tools.command.clone();
            command.update(cx, |state, cx| state.focus(w, cx));
            w.render_frame(cx);
            w.input("表格", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            assert_eq!(view.read(cx).tools.command.read(cx).matched_count(), 1);
            w.press("enter", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            assert!(view.read(cx).section == Section::Table);
            w.click("catalog-back", cx);
            assert!(view.read(cx).section == Section::Tools);
            w.click("catalog-forward", cx);
            assert!(view.read(cx).section == Section::Table);
        })
        .unwrap();
    }
}
