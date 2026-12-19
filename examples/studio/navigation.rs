use super::*;
use gpui_kit::component::{breadcrumb::BreadcrumbItem, stepper::StepperItem};
use gpui_kit::test::TestSupportExt;
use qoder_design_gpui::Tone;

const STAGES: [(&str, &str, &str, &str); 3] = [
    (
        "选题",
        "陈一",
        "选题清单",
        "从湖岸到松林，按徒步路线整理拍摄地点。",
    ),
    (
        "校对",
        "方舟",
        "图文校样",
        "核对图注中的地名、海拔和摄影署名。",
    ),
    (
        "定稿",
        "林夏",
        "印刷文件",
        "确认跨页图片与装订留白，归档最终稿。",
    ),
];

pub(super) struct Navigation {
    stage: usize,
    expanded: Vec<usize>,
    details: bool,
}

impl Default for Navigation {
    fn default() -> Self {
        Self {
            stage: 1,
            expanded: vec![0],
            details: true,
        }
    }
}

impl Navigation {
    pub(super) fn render(&self, cx: &mut Context<Studio>) -> Div {
        let ui = cx.qoder();
        let (stage, owner, deliverable, note) = STAGES[self.stage];
        let trail = ui
            .breadcrumb("review-trail")
            .child(
                BreadcrumbItem::new("项目库").on_click(cx.listener(|app, _, w, cx| {
                    app.go(Page::Projects, w, cx);
                })),
            )
            .child("山林手册")
            .child(stage);
        let people = ui
            .avatar_group(3)
            .children(STAGES.iter().map(|(_, person, _, _)| {
                let short: String = person.chars().take(1).collect();
                ui.avatar(short)
            }));
        let steps = ui
            .stepper("review-steps", self.stage)
            .items(
                STAGES
                    .iter()
                    .map(|(name, _, _, _)| StepperItem::new().child(*name)),
            )
            .on_click(cx.listener(|app, &index, _, cx| {
                app.navigation.stage = index;
                cx.notify();
            }));
        let details = ui
            .description_list(2)
            .item("负责人", owner, 1)
            .item("交付物", deliverable, 1)
            .item("项目编号", "SL-024", 1)
            .item("工作组", "松间编辑部", 1);
        let panels = ui
            .accordion("review-panels")
            .multiple(true)
            .item(|item| {
                item.open(self.expanded.contains(&0))
                    .title("阶段要求")
                    .child(ui.label(note).id("stage-note"))
            })
            .item(|item| {
                item.open(self.expanded.contains(&1))
                    .title("归档规则")
                    .child(
                        ui.label("原片与校样分别存放，终稿保留可编辑版本。")
                            .id("archive-note"),
                    )
            })
            .on_toggle_click(cx.listener(|app, indices: &[usize], _, cx| {
                app.navigation.expanded = indices.to_vec();
                cx.notify();
            }));
        column()
            .gap(px(20.))
            .child(
                row()
                    .justify_between()
                    .child(div().id("trail").test_support().child(trail))
                    .child(people),
            )
            .child(steps)
            .child(ui.separator())
            .child(
                ui.collapsible("review-details", self.details)
                    .child(
                        row()
                            .w_full()
                            .justify_between()
                            .pb(px(12.))
                            .child(
                                row()
                                    .gap(px(10.))
                                    .child(label("山林手册"))
                                    .child(ui.badge(stage, Tone::Accent)),
                            )
                            .child(
                                div().id("details-action").test_support().child(
                                    ui.link(
                                        "toggle-details",
                                        if self.details {
                                            "收起详情"
                                        } else {
                                            "展开详情"
                                        },
                                    )
                                    .on_click(cx.listener(
                                        |app, _, _, cx| {
                                            app.navigation.details = !app.navigation.details;
                                            cx.notify();
                                        },
                                    )),
                                ),
                            ),
                    )
                    .content(div().w_full().child(details)),
            )
            .child(
                ui.group_box("review-requirements", "交付检查")
                    .child(panels),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{TestAppContext, test::TestWindowExt};

    #[gpui_kit::test]
    fn review_steps_and_panels_keep_independent_state(cx: &mut TestAppContext) {
        let (handle, view) = crate::tests::studio_with_view(cx, 720.);
        cx.update_window(handle.into(), |_, w, cx| {
            cx.set_reduce_motion(true);
            w.render_frame(cx);
            w.click(("nav", Page::Controls as usize), cx);
            w.within("catalog-tabs")
                .click(catalog::Section::Navigation as usize, cx);
            w.click(("stepper-item", 2usize), cx);
            assert_eq!(view.read(cx).navigation.stage, 2);
            w.click(("header", 1usize), cx);
            assert!(view.read(cx).navigation.expanded.contains(&1));
            w.click("details-action", cx);
            assert!(!view.read(cx).navigation.details);
            w.click_at("trail", gpui_kit::point(px(14.), px(9.)), cx);
            assert!(view.read(cx).page == Page::Projects);
            w.click(("nav", Page::Controls as usize), cx);
            assert!(view.read(cx).navigation.expanded.contains(&1));
            assert!(w.try_find("archive-note").is_some());
        })
        .unwrap();
    }
}
