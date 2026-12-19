use crate::{QTheme, icon, row, theme::dp};
use gpui_kit::{
    ElementId, Entity, SharedString,
    component::{
        chart::{
            AreaChart, BarChart, CandlestickChart, LineChart, PieChart, RadarChart, SankeyChart,
        },
        list::ListItem,
        pagination::Pagination,
        plot::shape::SankeyLink,
        table::{DataTable, TableDelegate, TableState},
        tree::{Tree, TreeState},
    },
    div,
    prelude::*,
    px,
};

impl QTheme {
    /// Native virtualized table. Set the height on its parent. Sorting and column
    /// moves are delegated to the model so custom value types keep their semantics.
    pub fn data_table<D: TableDelegate>(
        self,
        state: &Entity<TableState<D>>,
        label: impl Into<SharedString>,
    ) -> DataTable<D> {
        DataTable::new(state)
            .accessibility_label(label)
            .header_row_height(dp(36))
            .bordered(true)
            .stripe(true)
            .fixed_cols_border(true)
    }

    /// One-based page numbers. Empty collections display a single inactive page.
    pub fn pagination(self, id: impl Into<ElementId>, page: usize, total: usize) -> Pagination {
        let total = total.max(1);
        Pagination::new(id)
            .total_pages(total)
            .current_page(page.clamp(1, total))
            .text_color(self.text())
    }

    /// Native tree navigation with Qoder disclosure icons. Give the parent a height.
    pub fn tree(self, state: &Entity<TreeState>) -> Tree {
        Tree::new(state, move |ix, entry, selected, _, _| {
            let label = entry.item().label.clone();
            let disclosure = div()
                .size(px(14.))
                .flex_shrink_0()
                .when(entry.is_folder(), |el| {
                    el.child(
                        icon(if entry.is_expanded() {
                            "chevron-down"
                        } else {
                            "chevron-right"
                        })
                        .size(px(14.)),
                    )
                });
            ListItem::new(("tree-item", ix))
                .accessibility_label(label.clone())
                .disabled(entry.is_disabled())
                .selected(selected)
                .child(
                    row()
                        .pl(px(14. * entry.depth() as f32))
                        .gap(px(6.))
                        .min_w_0()
                        .text_color(if selected {
                            self.primary()
                        } else {
                            self.text()
                        })
                        .child(disclosure)
                        .child(div().truncate().child(label)),
                )
        })
    }

    /// A named series with categorical labels. The caller supplies the data and
    /// a stable element id so multiple charts can keep independent hover state.
    pub fn line_chart<T: 'static>(
        self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        data: impl IntoIterator<Item = T>,
        x: impl Fn(&T) -> SharedString + 'static,
        y: impl Fn(&T) -> f64 + 'static,
    ) -> LineChart<T, SharedString, f64> {
        let name = name.into();
        LineChart::new(data)
            .id(id)
            .accessibility_label(name.clone())
            .name(name)
            .x(x)
            .y(y)
            .stroke(self.primary())
            .dot()
            .grid(true)
            .y_axis(true)
            .interactive(true)
    }

    pub fn bar_chart<T: 'static>(
        self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        data: impl IntoIterator<Item = T>,
        band: impl Fn(&T) -> SharedString + 'static,
        value: impl Fn(&T) -> f64 + 'static,
    ) -> BarChart<T, SharedString, f64> {
        let name = name.into();
        BarChart::new(data)
            .id(id)
            .accessibility_label(name.clone())
            .name(name)
            .band(band)
            .value(value)
            .fill(move |_, _, _, _| self.primary())
            .grid(true)
            .value_axis(true)
            .interactive(true)
    }

    pub fn area_chart<T: 'static>(
        self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        data: impl IntoIterator<Item = T>,
        x: impl Fn(&T) -> SharedString + 'static,
        y: impl Fn(&T) -> f64 + 'static,
    ) -> AreaChart<T, SharedString, f64> {
        let name = name.into();
        AreaChart::new(data)
            .id(id)
            .name(name.clone())
            .accessibility_label(name)
            .x(x)
            .y(y)
            .grid(true)
            .y_axis(true)
            .stroke(self.primary())
            .fill(self.primary().opacity(0.18))
            .interactive(true)
    }

    /// The caller chooses each slice color with `color`.
    pub fn pie_chart<T: 'static>(
        self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        data: impl IntoIterator<Item = T>,
        label: impl Fn(&T) -> SharedString + 'static,
        value: impl Fn(&T) -> f32 + 'static,
    ) -> PieChart<T> {
        let name = name.into();
        PieChart::new(data)
            .id(id)
            .name(name.clone())
            .accessibility_label(name)
            .label(label)
            .value(value)
            .label_color(self.text())
            .interactive(true)
    }

    pub fn radar_chart<T: 'static>(
        self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        data: impl IntoIterator<Item = T>,
        label: impl Fn(&T) -> SharedString + 'static,
        value: impl Fn(&T) -> f64 + 'static,
    ) -> RadarChart<T, f64> {
        let name = name.into();
        RadarChart::new(data)
            .id(id)
            .name(name.clone())
            .accessibility_label(name)
            .label(label)
            .value(value)
            .grid(true)
            .stroke(self.primary())
            .fill(self.primary().opacity(0.2))
            .label_color(self.text())
            .interactive(true)
    }

    /// Configure `x`, `open`, `high`, `low` and `close` on the builder.
    pub fn candlestick_chart<T: 'static>(
        self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        data: impl IntoIterator<Item = T>,
    ) -> CandlestickChart<T, SharedString, f64> {
        CandlestickChart::new(data)
            .id(id)
            .accessibility_label(name)
            .grid(true)
            .bullish(self.role("success"))
            .bearish(self.role("error"))
            .interactive(true)
    }

    /// Link endpoints are zero-based node indices.
    pub fn sankey_chart<T: 'static>(
        self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        nodes: impl IntoIterator<Item = T>,
        links: impl IntoIterator<Item = SankeyLink>,
    ) -> SankeyChart<T> {
        SankeyChart::new(nodes, links)
            .id(id)
            .accessibility_label(name)
            .node_corner_radius(dp(3))
            .node_color(move |_| self.primary())
            .link_opacity(0.32)
            .interactive(true)
    }
}
