use qoder_design_gpui::gpui::{Context, Window, WindowOptions, prelude::*, px};
use qoder_design_gpui::{QTheme, QThemeExt, SwitchSize, application, init};

struct Hello;
impl Render for Hello {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = cx.qoder();
        ui.shell()
            .justify_center()
            .gap(px(12.))
            .child(ui.source().label)
            .child(
                ui.switch("mode", "深色模式", SwitchSize::Medium, ui.is_dark())
                    .on_change(move |_, _, _, cx| ui.toggled().apply(cx)),
            )
            .child(
                ui.primary_button("done", "完成")
                    .on_click(|_, _, cx| cx.quit()),
            )
    }
}

fn main() {
    application().run(|cx| {
        init(cx, QTheme::default());
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        qoder_design_gpui::gpui::open_window(WindowOptions::default(), cx, |window, cx| {
            window.set_window_title("Qoder Design · Hello");
            cx.new(|_| Hello)
        })
        .detach_and_log_err(cx);
    });
}
