use super::*;
use gpui_kit::{
    App, FocusHandle, Pixels, ScrollStrategy, SharedString, Task,
    component::{
        IndexPath, VirtualListScrollHandle,
        list::{ListDelegate, ListEvent, ListItem, ListState},
        native_menu::NativeMenu,
        searchable_list::{SearchableListDelegate, SearchableListItem, SearchableVec},
    },
};
use qoder_design_gpui::SelectOption;
use std::rc::Rc;

gpui_kit::actions!(collections, [FirstPhoto, LastPhoto]);

const COUNT: usize = 4096;
const SCENES: [&str; 4] = ["松林", "山脊", "湖畔", "河谷"];

fn photo_name(index: usize) -> SharedString {
    format!("{} · {:04}", SCENES[index % SCENES.len()], index + 1).into()
}

struct Photos {
    matches: SearchableVec<SelectOption<usize>>,
    query: String,
}

impl ListDelegate for Photos {
    type Item = ListItem;

    fn perform_search(
        &mut self,
        query: &str,
        w: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Task<()> {
        self.query = query.to_owned();
        self.matches.perform_search(query, w, cx)
    }

    fn items_count(&self, _: usize, _: &App) -> usize {
        self.matches.items_count(0)
    }

    fn item_accessibility_label(&self, ix: IndexPath, _: &App) -> Option<SharedString> {
        Some(self.matches.item(ix)?.title())
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        w: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<ListItem> {
        let item = self.matches.item(ix)?;
        Some(
            cx.qoder()
                .searchable_list_item(("photo-match", *item.value()), item, &self.query, w, cx)
                .h(px(34.)),
        )
    }

    fn render_empty(
        &mut self,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> impl IntoElement {
        div()
            .p(px(12.))
            .text_color(cx.qoder().subtle())
            .child("没有匹配的照片")
    }

    fn set_selected_index(
        &mut self,
        _: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
        // ListState owns the highlighted row. Only Confirm commits a photo.
    }
}

pub(super) struct Collections {
    results: Entity<ListState<Photos>>,
    selected: usize,
    scroll: VirtualListScrollHandle,
    sizes: Rc<Vec<gpui_kit::Size<Pixels>>>,
    menu_focus: FocusHandle,
}

impl Collections {
    pub(super) fn new(w: &mut Window, cx: &mut Context<Studio>) -> Self {
        let items = (0..COUNT)
            .map(|i| SelectOption::new(i, photo_name(i)))
            .collect::<Vec<_>>();
        let results = cx.new(|cx| {
            let photos = Photos {
                matches: SearchableVec::new(items),
                query: String::new(),
            };
            let mut state = ListState::new(photos, w, cx).searchable(true);
            state.set_selected_index(Some(IndexPath::new(0)), w, cx);
            state
        });
        cx.subscribe(&results, |this, list, event: &ListEvent, cx| {
            if let ListEvent::Confirm(ix) = event
                && let Some(item) = list.read(cx).delegate().matches.item(*ix)
            {
                let index = *item.value();
                this.collections.selected = index;
                this.collections
                    .scroll
                    .scroll_to_item(index, ScrollStrategy::Center);
                cx.notify();
            }
        })
        .detach();
        Self {
            results,
            selected: 0,
            scroll: VirtualListScrollHandle::new(),
            sizes: Rc::new(
                (0..COUNT)
                    .map(|i| size(px(0.), px(if i % 8 == 0 { 48. } else { 34. })))
                    .collect(),
            ),
            menu_focus: cx.focus_handle(),
        }
    }

    fn select(&mut self, index: usize, w: &mut Window, cx: &mut Context<Studio>) {
        self.selected = index;
        self.scroll.scroll_to_item(index, ScrollStrategy::Top);
        self.results.update(cx, |list, cx| {
            // A filtered result has its own row index. Clear the filter only
            // when the requested photo is outside the result set.
            let ix = list.delegate().matches.position(&index).unwrap_or_else(|| {
                list.set_query("", w, cx);
                IndexPath::new(index)
            });
            list.set_selected_index(Some(ix), w, cx);
            list.scroll_to_selected_item(w, cx);
            cx.notify();
        });
        cx.notify();
    }

    fn menu(selected: usize) -> NativeMenu {
        NativeMenu::new()
            .menu_with_check("第一张", selected == 0, Box::new(FirstPhoto))
            .menu_with_check("最后一张", selected == COUNT - 1, Box::new(LastPhoto))
    }

    pub(super) fn render(&self, cx: &mut Context<Studio>) -> Div {
        let ui = cx.qoder();
        let focus = self.menu_focus.clone();
        let selected = self.selected;
        let menu = ui.native_menu_button("photo-jump", "定位", move |w, cx| {
            focus.focus(w, cx);
            Self::menu(selected)
        });
        let all = ui
            .virtual_list(
                cx.entity(),
                "photo-archive",
                self.sizes.clone(),
                |app, range, _, cx| {
                    let ui = cx.qoder();
                    range
                        .map(|i| {
                            let name = photo_name(i);
                            ui.list_item(("photo", i), name.clone())
                                .h(app.collections.sizes[i].height)
                                .selected(i == app.collections.selected)
                                .child(row().justify_between().child(name).when(
                                    i % 8 == 0,
                                    |row| {
                                        row.child(
                                            div()
                                                .text_color(ui.subtle())
                                                .child(format!("卷 {}", i / 8 + 1)),
                                        )
                                    },
                                ))
                                .on_click(cx.listener(move |app, _, w, cx| {
                                    app.collections.select(i, w, cx)
                                }))
                        })
                        .collect()
                },
            )
            .track_scroll(&self.scroll);
        column()
            .track_focus(&self.menu_focus)
            .on_action(cx.listener(|app, _: &FirstPhoto, w, cx| app.collections.select(0, w, cx)))
            .on_action(
                cx.listener(|app, _: &LastPhoto, w, cx| app.collections.select(COUNT - 1, w, cx)),
            )
            .gap(px(12.))
            .child(
                row()
                    .justify_between()
                    .child(label(format!("底片库 · {COUNT} 张")))
                    .child(
                        row()
                            .gap(px(10.))
                            .child(ui.live_region(
                                "photo-selection",
                                format!("已选 {}", photo_name(selected)),
                            ))
                            .child(menu),
                    ),
            )
            .child(
                row()
                    .h(px(370.))
                    .border_1()
                    .border_color(ui.border())
                    .rounded(px(8.))
                    .overflow_hidden()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .border_r_1()
                            .border_color(ui.border())
                            .child(
                                ui.list(&self.results)
                                    .search_placeholder("搜索场景或编号")
                                    .size_full(),
                            ),
                    )
                    .child(div().flex_1().min_w_0().h_full().p(px(4.)).child(all)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::studio_with_view;
    use gpui_kit::{TestAppContext, test::TestWindowExt};

    fn open(w: &mut Window, view: &Entity<Studio>, cx: &mut App) {
        w.render_frame(cx);
        w.click(("nav", Page::Controls as usize), cx);
        view.update(cx, |app, cx| {
            app.show_section(catalog::Section::Collections, cx)
        });
        w.render_frame(cx);
        assert!(w.find(("photo", 0usize)).visible());
        assert!(w.try_find(("photo", COUNT - 1)).is_none());
    }

    #[gpui_kit::test]
    fn collections_search_preserves_photo_identity(cx: &mut TestAppContext) {
        let (handle, view) = studio_with_view(cx, 720.);
        cx.update_window(handle.into(), |_, w, cx| {
            open(w, &view, cx);
            let list = view.read(cx).collections.results.clone();
            list.update(cx, |state, cx| state.set_query("9999", w, cx));
            w.render_frame(cx);
            assert_eq!(list.read(cx).selected_index(), None);
            list.update(cx, |state, cx| state.set_query("2048", w, cx));
            w.render_frame(cx);
            assert_eq!(list.read(cx).delegate().items_count(0, cx), 1);
            w.click(("photo-match", 2047usize), cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            assert_eq!(view.read(cx).collections.selected, 2047);
            assert!(w.find(("photo", 2047usize)).visible());
            w.click(("photo", 2048usize), cx);
            let state = &view.read(cx).collections;
            assert_eq!(state.selected, 2048);
            let list = state.results.read(cx);
            assert!(list.delegate().query.is_empty());
            assert_eq!(list.selected_index(), Some(IndexPath::new(2048)));
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn collections_native_menu_actions_jump_through_archive(cx: &mut TestAppContext) {
        let (handle, view) = studio_with_view(cx, 720.);
        cx.update_window(handle.into(), |_, w, cx| {
            open(w, &view, cx);
            assert!(!Collections::menu(0).is_empty());
            view.read(cx).collections.menu_focus.clone().focus(w, cx);
            w.render_frame(cx);
            w.dispatch_action(Box::new(LastPhoto), cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            assert_eq!(view.read(cx).collections.selected, COUNT - 1);
            assert!(w.find(("photo", COUNT - 1)).visible());
            w.dispatch_action(Box::new(FirstPhoto), cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            assert_eq!(view.read(cx).collections.selected, 0);
            assert!(w.find(("photo", 0usize)).visible());
        })
        .unwrap();
    }
}
