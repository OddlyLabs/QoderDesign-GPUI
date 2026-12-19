use super::*;
use gpui_kit::{
    SharedString,
    component::{
        diff::{DiffFile, DiffMode, DiffParseError, DiffState},
        input::EditorState,
        resizable::h_resizable,
    },
};
use qoder_design_gpui::Tone;
use similar::TextDiff;

const INITIAL: &str = "# 松间笔记\n\n记录沿途的草木与天气。\n\n## 采集计划\n\n- 山脊日出\n- 松林步道\n\n> 第一站，南坡观景台。\n";
const DRAFT: &str = "# 松间笔记\n\n记录沿途的**草木与天气**。\n\n## 采集计划\n\n- 山脊日出\n- 松林步道\n- 湖畔倒影\n\n> 第一站，南坡观景台。\n\n相册编号 `PINE-01`\n";
const PATH: &str = "notes.md";

pub(super) struct Content {
    editor: Entity<EditorState>,
    comparison: Entity<DiffState>,
    mode: Option<DiffMode>,
    error: Option<SharedString>,
}

fn compare(draft: &str) -> Result<Vec<DiffFile>, DiffParseError> {
    if draft == INITIAL {
        return Ok(vec![DiffFile::unchanged(PATH, draft)]);
    }
    let patch = TextDiff::from_lines(INITIAL, draft)
        .unified_diff()
        .header("a/notes.md", "b/notes.md")
        .to_string();
    DiffFile::parse(&patch)
}

impl Content {
    pub(super) fn new(w: &mut Window, cx: &mut Context<Studio>) -> Self {
        let editor = cx.new(|cx| {
            EditorState::new(w, cx)
                .language("markdown")
                .line_number(true)
                .soft_wrap(true)
                .default_value(DRAFT)
        });
        cx.subscribe(&editor, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        })
        .detach();
        Self {
            editor,
            comparison: cx.new(|cx| DiffState::new([], cx)),
            mode: None,
            error: None,
        }
    }

    fn set_mode(&mut self, mode: Option<DiffMode>, cx: &mut Context<Studio>) {
        // Reuse the parsed patch when alternating between the two diff views.
        if let Some(layout) = mode {
            if self.mode.is_none() {
                match compare(&self.editor.read(cx).value()) {
                    Ok(files) => {
                        self.error = None;
                        self.comparison.update(cx, |s, cx| s.set_files(files, cx));
                    }
                    Err(e) => self.error = Some(e.to_string().into()),
                }
            }
            self.comparison.update(cx, |s, cx| s.set_mode(layout, cx));
        }
        self.mode = mode;
        cx.notify();
    }

    pub(super) fn render(&self, cx: &mut Context<Studio>) -> Div {
        let ui = cx.qoder();
        let draft = self.editor.read(cx).value();
        let index = match self.mode {
            None => 0,
            Some(DiffMode::Split) => 2,
            Some(_) => 1,
        };
        let modes = ui
            .tabs("document-tabs", index)
            .segmented()
            .children(["编辑与预览", "统一对比", "并排对比"])
            .on_click(cx.listener(|this, &index: &usize, _, cx| {
                let mode = match index {
                    1 => Some(DiffMode::Unified),
                    2 => Some(DiffMode::Split),
                    _ => None,
                };
                this.content.set_mode(mode, cx);
            }));
        let editor = self.editor.clone();
        let header = row()
            .gap(px(12.))
            .child(label(PATH))
            .child(div().flex_1())
            .child(modes)
            .child(
                ui.clipboard("copy-markdown", "复制 Markdown")
                    .value_fn(move |_, cx| editor.read(cx).value()),
            );
        let mut body = div().h(px(380.)).w_full().overflow_hidden();
        let mut status = ui.status_bar().left("Markdown").right(format!(
            "{} 行 · {} 字符",
            draft.split('\n').count(),
            draft.chars().count()
        ));
        if self.mode.is_none() {
            let panes = h_resizable("document-panes")
                .child(
                    ui.resizable_panel().size_range(px(180.)..px(4096.)).child(
                        ui.editor(&self.editor, "Markdown 草稿")
                            .bordered(false)
                            .h_full(),
                    ),
                )
                .child(
                    ui.resizable_panel().size_range(px(180.)..px(4096.)).child(
                        div()
                            .id("document-preview")
                            .size_full()
                            .overflow_y_scroll()
                            .p(px(16.))
                            .child(ui.markdown("rendered-source", draft)),
                    ),
                );
            body = body.child(panes);
        } else if let Some(error) = self.error.clone() {
            body = body.child(ui.alert("patch-error", error, Tone::Danger));
        } else {
            if let Some(file) = self.comparison.read(cx).files().first() {
                status = status.child(format!(
                    "与初稿对比   +{}   −{}",
                    file.additions(),
                    file.deletions()
                ));
            }
            body = body.child(ui.diff(&self.comparison).size_full());
        }
        column().gap(px(12.)).child(header).child(
            column()
                .border_1()
                .border_color(ui.border())
                .rounded(px(8.))
                .overflow_hidden()
                .child(body)
                .child(status),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::studio_with_view;
    use gpui_kit::{TestAppContext, test::TestWindowExt};

    #[test]
    fn document_diff_handles_blank_and_unterminated_lines() {
        assert!(!compare(INITIAL).unwrap()[0].has_changes());
        let deleted = compare("").unwrap();
        assert_eq!(deleted[0].deletions(), INITIAL.lines().count());
        assert_eq!(deleted[0].additions(), 0);
        let appended = compare(&format!("{INITIAL}\n中文")).unwrap();
        assert_eq!(appended[0].additions(), 2);
        assert_eq!(appended[0].deletions(), 0);
    }

    #[gpui_kit::test]
    fn document_edits_survive_preview_diff_and_copy(cx: &mut TestAppContext) {
        let (handle, view) = studio_with_view(cx, 720.);
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            w.click(("nav", Page::Controls as usize), cx);
            view.update(cx, |this, cx| {
                this.section = catalog::Section::Content;
                cx.notify();
            });
            w.render_frame(cx);
            let editor = view.read(cx).content.editor.clone();
            editor.focus_handle(cx).focus(w, cx);
            editor.update(cx, |s, cx| s.select_all(w, cx));
            w.render_frame(cx);
            w.input("# 春日", cx);
            assert_eq!(editor.read(cx).value().as_ref(), "# 春日");
            for (index, mode) in [(1usize, DiffMode::Unified), (2, DiffMode::Split)] {
                w.within("document-tabs").click(index, cx);
                let state = view.read(cx).content.comparison.read(cx);
                assert_eq!(state.mode(), mode);
                assert_eq!(state.files()[0].additions(), 1);
            }
            w.click("mode", cx);
            w.within("document-tabs").click(0usize, cx);
            assert!(view.read(cx).content.mode.is_none());
            w.click("copy-markdown", cx);
            assert_eq!(
                cx.read_from_clipboard().unwrap().text().as_deref(),
                Some("# 春日")
            );
        })
        .unwrap();
    }
}
