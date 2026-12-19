use super::{Page, Studio, label, title};
use gpui_kit::{
    App, AppContext, Context, Div, Entity, FontWeight, ObjectFit, Window,
    component::{
        WindowExt,
        notification::Notification,
        searchable_list::SearchableListDelegate,
        select::{SelectEvent, SelectState},
    },
    div, img,
    prelude::*,
    px,
};
use qoder_design_gpui::{
    QTheme, QThemeExt, SelectOption, Size, SizeClass, TextPrompt, Tone, Variant, column, icon, row,
};

const CATEGORIES: [(&str, &str, &str); 3] = [
    ("应用开发", "book-2", "teal"),
    ("实用工具", "terminal-2", "orange"),
    ("设计资源", "palette", "purple"),
];
const PAGE: usize = 7;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Status {
    All,
    Active,
    Planned,
    Completed,
}

pub(super) type StatusSelect = Entity<SelectState<Vec<SelectOption<Status>>>>;

// Only the filter offers an "all" entry. Each row keeps its own committed value
// when the table is sorted, filtered or paged.
pub(super) fn status_select(
    initial: Status,
    window: &mut Window,
    cx: &mut Context<Studio>,
) -> StatusSelect {
    let filter = initial == Status::All;
    let mut options = Vec::new();
    if filter {
        options.push(SelectOption::new(Status::All, "全部状态"));
    }
    options.extend([
        SelectOption::new(Status::Active, "进行中").badge(Tone::Success),
        SelectOption::new(Status::Planned, "计划中").badge(Tone::Warning),
        SelectOption::new(Status::Completed, "已完成").badge(Tone::Info),
    ]);
    let selected = options.position(&initial);
    let state = cx.new(|cx| SelectState::new(options, selected, window, cx));
    cx.subscribe(&state, move |this, _, _: &SelectEvent<_>, cx| {
        if filter {
            this.current = 0;
        }
        cx.notify();
    })
    .detach();
    state
}

pub(super) struct Project {
    name: String,
    kind: usize,
    status: StatusSelect,
    star: bool,
    archived: bool,
    updated: usize,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Sort {
    Name,
    Recent,
}

pub(super) fn seed(window: &mut Window, cx: &mut Context<Studio>) -> Vec<Project> {
    use Status::{Active, Completed, Planned};
    [
        ("松间笔记", 0, Active),
        ("拾光 · 批量重命名", 1, Active),
        ("湖畔配色集", 2, Completed),
        ("木棉阅读器", 0, Planned),
        ("图标管理器", 2, Active),
        ("剪贴板历史", 1, Planned),
        ("本地专注计时器", 1, Completed),
        ("云杉看板", 0, Active),
        ("微光日历", 0, Planned),
        ("小径素材库", 2, Planned),
        ("旧版工作台", 0, Completed),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (name, kind, status))| Project {
        name: name.to_owned(),
        kind,
        status: status_select(status, window, cx),
        star: i < 3,
        archived: i == 10,
        updated: 11 - i,
    })
    .collect()
}

fn marker(ui: QTheme, kind: usize, large: bool) -> Div {
    let (_, name, hue) = CATEGORIES[kind];
    row()
        .justify_center()
        .flex_shrink_0()
        .size(px(if large { 32. } else { 23. }))
        .rounded(px(6.))
        .bg(ui.role(&format!("accent-{hue}-bg")))
        .text_color(ui.role(&format!("accent-{hue}")))
        .child(icon(name).size(px(if large { 18. } else { 14. })))
}

impl Studio {
    fn filtered(&self, cx: &App) -> Vec<usize> {
        let q = self.query.read(cx).value().trim().to_lowercase();
        let filter = self
            .filter
            .read(cx)
            .selected_value()
            .copied()
            .unwrap_or(Status::All);
        let items = &self.projects;
        let mut keys: Vec<_> = items
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                let visible = match self.page {
                    Page::Archive => p.archived,
                    Page::Stars => !p.archived && p.star,
                    _ => !p.archived,
                };
                visible
                    && (filter == Status::All
                        || p.status.read(cx).selected_value() == Some(&filter))
                    && p.name.to_lowercase().contains(&q)
            })
            .map(|(id, _)| id)
            .collect();
        keys.sort_by(|&a, &b| match self.sort {
            Sort::Name => items[a].name.cmp(&items[b].name),
            Sort::Recent => items[b].updated.cmp(&items[a].updated),
        });
        if self.descending {
            keys.reverse()
        }
        keys
    }

    pub(super) fn edit(&mut self, id: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        let previous = id
            .map(|i| self.projects[i].name.clone())
            .unwrap_or_default();
        let owner = cx.weak_entity();
        let title = if id.is_some() {
            "重命名项目"
        } else {
            "新建项目"
        };
        TextPrompt::new(title, "项目名称")
            .value(previous)
            .select_all_on_open(id.is_some())
            .actions("取消", if id.is_some() { "保存" } else { "创建" })
            .validate(|value| {
                if value.trim().is_empty() {
                    Err("请输入项目名称".into())
                } else {
                    Ok(())
                }
            })
            .open(window, cx, move |value, w, cx| {
                let value = value.trim().to_string();
                if owner
                    .update(cx, |this, cx| {
                        let updated =
                            this.projects.iter().map(|p| p.updated).max().unwrap_or(0) + 1;
                        if let Some(i) = id {
                            this.projects[i].name = value;
                            this.projects[i].updated = updated;
                        } else {
                            this.projects.push(Project {
                                name: value,
                                kind: 0,
                                status: status_select(Status::Active, w, cx),
                                star: false,
                                archived: false,
                                updated,
                            });
                            this.go(Page::Projects, w, cx);
                        }
                        this.sort = Sort::Recent;
                        this.descending = false;
                        this.current = 0;
                        cx.notify();
                    })
                    .is_err()
                {
                    return true;
                }
                w.push_notification(Notification::success("已保存到本次会话"), cx);
                true
            });
    }

    pub(super) fn library(&self, size_class: SizeClass, cx: &mut Context<Self>) -> Div {
        let ui = cx.qoder();
        let compact = size_class.is_compact();
        let narrow = !size_class.is_expanded();
        let ids = self.filtered(cx);
        let max_page = ids.len().saturating_sub(1) / PAGE;
        let current = self.current.min(max_page);
        let mut page = column().gap(px(if compact { 14. } else { 20. })).child(
            row()
                .justify_between()
                .child(title(self.page.title()))
                .child(
                    ui.button("create", Variant::Primary, Size::Medium)
                        .accessibility_label("新建项目")
                        .child(icon("plus"))
                        .when(!compact, |b| b.child("新建项目"))
                        .on_click(cx.listener(|this, _, w, cx| this.edit(None, w, cx))),
                ),
        );
        if self.page == Page::Projects {
            let mut pins = if compact {
                column().gap(px(10.))
            } else {
                row().gap(px(14.))
            };
            let mut has_pins = false;
            for (count, (id, project)) in self
                .projects
                .iter()
                .enumerate()
                .filter(|(_, p)| p.star && !p.archived)
                .take(if compact { 2 } else { 3 })
                .enumerate()
            {
                let name = project.name.clone();
                let art = img(self.images[count].clone())
                    .object_fit(ObjectFit::Cover)
                    .rounded_t(px(11.))
                    .w_full()
                    .h(px(if compact {
                        60.
                    } else if narrow {
                        68.
                    } else {
                        92.
                    }))
                    .when(ui.is_dark(), |art| art.opacity(0.78));
                pins = pins.child(
                    ui.button(("pin", id), Variant::Outline, Size::Medium)
                        .flex_col()
                        .when(!compact, |b| b.flex_1())
                        .when(compact, |b| b.w_full())
                        .min_w_0()
                        .gap_0()
                        .px_0()
                        .rounded(px(12.))
                        .overflow_hidden()
                        .h_auto()
                        .accessibility_label(name.clone())
                        .child(art)
                        .child(
                            row()
                                .w_full()
                                .p(px(13.))
                                .gap(px(10.))
                                .child(marker(ui, project.kind, true))
                                .child(
                                    column()
                                        .flex_1()
                                        .min_w_0()
                                        .gap(px(3.))
                                        .child(
                                            div()
                                                .truncate()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .child(name),
                                        )
                                        .child(
                                            div()
                                                .text_color(ui.subtle())
                                                .text_size(px(11.))
                                                .child(CATEGORIES[project.kind].0),
                                        ),
                                )
                                .child(
                                    icon("star-filled")
                                        .text_color(ui.role("warning"))
                                        .size(px(14.)),
                                ),
                        )
                        .on_click(cx.listener(move |this, _, w, cx| this.edit(Some(id), w, cx))),
                );
                has_pins = true;
            }
            if has_pins {
                page = page.child(pins)
            }
        }
        let mut table = ui.card().child(
            ui.table_header()
                .when(compact, |h| h.px(px(10.)).gap(px(8.)))
                .child(
                    ui.button("order", Variant::Ghost, Size::Small)
                        .px_0()
                        .justify_start()
                        .flex_1()
                        .min_w_0()
                        .text_color(ui.subtle())
                        .accessibility_label("排序 · 项目名称或最近修改")
                        .child("项目名称")
                        .child(
                            icon(match (self.sort, self.descending) {
                                (Sort::Name, true) => "arrow-down",
                                (Sort::Name, false) => "arrow-up",
                                _ => "history",
                            })
                            .size(px(13.)),
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            (this.sort, this.descending) = match (this.sort, this.descending) {
                                (Sort::Recent, _) => (Sort::Name, false),
                                (Sort::Name, false) => (Sort::Name, true),
                                (Sort::Name, true) => (Sort::Recent, false),
                            };
                            this.current = 0;
                            cx.notify()
                        })),
                )
                .when(!compact, |h| h.child(div().w(px(110.)).child("分类")))
                .child(div().w(px(if compact { 82. } else { 110. })).child("状态"))
                .child(
                    div()
                        .w(px(if compact { 60. } else { 64. }))
                        .text_right()
                        .child("操作"),
                ),
        );
        if ids.is_empty() {
            table = table.child(ui.empty("search", "没有匹配的项目", "试试其他关键词或状态"));
        }
        for &i in ids.iter().skip(current * PAGE).take(PAGE) {
            let p = &self.projects[i];
            table = table.child(
                ui.table_row()
                    .when(compact, |r| r.px(px(10.)).gap(px(8.)))
                    .when(self.dense, |r| r.h(px(34.)))
                    .child(
                        ui.button(("edit", i), Variant::Ghost, Size::Medium)
                            .px_0()
                            .gap(px(if compact { 6. } else { 10. }))
                            .justify_start()
                            .min_w_0()
                            .flex_1()
                            .accessibility_label(p.name.clone())
                            .child(marker(ui, p.kind, false))
                            .child(div().truncate().child(p.name.clone()))
                            .on_click(cx.listener(move |this, _, w, cx| this.edit(Some(i), w, cx))),
                    )
                    .when(!compact, |r| {
                        r.child(
                            div()
                                .w(px(110.))
                                .text_color(ui.subtle())
                                .child(CATEGORIES[p.kind].0),
                        )
                    })
                    .child(
                        div().w(px(if compact { 82. } else { 110. })).child(
                            ui.select(("state", i), &p.status, format!("{}的状态", p.name))
                                .bg(gpui_kit::transparent_black())
                                .border_color(gpui_kit::transparent_black())
                                .px_0()
                                .w(px(if compact { 78. } else { 84. }))
                                .menu_width(px(130.)),
                        ),
                    )
                    .child(
                        row()
                            .gap(px(if compact { 2. } else { 8. }))
                            .child(
                                ui.icon_button(
                                    ("star", i),
                                    "star-filled",
                                    if p.star { "取消收藏" } else { "收藏" },
                                )
                                .text_color(ui.role(if p.star {
                                    "warning"
                                } else {
                                    "text-quaternary"
                                }))
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.projects[i].star = !this.projects[i].star;
                                        cx.notify()
                                    },
                                )),
                            )
                            .child(
                                ui.icon_button(
                                    ("archive", i),
                                    if p.archived { "history" } else { "archive" },
                                    if p.archived { "恢复" } else { "归档" },
                                )
                                .text_color(ui.subtle())
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.projects[i].archived = !this.projects[i].archived;
                                        cx.notify()
                                    },
                                )),
                            ),
                    ),
            );
        }
        let start = if ids.is_empty() {
            0
        } else {
            current * PAGE + 1
        };
        let search_controls = row()
            .gap(px(8.))
            .when(compact, |r| r.w_full())
            .child(
                div()
                    .when(compact, |d| d.flex_1().min_w_0())
                    .when(!compact, |d| d.w(px(204.)))
                    .child(ui.search_input("query", &self.query, "搜索项目")),
            )
            .child(
                div().w(px(112.)).flex_shrink_0().child(
                    ui.select("filter", &self.filter, "筛选项目状态")
                        .menu_width(px(130.)),
                ),
            );
        let header_bar = if compact {
            column()
                .gap(px(8.))
                .child(label(if self.page == Page::Projects {
                    "全部项目"
                } else {
                    "项目列表"
                }))
                .child(search_controls)
                .id("project-search-row")
        } else {
            row()
                .justify_between()
                .child(label(if self.page == Page::Projects {
                    "全部项目"
                } else {
                    "项目列表"
                }))
                .child(search_controls)
                .id("project-search-row")
        };
        page.child(
            column().gap(px(12.)).child(header_bar).child(table).child(
                row()
                    .justify_between()
                    .text_size(px(12.))
                    .text_color(ui.subtle())
                    .child(format!(
                        "{start}–{} / {}",
                        ids.len().min((current + 1) * PAGE),
                        ids.len()
                    ))
                    .child(
                        row()
                            .gap(px(6.))
                            .child(
                                ui.icon_button("previous", "chevron-left", "上一页")
                                    .disabled(current == 0)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.current = current.saturating_sub(1);
                                        cx.notify()
                                    })),
                            )
                            .child(
                                ui.icon_button("next", "chevron-right", "下一页")
                                    .disabled(current >= max_page)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.current = current + 1;
                                        cx.notify()
                                    })),
                            ),
                    ),
            ),
        )
    }
}
