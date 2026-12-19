use crate::{QTheme, theme::dp};
use gpui_kit::{
    App, Context, ElementId, Entity, IntoElement, ParentElement, Pixels, Render, SharedString,
    Size, Styled, Window,
    component::{
        VirtualList,
        button::Button,
        list::{List, ListDelegate, ListItem, ListState},
        native_menu::NativeMenu,
        searchable_list::SearchableListItem,
        v_virtual_list,
    },
};
use std::{ops::Range, rc::Rc};

impl QTheme {
    /// Render a delegate-backed list. Enable the search field on the persistent
    /// [`ListState`] and set its placeholder with [`List::search_placeholder`].
    pub fn list<D: ListDelegate>(self, state: &Entity<ListState<D>>) -> List<D> {
        List::new(state).p(dp(4)).text_color(self.text())
    }

    /// A named row for lists and virtualized views. Supply its visible content with `child`.
    pub fn list_item(self, id: impl Into<ElementId>, label: impl Into<SharedString>) -> ListItem {
        ListItem::new(id)
            .accessibility_label(label)
            .w_full()
            .text_color(self.text())
            .rounded(dp(6))
    }

    /// Reuse a searchable item's display and match highlighting in a [`ListDelegate`].
    pub fn searchable_list_item(
        self,
        id: impl Into<ElementId>,
        item: &impl SearchableListItem,
        query: &str,
        window: &mut Window,
        cx: &mut App,
    ) -> ListItem {
        let row = self.list_item(id, item.title()).disabled(item.disabled());
        if query.is_empty() {
            row.child(item.render(window, cx))
        } else {
            row.child(item.render_highlighted(query, window, cx))
        }
    }

    /// Create only visible rows. Keep sizes and a `VirtualListScrollHandle` on the view
    /// so scrolling and variable row heights survive rerenders.
    pub fn virtual_list<V: Render, R: IntoElement>(
        self,
        view: Entity<V>,
        id: impl Into<ElementId>,
        sizes: Rc<Vec<Size<Pixels>>>,
        rows: impl Fn(&mut V, Range<usize>, &mut Window, &mut Context<V>) -> Vec<R> + 'static,
    ) -> VirtualList {
        v_virtual_list(view, id, sizes, rows)
            .size_full()
            .text_color(self.text())
    }

    /// Open a platform menu at the trigger. Handle the menu actions on a focused
    /// ancestor or focus the intended target in `build` before returning the menu.
    pub fn native_menu_button(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        build: impl Fn(&mut Window, &mut App) -> NativeMenu + 'static,
    ) -> Button {
        self.menu_button(id, label)
            .on_click(move |event, window, cx| build(window, cx).show(event.position(), window, cx))
    }
}
