use super::*;
use gpui_kit::{
    ObjectFit,
    component::{
        carousel::{CarouselContent, CarouselEvent, CarouselItem, CarouselState},
        dock::{DockArea, DockLayout, DockPlacement},
        grid_layout::{GridArea, GridItem, GridLayoutState},
        sidebar::{SidebarMenu, SidebarMenuItem, SidebarToggleButton},
    },
    img, rems,
};
use qoder_design_gpui::{DockPanel, SegmentedSize};

#[derive(Clone, Copy, PartialEq)]
enum View {
    Album,
    Grid,
    Dock,
}

const SCENES: [&str; 3] = ["松林步道", "山脊日出", "湖畔倒影"];

fn areas() -> [GridArea; 3] {
    [
        GridArea::new("pine").col_span(6).row_span(2).min_span(3, 1),
        GridArea::new("ridge").col(6).col_span(6).min_span(3, 1),
        GridArea::new("lake")
            .col(6)
            .row(1)
            .col_span(6)
            .min_span(3, 1),
    ]
}

pub(super) struct Workspace {
    selected: View,
    collapsed: bool,
    album: Entity<CarouselState>,
    grid: Entity<GridLayoutState>,
    dock: Entity<DockArea>,
}

impl Workspace {
    pub(super) fn new(w: &mut Window, cx: &mut Context<Studio>) -> Self {
        let album = cx.new(|_| CarouselState::new(SCENES.len()).with_looping(true));
        cx.subscribe(&album, |_, _, _: &CarouselEvent, cx| cx.notify())
            .detach();
        let grid = cx.new(|cx| GridLayoutState::new(cx).cols(12).default_areas(areas()));
        let ui = cx.qoder();
        let (dock, _) = ui.dock_area("album-dock", None, w, cx);
        dock.update(cx, |area, cx| {
            let albums = DockLayout::tabs()
                .panel_view(dock_list_panel("底片", "photo", &SCENES, cx), cx)
                .panel_view(dock_list_panel("精选", "star-filled", &[SCENES[0]], cx), cx);
            area.set_center(albums, w, cx);
            let info = dock_list_panel(
                "拍摄记录",
                "file-text",
                &["晴 · 南坡", "雾 · 林间", "阴 · 西岸"],
                cx,
            );
            area.set_dock(
                DockPlacement::Right,
                DockLayout::tabs().panel_view(info, cx),
                w,
                cx,
            );
            area.set_dock_size(DockPlacement::Right, px(174.), w, cx);
        });
        Self {
            selected: View::Album,
            collapsed: false,
            album,
            grid,
            dock,
        }
    }

    pub(super) fn render(&self, images: &[Arc<Image>; 3], cx: &mut Context<Studio>) -> Div {
        let ui = cx.qoder();
        let toggle = SidebarToggleButton::new()
            .collapsed(self.collapsed)
            .accessibility_label(if self.collapsed {
                "展开布局导航"
            } else {
                "收起布局导航"
            })
            .on_click(cx.listener(|this, _, _, cx| {
                this.workspace.collapsed = !this.workspace.collapsed;
                cx.notify();
            }));
        let menu = SidebarMenu::new().children(
            [
                (View::Album, "相册", "book-2"),
                (View::Grid, "网格", "layout-grid"),
                (View::Dock, "停靠", "window-maximize"),
            ]
            .into_iter()
            .map(|(view, name, glyph)| {
                SidebarMenuItem::new(name)
                    .id(name)
                    .icon(icon(glyph))
                    .active(view == self.selected)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.workspace.selected = view;
                        cx.notify();
                    }))
            }),
        );
        let side = ui
            .sidebar("layout-sidebar", self.collapsed)
            .w(px(122.))
            .header(toggle)
            .child(menu);
        let body = match self.selected {
            View::Album => self.album_view(images, cx),
            View::Grid => self.grid_view(images, cx),
            View::Dock => self.dock_view(cx),
        };
        let chrome = row()
            .h(px(38.))
            .px(px(10.))
            .justify_between()
            .border_b_1()
            .border_color(ui.border())
            .bg(ui.role("bg-layout"))
            .child(
                ui.workbench_controls("workspace-chrome")
                    .sidebar_open(!self.collapsed)
                    .sidebar_shortcut("Ctrl+B")
                    .on_toggle_sidebar(cx.listener(|this, _, _, cx| {
                        this.workspace.collapsed = !this.workspace.collapsed;
                        cx.notify();
                    }))
                    .can_back(self.selected != View::Album)
                    .can_forward(self.selected != View::Dock)
                    .on_back(cx.listener(|this, _, _, cx| {
                        this.workspace.selected = match this.workspace.selected {
                            View::Dock => View::Grid,
                            View::Grid | View::Album => View::Album,
                        };
                        cx.notify();
                    }))
                    .on_forward(cx.listener(|this, _, _, cx| {
                        this.workspace.selected = match this.workspace.selected {
                            View::Album => View::Grid,
                            View::Grid | View::Dock => View::Dock,
                        };
                        cx.notify();
                    })),
            )
            .child(
                ui.segmented("workspace-mode", self.selected as usize)
                    .size(SegmentedSize::Small)
                    .items(["相册", "网格", "停靠"])
                    .on_change(cx.listener(|this, ix, _, cx| {
                        this.workspace.selected = match *ix {
                            1 => View::Grid,
                            2 => View::Dock,
                            _ => View::Album,
                        };
                        cx.notify();
                    })),
            );
        column()
            .h(px(428.))
            .w_full()
            .border_1()
            .border_color(ui.border())
            .rounded(px(8.))
            .overflow_hidden()
            .child(chrome)
            .child(
                row()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(side)
                    .child(body.flex_1().min_w_0().h_full()),
            )
    }

    fn album_view(&self, images: &[Arc<Image>; 3], cx: &mut Context<Studio>) -> Div {
        let ui = cx.qoder();
        let selected = self.album.read(cx).selected_index().unwrap_or_default();
        let slides =
            CarouselContent::new(&self.album)
                .h(px(246.))
                .children(images.iter().enumerate().map(|(i, image)| {
                    CarouselItem::new(("scene", i), i, &self.album)
                        .accessibility_label(SCENES[i])
                        .child(
                            img(image.clone())
                                .object_fit(ObjectFit::Cover)
                                .size_full()
                                .rounded(px(8.)),
                        )
                }));
        let carousel = ui
            .carousel("album", &self.album, "山林采集")
            .w_full()
            .h(px(246.))
            .child(slides);
        let arrow = |next: bool| {
            let (id, name, text) = if next {
                ("album-next", "chevron-right", "下一张")
            } else {
                ("album-previous", "chevron-left", "上一张")
            };
            ui.icon_button(id, name, text)
                .on_click(cx.listener(move |app, _, w, cx| {
                    app.workspace.album.update(cx, |album, cx| {
                        if next {
                            album.select_next(cx);
                        } else {
                            album.select_previous(cx);
                        }
                        album.focus_handle(cx).focus(w, cx);
                    });
                }))
        };
        column()
            .justify_center()
            .px(px(14.))
            .gap(px(18.))
            .child(
                row()
                    .w_full()
                    .min_w_0()
                    .gap(px(10.))
                    .child(arrow(false))
                    .child(div().min_w_0().flex_1().overflow_hidden().child(carousel))
                    .child(arrow(true)),
            )
            .child(
                row()
                    .px(px(46.))
                    .justify_between()
                    .child(label(SCENES[selected]))
                    .child(ui.live_region(
                        "album-index",
                        format!("{} / {}", selected + 1, SCENES.len()),
                    )),
            )
    }

    fn grid_view(&self, images: &[Arc<Image>; 3], cx: &mut Context<Studio>) -> Div {
        let ui = cx.qoder();
        let locked = !self.grid.read(cx).is_draggable();
        let grid = ui
            .grid_layout("scene-grid", &self.grid, cx)
            .accessibility_label("相册排版")
            .row_height(rems(8.))
            .items(areas().into_iter().enumerate().map(|(i, area)| {
                GridItem::new(area.id)
                    .accessibility_label(SCENES[i])
                    .rounded(px(8.))
                    .bg(ui.role("bg-layout"))
                    .overflow_hidden()
                    .child(
                        img(images[i].clone())
                            .object_fit(ObjectFit::Cover)
                            .size_full(),
                    )
            }));
        column()
            .p(px(14.))
            .gap(px(12.))
            .child(
                row()
                    .justify_between()
                    .child(
                        ui.checkbox("layout-locked", "锁定布局", locked)
                            .on_change(cx.listener(|this, locked: &bool, _, cx| {
                                this.workspace.grid.update(cx, |s, cx| {
                                    s.set_draggable(!*locked, cx);
                                    s.set_resizable(!*locked, cx);
                                });
                                cx.notify();
                            })),
                    )
                    .child(
                        ui.button("reset-grid", Variant::Outline, Size::Medium)
                            .child("复位")
                            .accessibility_label("复位网格")
                            .disabled(locked)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.workspace
                                    .grid
                                    .update(cx, |s, cx| s.set_areas(areas(), cx));
                            })),
                    ),
            )
            .child(ui.scroll_y(
                "grid-scroll",
                div().flex_1().min_h_0().p(px(4.)).child(grid),
            ))
    }

    fn dock_view(&self, cx: &mut Context<Studio>) -> Div {
        let ui = cx.qoder();
        let dock = self.dock.clone();
        column()
            .child(
                row()
                    .p(px(10.))
                    .justify_between()
                    .child(label("素材管理"))
                    .child(
                        ui.button("toggle-records", Variant::Outline, Size::Medium)
                            .child("拍摄记录")
                            .accessibility_label("切换拍摄记录")
                            .on_click(move |_, w, cx| {
                                dock.update(cx, |area, cx| {
                                    area.toggle_dock(DockPlacement::Right, w, cx)
                                })
                            }),
                    ),
            )
            .child(div().flex_1().min_h_0().child(self.dock.clone()))
    }
}

fn dock_list_panel(
    name: &'static str,
    glyph: &'static str,
    labels: &'static [&'static str],
    cx: &mut gpui_kit::App,
) -> std::sync::Arc<dyn gpui_kit::component::dock::BasePanelView> {
    DockPanel::builder(name, name)
        .icon(glyph)
        .closable(false)
        .handle(cx, move |ui, _, cx| {
            let focus = cx.focus_handle();
            ui.scroll_y(
                name,
                column()
                    .size_full()
                    .track_focus(&focus)
                    .p(px(10.))
                    .children((0..labels.len() * 6).map(|i| {
                        row()
                            .h(px(34.))
                            .flex_shrink_0()
                            .gap(px(10.))
                            .border_b_1()
                            .border_color(ui.border())
                            .child(div().text_color(ui.subtle()).child(format!("{:02}", i + 1)))
                            .child(labels[i % labels.len()])
                    })),
            )
            .into_any_element()
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::studio_with_view;
    use gpui_kit::{TestAppContext, test::TestWindowExt};

    #[gpui_kit::test]
    fn workspace_carousel_and_sidebar_keep_selection(cx: &mut TestAppContext) {
        let (handle, view) = studio_with_view(cx, 720.);
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            w.click(("nav", Page::Controls as usize), cx);
            view.update(cx, |s, cx| {
                s.section = catalog::Section::Workspace;
                cx.notify();
            });
            w.render_frame(cx);
            let album = view.read(cx).workspace.album.clone();
            album.focus_handle(cx).focus(w, cx);
            w.render_frame(cx);
            w.press("right", cx);
            assert_eq!(album.read(cx).selected_index(), Some(1));
            w.press("home", cx);
            assert_eq!(album.read(cx).selected_index(), Some(0));
            w.click("album-next", cx);
            assert_eq!(album.read(cx).selected_index(), Some(1));
            w.click("album-previous", cx);
            assert_eq!(album.read(cx).selected_index(), Some(0));
            w.click("collapse", cx);
            assert!(view.read(cx).workspace.collapsed);
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn workspace_grid_lock_and_dock_toggle(cx: &mut TestAppContext) {
        let (handle, view) = studio_with_view(cx, 720.);
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            w.click(("nav", Page::Controls as usize), cx);
            view.update(cx, |s, cx| {
                s.section = catalog::Section::Workspace;
                s.workspace.selected = View::Grid;
                cx.notify();
            });
            w.render_frame(cx);
            w.click("layout-locked", cx);
            let grid = view.read(cx).workspace.grid.clone();
            assert!(!grid.read(cx).is_draggable() && !grid.read(cx).is_resizable());
            assert_eq!(w.find("reset-grid").disabled(), Some(true));
            w.click("layout-locked", cx);
            assert!(grid.read(cx).is_draggable() && grid.read(cx).is_resizable());
            let mut modified = areas();
            modified[0].col_span = 4;
            grid.update(cx, |s, cx| s.set_areas(modified, cx));
            w.render_frame(cx);
            assert_eq!(grid.read(cx).areas()[0].col_span, 4);
            w.click("reset-grid", cx);
            assert_eq!(grid.read(cx).areas(), &areas());
            view.update(cx, |s, cx| {
                s.workspace.selected = View::Dock;
                cx.notify();
            });
            w.render_frame(cx);
            let dock = view.read(cx).workspace.dock.clone();
            let open = dock.read(cx).is_dock_open(DockPlacement::Right);
            w.click("toggle-records", cx);
            assert_ne!(dock.read(cx).is_dock_open(DockPlacement::Right), open);
        })
        .unwrap();
    }
}
