use super::*;
use gpui_kit::component::{
    IndexPath,
    calendar::{CalendarEvent, CalendarState},
    color_picker::ColorPickerState,
    combobox::{ComboboxEvent, ComboboxState},
    date_picker::{DatePickerEvent, DatePickerState},
    input::OtpState,
    time_field::{TimeFieldEvent, TimeFieldState},
};
use qoder_design_gpui::SelectOption;

type Labels = Vec<SelectOption<u8>>;

pub(super) struct Fields {
    priority: usize,
    rating: usize,
    quantity: Entity<InputState>,
    tags: Entity<ComboboxState<Labels>>,
    code: Entity<OtpState>,
    color: Entity<ColorPickerState>,
    calendar: Entity<CalendarState>,
    date: Entity<DatePickerState>,
    range: Entity<DatePickerState>,
    pub(super) time: Entity<TimeFieldState>,
}

impl Fields {
    pub(super) fn new(w: &mut Window, cx: &mut Context<Studio>) -> Self {
        let quantity = cx.new(|cx| {
            InputState::new(w, cx)
                .default_value("3")
                .min(1.)
                .max(12.)
                .step(1.)
                .validate(|s, _| s.is_empty() || matches!(s.parse::<u8>(), Ok(1..=12)))
        });
        let tags = cx.new(|cx| {
            ComboboxState::new(
                vec![
                    SelectOption::new(1, "设计"),
                    SelectOption::new(2, "研发"),
                    SelectOption::new(3, "文档"),
                    SelectOption::new(4, "归档").disabled(true),
                ],
                vec![IndexPath::new(0)],
                w,
                cx,
            )
            .multiple(true)
            .searchable(true)
        });
        cx.subscribe(&tags, |_, _, _: &ComboboxEvent<Labels>, cx| cx.notify())
            .detach();
        let code = cx.new(|cx| OtpState::new(6, w, cx).masked(true));
        let color = cx.new(|cx| ColorPickerState::new(w, cx).default_value(cx.qoder().primary()));
        let date = cx.new(|cx| DatePickerState::new(w, cx).date_format("%Y-%m-%d"));
        let range = cx.new(|cx| DatePickerState::range(w, cx).number_of_months(1));
        let time = cx.new(|cx| TimeFieldState::new(w, cx));
        let calendar = cx.new(|cx| CalendarState::new(w, cx));
        // Programmatic setters do not emit another selection event.
        cx.subscribe_in(
            &calendar,
            w,
            |this, _, &CalendarEvent::Selected(day), w, cx| {
                this.fields.date.update(cx, |s, cx| s.set_date(day, w, cx));
                cx.notify();
            },
        )
        .detach();
        cx.subscribe_in(
            &date,
            w,
            |this, _, DatePickerEvent::Change(value), w, cx| {
                this.fields
                    .calendar
                    .update(cx, |s, cx| s.set_date(value.date(), w, cx));
                cx.notify();
            },
        )
        .detach();
        cx.subscribe(&time, |_, _, _: &TimeFieldEvent, cx| cx.notify())
            .detach();
        Self {
            priority: 1,
            rating: 4,
            quantity,
            tags,
            code,
            color,
            calendar,
            date,
            range,
            time,
        }
    }

    pub(super) fn form(&self, cx: &mut Context<Studio>) -> Div {
        let ui = cx.qoder();
        let priority =
            ui.radio_group("priority", Some(self.priority))
                .children(["低", "普通", "紧急", "锁定"].into_iter().enumerate().map(
                    |(i, name)| {
                        ui.radio(("priority", i), name, self.priority == i)
                            .disabled(i == 3)
                    },
                ))
                .on_change(cx.listener(|this, index, _, cx| {
                    this.fields.priority = *index;
                    cx.notify();
                }));
        let tags = ui
            .combobox(&self.tags, "选择标签")
            .search_placeholder("搜索标签")
            .cleanable(true);
        let rating = ui
            .rating("score", self.rating)
            .on_click(cx.listener(|this, score, _, cx| {
                this.fields.rating = *score;
                cx.notify();
            }));
        let left = ui
            .form()
            .child(ui.field("优先级").child(priority))
            .child(
                ui.field(format!(
                    "项目标签 · {}",
                    self.tags.read(cx).selection().len()
                ))
                .child(tags),
            )
            .child(
                ui.field("迭代周数")
                    .child(ui.number_input(&self.quantity, "迭代周数")),
            )
            .child(
                ui.field("标记颜色")
                    .child(ui.color_select(&self.color, "标记颜色")),
            );
        let right = ui
            .form()
            .child(
                ui.field("项目评分").child(
                    row()
                        .gap(px(10.))
                        .child(rating)
                        .child(format!("{} / 5", self.rating)),
                ),
            )
            .child(ui.field("六位演示码").child(ui.otp_input(&self.code)))
            .child(
                ui.field("强调色")
                    .child(ui.color_picker(&self.color, "强调色")),
            );
        row()
            .items_start()
            .gap(px(32.))
            .child(column().flex_1().min_w_0().child(left))
            .child(column().flex_1().min_w_0().child(right))
    }

    pub(super) fn dates(&self, cx: &mut Context<Studio>) -> Div {
        let ui = cx.qoder();
        let selected = self
            .date
            .read(cx)
            .date()
            .format("%Y-%m-%d")
            .unwrap_or_else(|| "未安排".into());
        let fields = ui
            .form()
            .child(
                ui.field("交付日期")
                    .child(ui.date_picker(&self.date, "选择日期").cleanable(true)),
            )
            .child(ui.field("提醒时间").child(ui.time_field(&self.time)))
            .child(
                ui.field("迭代周期").child(
                    ui.date_picker(&self.range, "开始日期至结束日期")
                        .cleanable(true),
                ),
            );
        row()
            .items_start()
            .gap(px(32.))
            .child(
                column()
                    .gap(px(12.))
                    .child(label("交付日历"))
                    .child(ui.calendar(&self.calendar)),
            )
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .gap(px(18.))
                    .child(fields)
                    .child(label(format!(
                        "{}  ·  {}",
                        selected,
                        self.time.read(cx).time()
                    ))),
            )
    }
}
