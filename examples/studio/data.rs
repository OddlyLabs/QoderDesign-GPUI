use super::*;
use gpui_kit::{
    App, SharedString,
    component::{
        plot::shape::SankeyLink,
        table::{Column, ColumnSort, TableDelegate, TableState},
        tree::{TreeItem, TreeState},
    },
};
use qoder_design_gpui::THEMES;
use std::cmp::Ordering;

const COLUMNS: [(&str, &str, f32); 7] = [
    ("theme", "主题", 174.),
    ("primary", "主色", 145.),
    ("red", "红", 100.),
    ("green", "绿", 100.),
    ("blue", "蓝", 100.),
    ("mode", "明暗", 110.),
    ("id", "标识", 180.),
];

struct PaletteTable {
    columns: Vec<Column>,
    rows: Vec<usize>,
}

impl PaletteTable {
    fn new() -> Self {
        let columns = COLUMNS
            .into_iter()
            .enumerate()
            .map(|(i, (key, title, width))| {
                let col = Column::new(key, title)
                    .width(px(width))
                    .min_width(px(78.))
                    .resizable(true)
                    .sortable();
                if i == 0 {
                    col.fixed_left().movable(false)
                } else {
                    col.movable(true)
                }
            })
            .collect();
        Self {
            columns,
            rows: (0..THEMES.len()).collect(),
        }
    }

    fn text(index: usize, key: &str) -> SharedString {
        let theme = &THEMES[index];
        let color = theme.color("primary").unwrap();
        match key {
            "theme" => theme.label.into(),
            "primary" => format!("#{:06x}", color.0 >> 8).into(),
            "red" => color.rgba()[0].to_string().into(),
            "green" => color.rgba()[1].to_string().into(),
            "blue" => color.rgba()[2].to_string().into(),
            "mode" => if theme.dark { "暗色" } else { "亮色" }.into(),
            _ => theme.id.into(),
        }
    }

    fn sort(&mut self, order: &[(SharedString, ColumnSort)]) {
        self.rows.sort_by(|&a, &b| {
            for (key, direction) in order {
                let channel = match key.as_ref() {
                    "red" => Some(0),
                    "green" => Some(1),
                    "blue" => Some(2),
                    _ => None,
                };
                let cmp = if let Some(i) = channel {
                    let channel = |n: usize| THEMES[n].color("primary").unwrap().rgba()[i];
                    channel(a).cmp(&channel(b))
                } else {
                    Self::text(a, key).as_ref().cmp(Self::text(b, key).as_ref())
                };
                if cmp != Ordering::Equal {
                    match direction {
                        ColumnSort::Ascending => return cmp,
                        ColumnSort::Descending => return cmp.reverse(),
                        ColumnSort::Default => continue,
                    }
                }
            }
            a.cmp(&b)
        });
    }
}

impl TableDelegate for PaletteTable {
    fn columns_count(&self, _: &App) -> usize {
        self.columns.len()
    }
    fn rows_count(&self, _: &App) -> usize {
        self.rows.len()
    }
    fn column(&self, col: usize, _: &App) -> Column {
        self.columns[col].clone()
    }
    fn perform_multi_sort(
        &mut self,
        order: &[(SharedString, ColumnSort)],
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) {
        self.sort(order);
    }
    fn move_column(
        &mut self,
        from: usize,
        to: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) {
        let col = self.columns.remove(from);
        self.columns.insert(to, col);
    }
    fn render_td(
        &mut self,
        row_ix: usize,
        col: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let index = self.rows[row_ix];
        let key = &self.columns[col].key;
        row()
            .gap(px(8.))
            .when(key.as_ref() == "primary", |el| {
                el.child(
                    div()
                        .size(px(14.))
                        .rounded(px(4.))
                        .bg(qoder_design_gpui::color(
                            THEMES[index].color("primary").unwrap(),
                        )),
                )
            })
            .child(div().truncate().child(Self::text(index, key)))
    }
    fn cell_label(&self, row: usize, col: usize, _: &App) -> Option<SharedString> {
        Some(Self::text(self.rows[row], &self.columns[col].key))
    }
    fn cell_text(&self, row: usize, col: usize, cx: &App) -> String {
        self.cell_label(row, col, cx).unwrap().to_string()
    }
    fn row_label(&self, row: usize, _: &App) -> Option<SharedString> {
        Some(THEMES[self.rows[row]].label.into())
    }
}

pub(super) struct Data {
    table: Entity<TableState<PaletteTable>>,
    tree: Entity<TreeState>,
    week: usize,
    chart: usize,
}

impl Data {
    pub(super) fn new(w: &mut Window, cx: &mut Context<Studio>) -> Self {
        let table = cx.new(|cx| {
            TableState::new(PaletteTable::new(), w, cx)
                .col_resizable(true)
                .col_movable(true)
                .sortable(true)
                .multi_sort(true)
                .cell_selectable(true)
        });
        let tree = cx.new(|cx| {
            TreeState::new(cx).items(vec![
                TreeItem::new("workspace", "工作区")
                    .expanded(true)
                    .child(TreeItem::new("design", "设计"))
                    .child(TreeItem::new("code", "研发"))
                    .child(TreeItem::new("docs", "文档")),
            ])
        });
        cx.observe(&tree, |_, _, cx| cx.notify()).detach();
        Self {
            table,
            tree,
            week: 1,
            chart: 0,
        }
    }

    pub(super) fn table(&self, cx: &mut Context<Studio>) -> Div {
        let ui = cx.qoder();
        column().gap(px(16.)).child(label("主题主色对照")).child(
            div()
                .h(px(390.))
                .w_full()
                .min_w_0()
                .child(ui.data_table(&self.table, "主题主色对照")),
        )
    }

    pub(super) fn charts(&self, cx: &mut Context<Studio>) -> Div {
        let ui = cx.qoder();
        let selected = self.tree.read(cx).selected_item();
        let series = selected.map_or("workspace", |item| item.id.as_ref());
        let group = selected.map_or("工作区", |item| item.label.as_ref());
        let count = |day: usize, team: usize| {
            ((day * (team + 2) + team * 7 + self.week * (team + 1)) % 13 + 1) as f64
        };
        let points = ["一", "二", "三", "四", "五", "六", "日"]
            .into_iter()
            .enumerate()
            .map(|(day, name)| {
                (
                    name,
                    match series {
                        "design" => count(day, 0),
                        "code" => count(day, 1),
                        "docs" => count(day, 2),
                        _ => count(day, 0) + count(day, 1) + count(day, 2),
                    },
                )
            })
            .collect::<Vec<_>>();
        let mut sum = 0.;
        let cumulative = points
            .iter()
            .map(|&(name, value)| {
                sum += value;
                (name, sum)
            })
            .collect::<Vec<_>>();
        let tabs = ui
            .tabs("chart-tabs", self.chart)
            .segmented()
            .children(["趋势", "分布", "区间", "流向"])
            .on_click(cx.listener(|app, &index, _, cx| {
                app.data.chart = index;
                cx.notify();
            }));
        let plots = column().gap(px(10.));
        let plots = match self.chart {
            1 => {
                let colors = [
                    "primary",
                    "info",
                    "accent-teal",
                    "warning",
                    "accent-purple",
                    "success",
                    "error",
                ];
                let pie = ui
                    .pie_chart(
                        "share",
                        "每日占比",
                        points.iter().copied().enumerate(),
                        |(_, p)| p.0.into(),
                        |(_, p)| p.1 as f32,
                    )
                    .inner_radius_ratio(0.54)
                    .color(move |(i, _)| ui.role(colors[*i]));
                let radar = ui.radar_chart("radar", "每日分布", points, |p| p.0.into(), |p| p.1);
                plots
                    .child(label("每日占比"))
                    .child(div().w_full().h(px(166.)).child(pie))
                    .child(label("每日分布"))
                    .child(div().w_full().h(px(180.)).child(radar))
            }
            2 => {
                let area = ui.area_chart(
                    "workload",
                    "每日活动",
                    points.clone(),
                    |p| p.0.into(),
                    |p| p.1,
                );
                let mut previous = 12.;
                let ranges = points.into_iter().map(|(day, value)| {
                    let start = previous;
                    previous = value;
                    (day, start, value)
                });
                let candles = ui
                    .candlestick_chart("changes", "活动量变化", ranges)
                    .x(|p| p.0.into())
                    .open(|p| p.1)
                    .close(|p| p.2)
                    .high(|p| p.1.max(p.2))
                    .low(|p| p.1.min(p.2));
                plots
                    .child(label("每日活动"))
                    .child(div().w_full().h(px(165.)).child(area))
                    .child(label("相邻两日变化"))
                    .child(div().w_full().h(px(165.)).child(candles))
            }
            3 => {
                let weekdays: f64 = points[..5].iter().map(|p| p.1).sum();
                let weekend = sum - weekdays;
                let nodes = [
                    ("全部", "primary"),
                    ("工作日", "info"),
                    ("周末", "warning"),
                    ("已完成", "success"),
                    ("待核对", "accent-purple"),
                ];
                let links = [
                    SankeyLink::new(0, 1, weekdays),
                    SankeyLink::new(0, 2, weekend),
                    SankeyLink::new(1, 3, weekdays - 2.),
                    SankeyLink::new(1, 4, 2.),
                    SankeyLink::new(2, 3, weekend - 1.),
                    SankeyLink::new(2, 4, 1.),
                ];
                let chart = ui
                    .sankey_chart("flow", "活动去向", nodes, links)
                    .node_color(move |p| ui.role(p.1))
                    .node_label(|p| p.0.into());
                plots
                    .child(label("活动去向"))
                    .child(div().w_full().h(px(305.)).child(chart))
            }
            _ => {
                let line = ui.line_chart(
                    "cumulative",
                    "累计活动",
                    cumulative,
                    |p| p.0.into(),
                    |p| p.1,
                );
                let bars = ui.bar_chart("daily", "每日活动", points, |p| p.0.into(), |p| p.1);
                plots
                    .child(label("每日活动"))
                    .child(div().w_full().h(px(165.)).child(bars))
                    .child(label("累计活动"))
                    .child(div().w_full().h(px(165.)).child(line))
            }
        };
        row()
            .items_start()
            .gap(px(18.))
            .child(div().w(px(142.)).h(px(220.)).child(ui.tree(&self.tree)))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .gap(px(12.))
                    .child(
                        row()
                            .justify_between()
                            .child(label(format!("{group} · 第 {} 周", self.week)))
                            .child(ui.pagination("weeks", self.week, 4).on_click(cx.listener(
                                |this, page, _, cx| {
                                    this.data.week = *page;
                                    cx.notify();
                                },
                            ))),
                    )
                    .child(row().child(tabs))
                    .child(plots),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{TestAppContext, test::TestWindowExt};

    #[gpui_kit::test]
    fn chart_modes_render_at_minimum_width(cx: &mut TestAppContext) {
        let (handle, view) = crate::tests::studio_with_view(cx, 720.);
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            w.click(("nav", Page::Controls as usize), cx);
            w.within("catalog-tabs")
                .click(catalog::Section::Charts as usize, cx);
            for index in [1usize, 2, 3, 0] {
                w.within("chart-tabs").click(index, cx);
                assert_eq!(view.read(cx).data.chart, index);
            }
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn table_sorts_and_moves_cell_selection(cx: &mut TestAppContext) {
        let (handle, view) = crate::tests::studio_with_view(cx, 1180.);
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            w.click(("nav", Page::Controls as usize), cx);
            w.within("catalog-tabs")
                .click(catalog::Section::Table as usize, cx);
            let table = view.read(cx).data.table.clone();
            let original = table.read(cx).delegate().rows.clone();
            w.click(("icon-sort", 2usize), cx);
            assert_ne!(table.read(cx).delegate().rows, original);
            w.click(("icon-sort", 2usize), cx);
            w.click(("icon-sort", 2usize), cx);
            assert_eq!(table.read(cx).delegate().rows, original);
            w.click(("table-cell", 1u64), cx);
            assert_eq!(table.read(cx).selected_cell(), Some((0, 1)));
            w.press("down", cx);
            assert_eq!(table.read(cx).selected_cell(), Some((1, 1)));
        })
        .unwrap();
    }
    #[test]
    fn sort_by_mode_then_numeric_red_and_restore_original_order() {
        let mut model = PaletteTable::new();
        model.columns.swap(2, 3);
        model.sort(&[
            ("mode".into(), ColumnSort::Ascending),
            ("red".into(), ColumnSort::Descending),
        ]);
        let key = |i: usize| {
            (
                THEMES[i].dark,
                std::cmp::Reverse(THEMES[i].color("primary").unwrap().rgba()[0]),
            )
        };
        assert!(model.rows.windows(2).all(|p| key(p[0]) <= key(p[1])));
        model.sort(&[]);
        assert!(model.rows.into_iter().eq(0..THEMES.len()));
    }
}
