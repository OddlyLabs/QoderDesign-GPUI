//! A standalone native component explorer. All demo data lives in memory.
mod catalog;
mod collections;
mod content;
mod data;
mod feedback;
mod fields;
mod library;
mod messages;
mod navigation;
mod screenshots;
mod tools;
mod workspace;

use gpui_kit::{
    AppContext, Bounds, Context, Div, Entity, Focusable, FontWeight, Image, ImageFormat,
    InputPreference, Modifiers, ScrollHandle, Subscription, Window, WindowBounds, WindowOptions,
    component::{
        Placement, WindowExt,
        dialog::{DialogAction, DialogClose, DialogFooter},
        input::{InputEvent, InputState, TextareaState},
        notification::Notification,
        slider::{SliderEvent, SliderState},
    },
    div,
    prelude::*,
    px, size,
};
use library::{Project, Sort, Status, StatusSelect};
use qoder_design_gpui::{
    DockAppearance, DockEvent, DockOrientation, DockState, QTheme, QThemeExt, SegmentedSize, Size,
    SizeClass, SwitchSize, Variant, column, icon, row,
};
use std::{cell::Cell, rc::Rc, sync::Arc};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Projects,
    Stars,
    Archive,
    Notes,
    Controls,
    Themes,
    Icons,
}
impl Page {
    const ALL: [(Self, &'static str, &'static str); 7] = [
        (Self::Projects, "layout-grid", "项目库"),
        (Self::Stars, "star-filled", "我的收藏"),
        (Self::Archive, "archive", "已归档"),
        (Self::Notes, "book-2", "随手记"),
        (Self::Controls, "adjustments", "组件目录"),
        (Self::Themes, "palette", "主题与颜色"),
        (Self::Icons, "grid-dots", "图标库"),
    ];
    const COMPACT_DOCK: [(Self, &'static str, &'static str); 3] = [
        (Self::Projects, "layout-grid", "项目"),
        (Self::Notes, "book-2", "随手记"),
        (Self::Controls, "adjustments", "组件"),
    ];
    fn title(self) -> &'static str {
        Self::ALL[self as usize].2
    }
}

struct Studio {
    _shortcuts: Subscription,
    dock: Entity<DockState>,
    page_scroll: ScrollHandle,
    page: Page,
    projects: Vec<Project>,
    images: [Arc<Image>; 3],
    query: Entity<InputState>,
    icon_query: Entity<InputState>,
    color_query: Entity<InputState>,
    sort: Sort,
    descending: bool,
    filter: StatusSelect,
    current: usize,
    note: Entity<TextareaState>,
    notes: Vec<String>,
    demo: Entity<InputState>,
    section: catalog::Section,
    history: gpui_kit::component::history::History<catalog::Section>,
    tools: tools::Tools,
    workspace: workspace::Workspace,
    collections: collections::Collections,
    fields: fields::Fields,
    data: data::Data,
    feedback: feedback::Feedback,
    navigation: navigation::Navigation,
    content: content::Content,
    messages: messages::Messages,
    sync: bool,
    dense: bool,
    slider: Entity<SliderState>,
}

fn title(s: impl Into<gpui_kit::SharedString>) -> Div {
    div()
        .text_size(px(22.))
        .line_height(px(32.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(s.into())
}
fn label(s: impl Into<gpui_kit::SharedString>) -> Div {
    div()
        .text_size(px(14.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(s.into())
}

impl Studio {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut history = gpui_kit::component::history::History::new().max_entries(64);
        history.push(catalog::Section::Basic);
        let query = cx.new(|cx| InputState::new(window, cx).placeholder("搜索项目"));
        let icon_query = cx.new(|cx| InputState::new(window, cx).placeholder("搜索图标名称"));
        let color_query =
            cx.new(|cx| InputState::new(window, cx).placeholder("搜索颜色名称或色值"));
        let demo = cx.new(|cx| InputState::new(window, cx).placeholder("输入项目名称"));
        let slider = cx.new(|_| {
            SliderState::new()
                .min(0.)
                .max(100.)
                .step(1.)
                .default_value(64.)
        });
        let note = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(3)
                .placeholder("今天有什么新发现？")
        });
        cx.subscribe(&query, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.current = 0;
                cx.notify();
            }
        })
        .detach();
        for field in [&icon_query, &color_query] {
            cx.subscribe(field, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            })
            .detach();
        }
        cx.subscribe(&slider, |_, _, _: &SliderEvent, cx| cx.notify())
            .detach();
        cx.subscribe(&note, |_, _, _: &InputEvent, cx| cx.notify())
            .detach();
        let dock = cx.new(DockState::new);
        cx.subscribe(&dock, |_, _, _: &DockEvent, cx| cx.notify())
            .detach();
        let images = [
            include_bytes!("art/pine.webp").as_slice(),
            include_bytes!("art/ridge.webp"),
            include_bytes!("art/lake.webp"),
        ]
        .map(|data| Arc::new(Image::from_bytes(ImageFormat::Webp, data.to_vec())));
        Self {
            _shortcuts: Self::bind_shortcuts(window, cx),
            dock,
            page_scroll: ScrollHandle::new(),
            page: Page::Projects,
            projects: library::seed(window, cx),
            images,
            query,
            icon_query,
            color_query,
            sort: Sort::Recent,
            descending: false,
            filter: library::status_select(Status::All, window, cx),
            current: 0,
            note,
            notes: vec![],
            demo,
            section: catalog::Section::Basic,
            history,
            tools: tools::Tools::new(window, cx),
            workspace: workspace::Workspace::new(window, cx),
            collections: collections::Collections::new(window, cx),
            fields: fields::Fields::new(window, cx),
            data: data::Data::new(window, cx),
            feedback: feedback::Feedback::new(window, cx),
            navigation: navigation::Navigation::default(),
            content: content::Content::new(window, cx),
            messages: messages::Messages::new(window, cx),
            sync: true,
            dense: false,
            slider,
        }
    }

    fn bind_shortcuts(window: &Window, cx: &mut Context<Self>) -> Subscription {
        let handle = window.window_handle();
        let owner = cx.weak_entity();
        // Handle Find even when no control has keyboard focus. Leave text
        // composition, other windows and the modal editor to their own bindings.
        cx.intercept_keystrokes(move |event, w, cx| {
            let key = &event.keystroke;
            if w.window_handle() != handle
                || event.input_preference == InputPreference::CharacterInput
                || key.modifiers != Modifiers::secondary_key(cx)
                || !matches!(key.key.as_str(), "f" | "n")
                || w.has_active_dialog(cx)
            {
                return;
            }
            let _ = owner.update(cx, |this, cx| {
                let field = match this.page {
                    Page::Projects | Page::Stars | Page::Archive => &this.query,
                    Page::Themes => &this.color_query,
                    Page::Icons => &this.icon_query,
                    Page::Controls | Page::Notes => return,
                };
                if key.key == "f" {
                    field.focus_handle(cx).focus(w, cx);
                    field.update(cx, |state, cx| state.select_all(w, cx));
                    let bounds = field.read(cx).input_bounds().dilate(px(12.));
                    let viewport = this.page_scroll.bounds();
                    if bounds.top() < viewport.top() || bounds.bottom() > viewport.bottom() {
                        let mut offset = this.page_scroll.offset();
                        offset.y += viewport.top() - bounds.top();
                        this.page_scroll.set_offset(offset);
                        w.refresh();
                    }
                } else if matches!(this.page, Page::Projects | Page::Stars | Page::Archive) {
                    this.edit(None, w, cx);
                } else {
                    return;
                }
                cx.stop_propagation();
            });
        })
    }

    fn go(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        self.page_scroll.set_offset(Default::default());
        self.page = page;
        self.current = 0;
        self.filter.update(cx, |state, cx| {
            state.set_selected_value(&Status::All, window, cx);
        });
        self.query.update(cx, |s, cx| s.set_value("", window, cx));
        cx.notify();
    }
    fn open_dock_guide(dock: Entity<DockState>, window: &mut Window, cx: &mut gpui_kit::App) {
        const STEPS: [(&str, &str, &str); 3] = [
            (
                "拆分 Dock",
                "点一下横杠，导航留在上方，用量和头像回到底部",
                "link",
            ),
            (
                "调整 Dock 大小",
                "按住横杠左右拖动，调整 Dock 大小",
                "ruler-measure",
            ),
            (
                "移动 Dock",
                "按住头像上下拖动，沿左侧栏移动整条 Dock",
                "grip-vertical",
            ),
        ];
        let step = Rc::new(Cell::new(0usize));
        window.open_dialog(cx, move |dialog, _, cx| {
            let ui = cx.qoder();
            let current = step.get();
            let (heading, hint, glyph) = STEPS[current];
            let is_last = current == STEPS.len() - 1;
            let step_next = step.clone();
            let step_dots = step.clone();
            let dock_hide = dock.clone();
            dialog
                .centered()
                .w(px(360.))
                .title("Dock 操作指南")
                .child(
                    column()
                        .gap(px(14.))
                        .child(
                            row()
                                .justify_center()
                                .h(px(108.))
                                .rounded(px(12.))
                                .bg(ui.role("bg-layout"))
                                .border_1()
                                .border_color(ui.border())
                                .gap(px(12.))
                                .child(
                                    row()
                                        .size(px(40.))
                                        .rounded(px(12.))
                                        .justify_center()
                                        .bg(ui.role("primary-bg"))
                                        .text_color(ui.role("primary-text"))
                                        .child(icon(glyph).size(px(20.))),
                                )
                                .child(
                                    column().gap(px(3.)).child(label(heading)).child(
                                        div()
                                            .text_size(px(12.))
                                            .text_color(ui.subtle())
                                            .child(format!("第 {} / 3 步", current + 1)),
                                    ),
                                ),
                        )
                        .child(
                            row()
                                .justify_center()
                                .gap(px(6.))
                                .children((0..STEPS.len()).map(move |i| {
                                    let step_pick = step_dots.clone();
                                    ui.button(("guide-step", i), Variant::Ghost, Size::Small)
                                        .size(px(20.))
                                        .px_0()
                                        .rounded_full()
                                        .accessibility_label(STEPS[i].0)
                                        .child(div().size(px(6.)).rounded_full().bg(
                                            if i == current {
                                                ui.primary()
                                            } else {
                                                ui.border()
                                            },
                                        ))
                                        .on_click(move |_, w, _| {
                                            step_pick.set(i);
                                            w.refresh();
                                        })
                                })),
                        )
                        .child(
                            column()
                                .gap(px(4.))
                                .child(label(heading))
                                .child(div().text_color(ui.subtle()).child(hint)),
                        ),
                )
                .footer(
                    DialogFooter::new()
                        .child(
                            DialogClose::new().child(
                                ui.button("guide-hide", Variant::Ghost, Size::Medium)
                                    .accessibility_label("不再展示")
                                    .text_color(ui.subtle())
                                    .child("不再展示")
                                    .on_click(move |_, _, cx| {
                                        dock_hide.update(cx, |s, cx| s.hide_guide(cx));
                                    }),
                            ),
                        )
                        .child(DialogAction::new().child(ui.primary_button(
                            "guide-next",
                            if is_last { "我知道了" } else { "下一个" },
                        ))),
                )
                .on_ok(move |_, w, _| {
                    let cur = step_next.get();
                    if cur + 1 < STEPS.len() {
                        step_next.set(cur + 1);
                        w.refresh();
                        false
                    } else {
                        true
                    }
                })
        });
    }

    fn open_dock_settings(dock: Entity<DockState>, window: &mut Window, cx: &mut gpui_kit::App) {
        let placement = if SizeClass::of(window).is_compact() {
            Placement::Bottom
        } else {
            Placement::Right
        };
        window.open_sheet_at(placement, cx, move |sheet, _, cx| {
            let ui = cx.qoder();
            let snap = dock.read(cx);
            let joined = snap.is_joined();
            let width = snap.width().round() as i32;
            let auto_hide = snap.is_auto_hide();
            let appearance = snap.appearance();

            let dock_join = dock.clone();
            let dock_smaller = dock.clone();
            let dock_larger = dock.clone();
            let dock_reset = dock.clone();
            let dock_hide = dock.clone();
            let dock_guide = dock.clone();

            let dock_appearance = dock.clone();
            let appearance_row = ui
                .segmented("dock-appearance", appearance as usize)
                .size(SegmentedSize::Small)
                .fill(true)
                .items(["跟随主题", "亮色", "暗色"])
                .on_change(move |ix, _, cx| {
                    let mode = match *ix {
                        1 => DockAppearance::Light,
                        2 => DockAppearance::Dark,
                        _ => DockAppearance::FollowTheme,
                    };
                    dock_appearance.update(cx, |s, cx| s.set_appearance(mode, cx));
                });

            ui.sheet(sheet)
                .title("侧边导航坞")
                .size(px(340.))
                .resizable(false)
                .child(
                    column()
                        .p(px(16.))
                        .gap(px(18.))
                        .child(
                            row()
                                .justify_between()
                                .child(column().gap(px(2.)).child(label("合并为整条 Dock")).child(
                                    div().text_size(px(12.)).text_color(ui.subtle()).child(
                                        if joined {
                                            "点横杠拆分 · 拖横杠调大小 · 拖头像上下移"
                                        } else {
                                            "当前已拆分：导航在上方，用量和头像在底部"
                                        },
                                    ),
                                ))
                                .child(
                                    ui.switch(
                                        "dock-joined-switch",
                                        "合并 Dock",
                                        SwitchSize::Medium,
                                        joined,
                                    )
                                    .on_change(
                                        move |v, _, _, cx| {
                                            dock_join.update(cx, |s, cx| s.set_joined(v, cx));
                                        },
                                    ),
                                ),
                        )
                        .child(
                            column()
                                .gap(px(8.))
                                .child(
                                    row().justify_between().child(label("Dock 大小")).child(
                                        div()
                                            .text_size(px(12.))
                                            .text_color(ui.subtle())
                                            .child(format!("{width} px (36–48)")),
                                    ),
                                )
                                .child(
                                    row()
                                        .gap(px(8.))
                                        .child(
                                            ui.button(
                                                "dock-width-dec",
                                                Variant::Outline,
                                                Size::Small,
                                            )
                                            .accessibility_label("缩小 Dock")
                                            .disabled(width <= DockState::MIN_WIDTH as i32)
                                            .child(icon("minus"))
                                            .on_click(
                                                move |_, _, cx| {
                                                    dock_smaller.update(cx, |s, cx| {
                                                        s.step_width(-DockState::WIDTH_STEP, cx)
                                                    });
                                                },
                                            ),
                                        )
                                        .child(
                                            ui.button(
                                                "dock-width-inc",
                                                Variant::Outline,
                                                Size::Small,
                                            )
                                            .accessibility_label("放大 Dock")
                                            .disabled(width >= DockState::MAX_WIDTH as i32)
                                            .child(icon("plus"))
                                            .on_click(
                                                move |_, _, cx| {
                                                    dock_larger.update(cx, |s, cx| {
                                                        s.step_width(DockState::WIDTH_STEP, cx)
                                                    });
                                                },
                                            ),
                                        )
                                        .child(
                                            ui.button(
                                                "dock-width-reset",
                                                Variant::Ghost,
                                                Size::Small,
                                            )
                                            .accessibility_label("恢复默认宽度")
                                            .child("复位")
                                            .on_click(
                                                move |_, _, cx| {
                                                    dock_reset
                                                        .update(cx, |s, cx| s.reset_width(cx));
                                                },
                                            ),
                                        ),
                                ),
                        )
                        .child(
                            column()
                                .gap(px(8.))
                                .child(label("侧边导航坞样式"))
                                .child(appearance_row),
                        )
                        .child(
                            row()
                                .justify_between()
                                .child(
                                    column().gap(px(2.)).child(label("自动隐藏为圆点")).child(
                                        div()
                                            .text_size(px(12.))
                                            .text_color(ui.subtle())
                                            .child("收起为贴边圆点胶囊，点击可重新展开"),
                                    ),
                                )
                                .child(
                                    ui.switch(
                                        "dock-autohide-switch",
                                        "自动隐藏",
                                        SwitchSize::Medium,
                                        auto_hide,
                                    )
                                    .on_change(
                                        move |v, _, _, cx| {
                                            dock_hide.update(cx, |s, cx| s.set_auto_hide(v, cx));
                                        },
                                    ),
                                ),
                        )
                        .child(
                            ui.button("open-dock-guide", Variant::Outline, Size::Medium)
                                .w_full()
                                .accessibility_label("查看 Dock 操作指南")
                                .child(icon("bulb"))
                                .child("查看 Dock 操作指南")
                                .on_click(move |_, w, cx| {
                                    w.close_sheet(cx);
                                    dock_guide.update(cx, |s, cx| s.show_guide(cx));
                                    Self::open_dock_guide(dock_guide.clone(), w, cx);
                                }),
                        ),
                )
        });
    }

    fn open_more_sheet(&self, window: &mut Window, cx: &mut Context<Self>) {
        let owner = cx.weak_entity();
        let dock = self.dock.clone();
        let active = self.page;
        window.open_sheet_at(Placement::Bottom, cx, move |sheet, _, cx| {
            let ui = cx.qoder();
            let mut list = column().gap(px(4.)).p(px(12.));
            for (page, glyph, name) in Page::ALL {
                let owner = owner.clone();
                list = list.child(
                    ui.nav_item(("sheet-nav", page as usize), glyph, name, active == page)
                        .h(px(44.))
                        .on_click(move |_, w, cx| {
                            w.close_sheet(cx);
                            let _ = owner.update(cx, |this, cx| this.go(page, w, cx));
                        }),
                );
            }
            let dock_settings = dock.clone();
            list = list.child(
                ui.nav_item("sheet-dock-settings", "settings", "导航坞样式与设置", false)
                    .h(px(44.))
                    .on_click(move |_, w, cx| {
                        w.close_sheet(cx);
                        Self::open_dock_settings(dock_settings.clone(), w, cx);
                    }),
            );
            ui.sheet(sheet)
                .title("全部页面")
                .size(px(490.))
                .resizable(false)
                .child(list)
        });
    }

    fn floating_dock(&self, size_class: SizeClass, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = cx.qoder();
        let orientation = size_class.dock_orientation();
        let dock_snap = self.dock.read(cx);
        let scale = dock_snap.scale();
        let joined = dock_snap.is_joined();
        let guide_visible = joined && !dock_snap.is_guide_hidden();
        let dock_ui = ui.dock_palette(dock_snap.appearance());

        match orientation {
            DockOrientation::Vertical => {
                let mut nav_items = Vec::new();
                nav_items.push(
                    dock_ui
                        .scaled_dock_action("dock-create", "plus", "新建项目", scale)
                        .on_click(cx.listener(|this, _, w, cx| this.edit(None, w, cx)))
                        .into_any_element(),
                );
                for (page, glyph, name) in Page::ALL {
                    if page == Page::Controls {
                        nav_items.push(dock_ui.dock_divider(orientation).into_any_element());
                    }
                    // On Medium windows the dock is the primary navigation target,
                    // so keep the canonical ("nav", page) IDs on its items.
                    let key = if size_class.is_medium() {
                        ("nav", page as usize)
                    } else {
                        ("dock", page as usize)
                    };
                    nav_items.push(
                        dock_ui
                            .scaled_dock_item(key, glyph, name, self.page == page, scale)
                            .on_click(cx.listener(move |this, _, w, cx| this.go(page, w, cx)))
                            .into_any_element(),
                    );
                }

                let mut account_items = Vec::new();
                if guide_visible {
                    let dock_for_guide = self.dock.clone();
                    account_items.push(
                        dock_ui
                            .scaled_dock_item("dock-guide", "bulb", "Dock 操作指南", false, scale)
                            .text_color(dock_ui.role("warning"))
                            .on_click(move |_, w, cx| {
                                Self::open_dock_guide(dock_for_guide.clone(), w, cx);
                            })
                            .into_any_element(),
                    );
                }
                let total_projects = self.projects.len();
                let total_notes = self.notes.len();
                account_items.push(
                    dock_ui
                        .scaled_dock_item("dock-usage", "bolt", "本次会话用量", false, scale)
                        .on_click(move |_, w, cx| {
                            w.push_notification(
                                Notification::info(format!(
                                    "本次会话：{total_projects} 个项目 · {total_notes} 条笔记"
                                )),
                                cx,
                            );
                        })
                        .into_any_element(),
                );
                let dock_for_avatar_split = self.dock.clone();
                let dock_for_avatar_joined = self.dock.clone();
                account_items.push(
                    ui.dock_avatar(
                        &self.dock,
                        "dock-avatar",
                        "林",
                        "账号与导航坞设置",
                        cx,
                        move |w, cx| {
                            Self::open_dock_settings(dock_for_avatar_split.clone(), w, cx);
                        },
                    )
                    .into_any_element(),
                );

                ui.split_dock("floating-dock", &self.dock)
                    .navigation_children(nav_items)
                    .account_children(account_items)
                    .dots(Page::ALL.len(), Some(self.page as usize))
                    .on_avatar_click(move |w, cx| {
                        Self::open_dock_settings(dock_for_avatar_joined.clone(), w, cx);
                    })
                    .into_any_element()
            }
            DockOrientation::Horizontal => {
                let mut dock = dock_ui.floating_dock(orientation).id("floating-dock");
                let is_overflow_active = matches!(
                    self.page,
                    Page::Stars | Page::Archive | Page::Themes | Page::Icons
                );
                for (i, (page, glyph, name)) in Page::COMPACT_DOCK.into_iter().enumerate() {
                    if i == 2 {
                        dock = dock.child(
                            dock_ui
                                .dock_action("dock-create", "plus", "新建项目", orientation)
                                .on_click(cx.listener(|this, _, w, cx| this.edit(None, w, cx))),
                        );
                    }
                    dock = dock.child(
                        dock_ui
                            .dock_item(
                                ("nav", page as usize),
                                glyph,
                                name,
                                self.page == page,
                                orientation,
                            )
                            .on_click(cx.listener(move |this, _, w, cx| this.go(page, w, cx))),
                    );
                }
                dock.child(
                    dock_ui
                        .dock_item("dock-more", "dots", "更多", is_overflow_active, orientation)
                        .on_click(cx.listener(|this, _, w, cx| this.open_more_sheet(w, cx))),
                )
                .into_any_element()
            }
        }
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> Div {
        let ui = cx.qoder();
        let mut side = column()
            .h_full()
            .flex_shrink_0()
            .w(px(204.))
            .px(px(8.))
            .py(px(12.))
            .gap(px(3.));
        side = side.child(
            row()
                .h(px(38.))
                .px(px(8.))
                .gap(px(8.))
                .mb(px(14.))
                .child(
                    icon("layers-intersect")
                        .text_color(ui.primary())
                        .size(px(24.)),
                )
                .child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(17.))
                        .child("松间 Studio"),
                ),
        );
        for (page, glyph, name) in Page::ALL {
            if page == Page::Controls {
                side = side
                    .child(
                        div()
                            .mx(px(8.))
                            .my(px(12.))
                            .border_t_1()
                            .border_color(ui.border()),
                    )
                    .child(
                        div()
                            .px(px(10.))
                            .mb(px(5.))
                            .text_size(px(12.))
                            .text_color(ui.subtle())
                            .child("设计系统"),
                    );
            }
            let item = ui.nav_item(("nav", page as usize), glyph, name, self.page == page);
            side =
                side.child(item.on_click(cx.listener(move |this, _, w, cx| this.go(page, w, cx))));
        }
        let dock = self.dock.clone();
        side.child(div().flex_1()).child(
            ui.button("sidebar-dock-prefs", Variant::Ghost, Size::Small)
                .w_full()
                .justify_start()
                .px(px(8.))
                .text_color(ui.subtle())
                .accessibility_label("侧边导航坞设置")
                .child(icon("settings").size(px(14.)))
                .child("导航坞 · 本次会话")
                .on_click(move |_, w, cx| Self::open_dock_settings(dock.clone(), w, cx)),
        )
    }
}

impl Render for Studio {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = cx.qoder();
        let size_class = SizeClass::of(window);
        let body = match self.page {
            Page::Projects | Page::Stars | Page::Archive => self.library(size_class, cx),
            Page::Notes => self.notes(cx),
            Page::Controls => self.controls(cx),
            Page::Themes => self.themes(window, cx),
            Page::Icons => self.icons(cx),
        };
        let toolbar = ui
            .toolbar()
            .h(px(if size_class.is_compact() { 48. } else { 46. }))
            .px(px(if size_class.is_compact() { 14. } else { 16. }))
            .child(
                row()
                    .gap(px(8.))
                    .min_w_0()
                    .text_color(ui.subtle())
                    .when(!size_class.is_compact(), |r| {
                        r.child(icon("window-maximize"))
                            .child("个人工作区")
                            .child(icon("chevron-right").size(px(12.)))
                    })
                    .when(size_class.is_compact(), |r| {
                        r.child(
                            icon("layers-intersect")
                                .text_color(ui.primary())
                                .size(px(18.)),
                        )
                    })
                    .child(
                        div()
                            .text_color(ui.text())
                            .font_weight(if size_class.is_compact() {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .truncate()
                            .child(self.page.title()),
                    ),
            )
            .child(
                row()
                    .gap(px(6.))
                    .flex_shrink_0()
                    .child(
                        ui.button("themes", Variant::Ghost, Size::Medium)
                            .accessibility_label("主题与颜色")
                            .child(div().size(px(9.)).rounded_full().bg(ui.primary()))
                            .when(!size_class.is_compact(), |b| b.child(ui.source().label))
                            .on_click(cx.listener(|this, _, w, cx| this.go(Page::Themes, w, cx))),
                    )
                    .child(
                        ui.icon_button(
                            "mode",
                            if ui.is_dark() { "sun" } else { "moon" },
                            "切换明暗模式",
                        )
                        .on_click(move |_, _, cx| ui.toggled().apply(cx)),
                    ),
            );
        let scroll = column()
            .id(("page", self.page as usize))
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.page_scroll)
            .child(
                column()
                    .w_full()
                    .flex_shrink_0()
                    .px(size_class.content_padding_x())
                    .py(px(if size_class.is_compact() { 16. } else { 26. }))
                    .child(body),
            );
        let content = if size_class.is_compact() {
            column().size_full().child(toolbar).child(scroll)
        } else {
            ui.panel().child(toolbar).child(scroll)
        };
        let sidebar = size_class
            .is_expanded()
            .then(|| self.sidebar(cx).into_any_element());
        ui.adaptive_shell(
            size_class,
            self.floating_dock(size_class, cx),
            sidebar,
            content,
        )
    }
}

fn main() {
    let theme = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "forest-light".into());
    if theme == "--screenshots" {
        screenshots::run();
        return;
    }
    let Some(ui) = QTheme::native(&theme) else {
        eprintln!("Unknown theme {theme}");
        std::process::exit(2);
    };
    qoder_design_gpui::application().run(move |cx| {
        qoder_design_gpui::init(cx, ui);
        gpui_kit::component::set_locale("zh-CN");
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, size(px(1180.), px(780.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(360.), px(540.))),
            app_id: Some("io.oddlylabs.qoder-design-studio".into()),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |w, cx| {
            w.set_window_title("松间 Studio · Qoder Design GPUI");
            cx.new(|cx| Studio::new(w, cx))
        })
        .detach_and_log_err(cx);
    });
}

#[cfg(test)]
mod tests;
