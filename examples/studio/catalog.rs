use super::*;
use gpui_kit::{
    ClipboardItem,
    component::{WindowExt, notification::Notification},
};
use qoder_design_gpui::{ICONS, Platform, SwitchSize, THEMES, Tone};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Section {
    Basic,
    Fields,
    Dates,
    Feedback,
    Table,
    Charts,
    Navigation,
    Content,
    Messages,
    Tools,
    Workspace,
    Collections,
}

impl Section {
    pub(super) const ALL: &[(Self, &str)] = &[
        (Self::Basic, "基础"),
        (Self::Fields, "表单"),
        (Self::Dates, "日期时间"),
        (Self::Feedback, "反馈"),
        (Self::Table, "表格"),
        (Self::Charts, "图表"),
        (Self::Navigation, "导航"),
        (Self::Content, "文档"),
        (Self::Messages, "消息"),
        (Self::Tools, "工具"),
        (Self::Workspace, "布局"),
        (Self::Collections, "列表"),
    ];
}

impl Studio {
    pub(super) fn notes(&self, cx: &mut Context<Self>) -> Div {
        let ui = cx.qoder();
        let empty = self.note.read(cx).value().trim().is_empty();
        column()
            .gap(px(18.))
            .child(title("随手记"))
            .child(ui.textarea(&self.note, "新笔记").h(px(106.)))
            .child(
                row()
                    .justify_between()
                    .child(
                        div()
                            .text_color(ui.subtle())
                            .child(format!("本次会话 · {} 条笔记", self.notes.len())),
                    )
                    .child(
                        ui.primary_button("write", "保存笔记")
                            .disabled(empty)
                            .on_click(cx.listener(|this, _, w, cx| {
                                let note = this.note.read(cx).value().trim().to_string();
                                if !note.is_empty() {
                                    this.notes.push(note);
                                    this.note.update(cx, |s, cx| s.set_value("", w, cx));
                                    cx.notify();
                                }
                            })),
                    ),
            )
            .when(self.notes.is_empty(), |s| {
                s.child(ui.empty("pencil", "写下第一条笔记", "内容仅在此窗口打开期间保留"))
            })
            .children(self.notes.iter().enumerate().rev().map(|(i, text)| {
                ui.card()
                    .p(px(16.))
                    .gap(px(8.))
                    .child(
                        row()
                            .justify_between()
                            .child(label(format!("笔记 {}", i + 1)))
                            .child(ui.icon_button(("delete", i), "trash", "删除笔记").on_click(
                                cx.listener(move |this, _, _, cx| {
                                    this.notes.remove(i);
                                    cx.notify()
                                }),
                            )),
                    )
                    .child(text.clone())
            }))
    }

    pub(super) fn show_section(&mut self, section: Section, cx: &mut Context<Self>) {
        if self.history.current() != Some(&section) {
            self.history.push(section);
        }
        self.section = section;
        self.page_scroll.set_offset(Default::default());
        cx.notify();
    }

    pub(super) fn controls(&self, cx: &mut Context<Self>) -> Div {
        let ui = cx.qoder();
        let heading = row().justify_between().child(title("组件目录")).child(
            row()
                .gap(px(6.))
                .child(
                    ui.icon_button("catalog-back", "chevron-left", "后退")
                        .disabled(!self.history.can_back())
                        .on_click(cx.listener(|app, _, _, cx| {
                            if let Some(section) = app.history.back() {
                                app.show_section(section, cx);
                            }
                        })),
                )
                .child(
                    ui.icon_button("catalog-forward", "chevron-right", "前进")
                        .disabled(!self.history.can_forward())
                        .on_click(cx.listener(|app, _, _, cx| {
                            if let Some(section) = app.history.forward() {
                                app.show_section(section, cx);
                            }
                        })),
                ),
        );
        let tabs = cx
            .qoder()
            .tabs("catalog-tabs", self.section as usize)
            .children(Section::ALL.iter().map(|(_, name)| *name))
            .on_click(cx.listener(|this, &index: &usize, _, cx| {
                this.show_section(Section::ALL[index].0, cx);
            }));
        column()
            .gap(px(18.))
            .child(heading)
            .child(tabs)
            .child(match self.section {
                Section::Basic => self.basics(cx),
                Section::Fields => self.fields.form(cx),
                Section::Dates => self.fields.dates(cx),
                Section::Feedback => self.feedback(cx),
                Section::Table => self.data.table(cx),
                Section::Charts => self.data.charts(cx),
                Section::Navigation => self.navigation.render(cx),
                Section::Content => self.content.render(cx),
                Section::Messages => self.messages.render(cx),
                Section::Tools => self.tools.render(cx),
                Section::Workspace => self.workspace.render(&self.images, cx),
                Section::Collections => self.collections.render(cx),
            })
    }

    fn basics(&self, cx: &mut Context<Self>) -> Div {
        let ui = cx.qoder();
        let value = self.slider.read(cx).value().start();
        let section = |text| ui.card().gap(px(16.)).p(px(20.)).child(label(text));
        let buttons = row()
            .flex_wrap()
            .gap(px(10.))
            .children(
                [
                    (Variant::Primary, "主要操作"),
                    (Variant::Secondary, "次要操作"),
                    (Variant::Outline, "描边按钮"),
                    (Variant::Ghost, "轻量按钮"),
                    (Variant::Danger, "危险操作"),
                ]
                .into_iter()
                .enumerate()
                .map(|(i, (kind, name))| {
                    ui.button(("variant", i), kind, Size::Medium)
                        .child(name)
                        .accessibility_label(name)
                        .on_click(move |_, w, cx| {
                            w.push_notification(Notification::info(format!("触发了{name}")), cx)
                        })
                }),
            )
            .child(ui.primary_button("disabled", "已禁用").disabled(true));
        let days: Vec<_> = (1..=39 * 7)
            .map(|i| ((i * i * 7 + i * 13) % 37 % 6) as u8)
            .collect();
        column()
            .gap(px(18.))
            .child(
                section("按钮与反馈").child(buttons).child(
                    row()
                        .gap(px(12.))
                        .child(ui.badge("默认", Tone::Neutral))
                        .child(ui.badge("进行中", Tone::Accent))
                        .child(ui.badge("成功", Tone::Success))
                        .child(ui.badge("提醒", Tone::Warning))
                        .child(ui.badge("错误", Tone::Danger))
                        .child(ui.badge("信息", Tone::Info)),
                ),
            )
            .child(
                section("原生表单")
                    .child(
                        row()
                            .gap(px(16.))
                            .child(
                                div().flex_1().child(
                                    ui.input("demo", &self.demo, "项目名称")
                                        .cleanable(true)
                                        .prefix(icon("folder")),
                                ),
                            )
                            .child(
                                ui.button("new-example", Variant::Outline, Size::Medium)
                                    .child("打开对话框")
                                    .on_click(cx.listener(|this, _, w, cx| this.edit(None, w, cx))),
                            ),
                    )
                    .child(
                        row()
                            .gap(px(18.))
                            .child(ui.checkbox("dense", "紧凑表格", self.dense).on_change(
                                cx.listener(|this, value, _, cx| {
                                    this.dense = *value;
                                    cx.notify()
                                }),
                            ))
                            .child(
                                ui.switch("sync", "启用滑块", SwitchSize::Medium, self.sync)
                                    .on_change({
                                        let owner = cx.entity();
                                        move |v, _, _, cx| {
                                            owner.update(cx, |this, cx| {
                                                this.sync = v;
                                                cx.notify()
                                            })
                                        }
                                    }),
                            )
                            .child("启用滑块")
                            .child(ui.switch_with_state(
                                "preview",
                                "禁用开关",
                                SwitchSize::Small,
                                false,
                                true,
                            ))
                            .child("禁用"),
                    ),
            )
            .child(
                section("滑块与进度").child(
                    row()
                        .gap(px(20.))
                        .child(
                            div()
                                .flex_1()
                                .child(ui.slider(&self.slider, "进度").disabled(!self.sync)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .child(ui.progress("progress", "当前进度", value)),
                        )
                        .child(format!("{value:.0}%")),
                ),
            )
            .child(section("活动热图").child(ui.activity(&days)))
    }

    pub(super) fn themes(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let ui = cx.qoder();
        let size_class = SizeClass::of(window);
        let compact = size_class.is_compact();
        let mut body = column().gap(px(16.)).child(
            row().justify_between().child(title("主题与颜色")).child(
                row().gap(px(6.)).children(
                    [(Platform::Linux, "Linux"), (Platform::Windows, "Windows")]
                        .into_iter()
                        .map(|(platform, name)| {
                            ui.button(
                                name,
                                if ui.platform() == platform {
                                    Variant::Primary
                                } else {
                                    Variant::Outline
                                },
                                Size::Medium,
                            )
                            .accessibility_label(name)
                            .selected(ui.platform() == platform)
                            .child(name)
                            .on_click(move |_, _, cx| ui.with_platform(platform).apply(cx))
                        }),
                ),
            ),
        );
        let card_cols = usize::from(size_class.columns(3, 3, 1));
        for group in THEMES.chunks(card_cols) {
            body = body.child(row().gap(px(12.)).children(group.iter().map(|t| {
                let palette = QTheme::new(t.id, ui.platform()).unwrap();
                ui.theme_card(t.id, palette)
                    .on_click(move |_, _, cx| palette.apply(cx))
            })));
        }
        let query = self
            .color_query
            .read(cx)
            .value()
            .trim()
            .to_ascii_lowercase();
        let roles: Vec<_> = ui
            .source()
            .colors
            .iter()
            .filter_map(|&(key, _)| {
                let color = ui.source().color_on(ui.platform(), key)?;
                let hex = format!("#{:08x}", color.0);
                (key.contains(&query) || hex.contains(&query)).then_some((key, color, hex))
            })
            .collect();
        let role_search = if compact {
            column()
                .gap(px(8.))
                .child(label(format!("{}  ·  {} 个颜色角色", ui.id(), roles.len())))
                .child(ui.search_input("color-query", &self.color_query, "搜索颜色名称或色值"))
                .id("color-search-row")
        } else {
            row()
                .justify_between()
                .child(label(format!("{}  ·  {} 个颜色角色", ui.id(), roles.len())))
                .child(div().w(px(218.)).child(ui.search_input(
                    "color-query",
                    &self.color_query,
                    "搜索颜色名称或色值",
                )))
                .id("color-search-row")
        };
        let body = body.child(role_search);
        if roles.is_empty() {
            return body.child(ui.empty("search", "没有匹配的颜色", "试试 primary 或 #4b6f5a"));
        }
        let columns = if compact {
            1
        } else if window.viewport_size().width < px(1140.) {
            2
        } else {
            3
        };
        body.child(
            div()
                .grid()
                .grid_cols(columns)
                .gap(px(8.))
                .children(roles.into_iter().map(|(key, color, hex)| {
                    ui.button(format!("role-{key}"), Variant::Outline, Size::Medium)
                        .min_w_0()
                        .w_full()
                        .px(px(10.))
                        .child(
                            div()
                                .flex_shrink_0()
                                .size(px(14.))
                                .rounded(px(4.))
                                .border_1()
                                .border_color(ui.border())
                                .bg(qoder_design_gpui::color(color)),
                        )
                        .child(div().flex_1().min_w_0().truncate().child(key))
                        .child(
                            div()
                                .text_color(ui.subtle())
                                .text_size(px(12.))
                                .child(hex.clone()),
                        )
                        .accessibility_label(format!("复制 {key} {hex}"))
                        .on_click(move |_, w, cx| copy(hex.clone(), w, cx))
                })),
        )
    }

    pub(super) fn icons(&self, cx: &mut Context<Self>) -> Div {
        let ui = cx.qoder();
        let q = self.icon_query.read(cx).value().trim().to_lowercase();
        let items: Vec<_> = ICONS.iter().filter(|(name, _)| name.contains(&q)).collect();
        column()
            .gap(px(18.))
            .child(
                row()
                    .justify_between()
                    .child(title(format!("图标库  ·  {}", items.len())))
                    .child(div().w(px(218.)).child(ui.search_input(
                        "lookup",
                        &self.icon_query,
                        "搜索图标名称",
                    )))
                    .id("icon-search-row"),
            )
            .child(
                div()
                    .text_color(ui.subtle())
                    .child("选择图标即可复制 Rust 代码"),
            )
            .when(items.is_empty(), |s| {
                s.child(ui.empty("search", "没有匹配的图标", "请尝试其他名称"))
            })
            .child(
                row()
                    .gap(px(10.))
                    .flex_wrap()
                    .children(items.into_iter().map(|&(name, _)| {
                        ui.button("icon-".to_string() + name, Variant::Outline, Size::Medium)
                            .rounded(px(10.))
                            .w(px(132.))
                            .px(px(3.))
                            .h(px(82.))
                            .gap(px(10.))
                            .flex_col()
                            .child(icon(name).size(px(22.)))
                            .child(div().text_size(px(11.)).truncate().child(name))
                            .accessibility_label(name)
                            .on_click(move |_, w, cx| copy(format!("icon(\"{name}\")"), w, cx))
                    })),
            )
    }
}
fn copy(text: String, w: &mut Window, cx: &mut gpui_kit::App) {
    cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
    w.push_notification(Notification::success(format!("已复制 {text}")), cx);
}
