use super::*;
use gpui_kit::{
    TestAppContext, WindowHandle,
    base::Root,
    test::{TestAppContextExt, TestWindowExt},
};
use std::time::Duration;

fn studio(cx: &mut TestAppContext, width: f32) -> WindowHandle<Root> {
    studio_with_view(cx, width).0
}

pub(super) fn studio_with_view(
    cx: &mut TestAppContext,
    width: f32,
) -> (WindowHandle<Root>, Entity<Studio>) {
    cx.update(|cx| qoder_design_gpui::init(cx, QTheme::default()));
    let mut app = None;
    let handle = cx.open_window(size(px(width), px(780.)), |window, cx| {
        let view = cx.new(|cx| Studio::new(window, cx));
        app = Some(view.clone());
        Root::new(view, window, cx)
    });
    (handle, app.unwrap())
}

#[gpui_kit::test]
fn catalog_tabs_keep_field_state(cx: &mut TestAppContext) {
    let (handle, view) = studio_with_view(cx, 720.);
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        w.click(("nav", Page::Controls as usize), cx);
        w.within("catalog-tabs")
            .click(catalog::Section::Fields as usize, cx);
        assert_eq!(w.find(("priority", 1usize)).checked(), Some(true));
        assert_eq!(w.find(("priority", 3usize)).disabled(), Some(true));
        w.click(("priority", 2usize), cx);
        assert_eq!(w.find(("priority", 2usize)).checked(), Some(true));
        w.within("catalog-tabs")
            .click(catalog::Section::Dates as usize, cx);
        w.click("hour", cx);
        let time = view.read(cx).fields.time.clone();
        let initial = time.read(cx).time();
        w.press("up", cx);
        assert_ne!(time.read(cx).time(), initial);
        w.click("mode", cx);
        w.within("catalog-tabs")
            .click(catalog::Section::Fields as usize, cx);
        assert_eq!(w.find(("priority", 2usize)).checked(), Some(true));
    })
    .unwrap();
}

#[gpui_kit::test]
async fn split_dock_supports_merge_resize_move_autohide_and_guide(cx: &mut TestAppContext) {
    let (handle, view) = studio_with_view(cx, 1180.);
    cx.update_window(handle.into(), |_, w, cx| {
        cx.set_reduce_motion(true);
        w.render_frame(cx);
        let dock = view.read(cx).dock.clone();
        // Qoder 0.6.11 defaults to split mode: navigation at top, avatar at bottom.
        assert!(!dock.read(cx).is_joined());
        assert!(w.try_find("dock-merge").is_some());
        assert!(w.try_find("dock-handle").is_none());
        let nav_top = w.find("dock-create").bounds().top();
        let avatar_bottom = w.find("dock-avatar").bounds().bottom();
        assert!(avatar_bottom > nav_top + px(500.));

        // Click merge -> joined dock with horizontal grip bar & guide lightbulb.
        w.click("dock-merge", cx);
        assert!(dock.read(cx).is_joined());
        assert!(w.try_find("dock-handle").is_some());
        assert!(w.try_find("dock-guide").is_some());

        // Drag horizontal grip bar right by 10px -> resizes dock (36 -> 46px) without splitting.
        let grip_center = w.find("dock-handle").bounds().center();
        w.drag(
            grip_center,
            gpui_kit::point(grip_center.x + px(10.), grip_center.y),
            cx,
        );
        assert!(dock.read(cx).is_joined());
        assert!((dock.read(cx).width() - 46.).abs() < 1.5);

        // Keyboard slider on grip handle: Left (-2), Home (36), End (48).
        dock.focus_handle(cx).focus(w, cx);
        w.render_frame(cx);
        w.press("home", cx);
        assert_eq!(dock.read(cx).width(), DockState::MIN_WIDTH);
        w.press("end", cx);
        assert_eq!(dock.read(cx).width(), DockState::MAX_WIDTH);
        w.press("left", cx);
        assert_eq!(
            dock.read(cx).width(),
            DockState::MAX_WIDTH - DockState::WIDTH_STEP
        );

        // Drag avatar down -> moves entire joined dock vertically without opening settings sheet.
        let before_pos = dock.read(cx).position();
        let before_top = w.find("dock-create").bounds().top();
        let avatar_center = w.find("dock-avatar").bounds().center();
        w.drag(
            avatar_center,
            gpui_kit::point(avatar_center.x, avatar_center.y + px(120.)),
            cx,
        );
        assert!(!w.has_active_sheet(cx));
        assert!(dock.read(cx).position() > before_pos + 0.15);
        assert!(w.find("dock-create").bounds().top() > before_top + px(40.));

        // Short click on avatar -> opens Dock Settings sheet; toggle auto-hide -> dot capsule.
        w.click("dock-avatar", cx);
        assert!(w.has_active_sheet(cx));
        w.render_frame(cx);
        w.click("dock-autohide-switch", cx);
        assert!(dock.read(cx).is_auto_hide());
        w.close_sheet(cx);
        w.render_frame(cx);
        assert!(w.try_find("dock-peek").is_some());
        w.click("dock-peek", cx);
        assert!(w.try_find("dock-handle").is_some());
        dock.update(cx, |s, cx| s.set_auto_hide(false, cx));
        w.render_frame(cx);

        // Open 3-step Dock Guide from lightbulb, step through to completion.
        w.click("dock-guide", cx);
    })
    .unwrap();
    cx.wait_for(handle.into(), Duration::from_secs(1), |w, _| {
        w.try_find("guide-next").is_some()
    })
    .await;
    cx.update_window(handle.into(), |_, w, cx| {
        assert_eq!(w.find("guide-next").label(), Some("下一个"));
        w.within("dialog").click("guide-next", cx);
        w.render_frame(cx);
        assert_eq!(w.find("guide-next").label(), Some("下一个"));
        w.within("dialog").click("guide-next", cx);
        w.render_frame(cx);
        assert_eq!(w.find("guide-next").label(), Some("我知道了"));
        w.within("dialog").click("guide-next", cx);
    })
    .unwrap();
    cx.wait_for(handle.into(), Duration::from_secs(1), |w, _| {
        w.try_find("dialog").is_none()
    })
    .await;
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        // Short click on horizontal grip bar splits Dock back into top + bottom capsules.
        w.click("dock-handle", cx);
        assert!(!view.read(cx).dock.read(cx).is_joined());
        assert!(w.try_find("dock-merge").is_some());
    })
    .unwrap();
}

#[gpui_kit::test]
async fn compact_mobile_dock_navigates_opens_more_sheet_and_creates_project(
    cx: &mut TestAppContext,
) {
    let (handle, view) = studio_with_view(cx, 390.);
    cx.update_window(handle.into(), |_, w, cx| {
        cx.set_reduce_motion(true);
        w.render_frame(cx);
        let dock_bounds = w.find("dock-create").bounds();
        assert!(
            dock_bounds.top() > px(600.),
            "compact dock should sit at bottom, got {:?}",
            dock_bounds
        );
        assert!(dock_bounds.size.height >= px(44.));
        assert!(w.find(("nav", Page::Projects as usize)).bounds().right() <= px(390.));
        w.click(("nav", Page::Notes as usize), cx);
        assert!(view.read(cx).page == Page::Notes);
        w.click("dock-more", cx);
        assert!(w.has_active_sheet(cx));
        w.render_frame(cx);
        w.click(("sheet-nav", Page::Icons as usize), cx);
        assert!(!w.has_active_sheet(cx));
        assert!(view.read(cx).page == Page::Icons);
        w.click("dock-create", cx);
    })
    .unwrap();
    cx.wait_for(handle.into(), Duration::from_secs(1), |w, _| {
        w.try_find("prompt-input").is_some()
    })
    .await;
    cx.update_window(handle.into(), |_, w, cx| {
        assert_eq!(w.find("prompt-input").focused(), Some(true));
        w.press("escape", cx);
    })
    .unwrap();
}

#[gpui_kit::test]
fn navigate_compact_sidebar_and_change_themes(cx: &mut TestAppContext) {
    let handle = studio(cx, 720.);
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        w.click(("nav", Page::Controls as usize), cx);
        assert_eq!(w.find("sync").checked(), Some(true));
        w.click("sync", cx);
        assert_eq!(w.find("sync").checked(), Some(false));
        w.click("dense", cx);
        w.click(("nav", Page::Projects as usize), cx);
        assert!(w.find(("archive", 0usize)).bounds().right() < px(720.));
        w.click("themes", cx);
        w.click("Windows", cx);
        assert_eq!(cx.qoder().platform(), qoder_design_gpui::Platform::Windows);
        for t in qoder_design_gpui::THEMES {
            w.click(t.id, cx);
            assert_eq!(cx.qoder().id(), t.id);
        }
        w.click(("nav", Page::Icons as usize), cx);
        w.click("lookup", cx);
        w.input("star", cx);
        assert!(w.try_find("icon-star-filled").is_some());
        assert!(w.try_find("icon-check").is_none());
    })
    .unwrap();
}

#[gpui_kit::test]
fn find_reveals_a_search_field_after_scrolling(cx: &mut TestAppContext) {
    let handle = studio(cx, 720.);
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        for (page, id, target) in [
            (Page::Icons, "lookup", "icon-adjustments"),
            (Page::Themes, "color-query", "forest-light"),
        ] {
            w.click(("nav", page as usize), cx);
            let initial = w.find(id).bounds();
            w.press("secondary-f", cx);
            assert!(w.find(id).visible());
            assert_eq!(w.find(id).bounds(), initial);
            w.scroll(
                target,
                gpui_kit::ScrollDelta::Lines(gpui_kit::point(0., -1000.)),
                cx,
            );
            assert!(!w.find(id).visible());
            w.press("secondary-f", cx);
            assert_eq!(w.find(id).focused(), Some(true));
            assert!(w.find(id).visible(), "{id} is focused but still offscreen");
        }
    })
    .unwrap();
}

#[gpui_kit::test]
async fn shortcuts_follow_the_page_and_leave_modal_focus_alone(cx: &mut TestAppContext) {
    let handle = studio(cx, 720.);
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        w.press("secondary-f", cx);
        assert_eq!(w.find("query").focused(), Some(true));
        w.input("松间", cx);
        w.press("secondary-f", cx);
        w.input("拾光", cx);
        assert_eq!(w.find("query").value(), Some("拾光"));
        for (page, id) in [(Page::Themes, "color-query"), (Page::Icons, "lookup")] {
            w.click(("nav", page as usize), cx);
            w.press("secondary-f", cx);
            assert_eq!(w.find(id).focused(), Some(true));
            w.press("secondary-n", cx);
            assert!(!w.has_active_dialog(cx));
        }
        w.click(("nav", Page::Stars as usize), cx);
        w.press("secondary-n", cx);
    })
    .unwrap();
    cx.wait_for(handle.into(), Duration::from_secs(1), |w, _| {
        w.try_find("prompt-input").is_some()
    })
    .await;
    cx.update_window(handle.into(), |_, w, cx| {
        w.input("草稿", cx);
        w.press("secondary-f", cx);
        w.press("secondary-n", cx);
        assert_eq!(w.find_all("dialog").len(), 1);
        assert_eq!(w.find("prompt-input").focused(), Some(true));
        assert_eq!(w.find("prompt-input").value(), Some("草稿"));
        w.press("escape", cx);
    })
    .unwrap();
}

#[gpui_kit::test]
fn palette_search_tracks_the_displayed_platform_and_copies_rgba(cx: &mut TestAppContext) {
    let handle = studio(cx, 720.);
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        w.click("themes", cx);
        w.click("Windows", cx);
        w.click("color-query", cx);
        w.input(" SHELL ", cx);
        assert!(w.try_find("role-primary").is_none());
        assert_eq!(w.find("role-shell").label(), Some("复制 shell #f6f6f6ff"));
        w.click("Linux", cx);
        assert_eq!(w.find("color-query").value(), Some(" SHELL "));
        assert_eq!(w.find("role-shell").label(), Some("复制 shell #ffffff80"));
        w.click("role-shell", cx);
        assert_eq!(
            cx.read_from_clipboard().unwrap().text().as_deref(),
            Some("#ffffff80")
        );
        w.click("clean", cx);
        assert!(w.try_find("role-primary").is_some());
        w.click("color-query", cx);
        w.input("#4B6F5A", cx);
        assert!(w.find("role-primary").bounds().right() <= px(720.));
        assert!(w.try_find("role-shell").is_none());
        w.click("forest-dark", cx);
        assert!(w.try_find("role-primary").is_none());
        assert_eq!(w.find("color-query").value(), Some("#4B6F5A"));
        w.click("forest-light", cx);
        assert!(w.try_find("role-primary").is_some());
    })
    .unwrap();
}

#[gpui_kit::test]
fn status_filter_keeps_the_page_until_confirmed(cx: &mut TestAppContext) {
    let handle = studio(cx, 720.);
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        w.click("next", cx);
        assert_eq!(w.find("filter").value(), Some("全部状态"));
        w.click("filter", cx);
        assert_eq!(w.find("filter").expanded(), Some(true));
        w.press("down", cx);
        assert!(w.try_find(("edit", 7usize)).is_some());
        w.press("escape", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        assert_eq!(w.find("filter").expanded(), Some(false));
        assert_eq!(w.find("filter").focused(), Some(true));
        assert_eq!(w.find("filter").value(), Some("全部状态"));
        assert!(w.try_find(("edit", 7usize)).is_some());
        w.press("enter", cx);
        w.press("down", cx);
        w.press("down", cx);
        w.press("enter", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        assert_eq!(w.find("filter").value(), Some("计划中"));
        assert!(w.try_find(("edit", 3usize)).is_some());
        assert!(w.try_find(("edit", 0usize)).is_none());
        assert_eq!(w.find("previous").disabled(), Some(true));
        w.click("mode", cx);
        assert_eq!(w.find("filter").value(), Some("计划中"));
        w.click(("nav", Page::Stars as usize), cx);
        assert_eq!(w.find("filter").value(), Some("全部状态"));
    })
    .unwrap();
}

#[gpui_kit::test]
fn changing_status_removes_only_the_edited_project_from_filtered_results(cx: &mut TestAppContext) {
    let handle = studio(cx, 1180.);
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        w.click("filter", cx);
        w.press("down", cx);
        w.press("enter", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        assert_eq!(w.find("filter").value(), Some("进行中"));
        w.click("order", cx);
        w.click(("state", 1usize), cx);
        w.press("down", cx);
        w.press("down", cx);
        w.press("enter", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        assert!(w.try_find(("edit", 1usize)).is_none());
        assert_eq!(w.find(("state", 0usize)).value(), Some("进行中"));
        w.click(("nav", Page::Stars as usize), cx);
        assert_eq!(w.find(("state", 1usize)).value(), Some("已完成"));
    })
    .unwrap();
}

#[gpui_kit::test]
fn library_pagination_search_and_archive(cx: &mut TestAppContext) {
    let handle = studio(cx, 1180.);
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        w.click("next", cx);
        assert!(w.try_find(("edit", 7usize)).is_some());
        w.click("previous", cx);
        w.click(("star", 0usize), cx);
        assert!(w.try_find(("pin", 0usize)).is_none());
        w.click(("nav", Page::Stars as usize), cx);
        assert!(w.try_find(("edit", 0usize)).is_none());
        w.click(("archive", 1usize), cx);
        assert!(w.try_find(("edit", 1usize)).is_none());
        w.click(("nav", Page::Archive as usize), cx);
        w.click(("archive", 1usize), cx);
        w.click(("nav", Page::Projects as usize), cx);
        w.click("query", cx);
        w.input("拾光", cx);
        assert!(w.try_find(("edit", 1usize)).is_some());
        assert!(w.try_find(("edit", 2usize)).is_none());
        w.click("mode", cx);
        assert_eq!(w.find("query").value(), Some("拾光"));
    })
    .unwrap();
}

#[gpui_kit::test]
async fn create_validates_blank_text_and_persists_accepted_value(cx: &mut TestAppContext) {
    let handle = studio(cx, 1180.);
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        w.click("create", cx)
    })
    .unwrap();
    cx.wait_for(handle.into(), Duration::from_secs(1), |w, _| {
        w.try_find("dialog").is_some()
    })
    .await;
    cx.update_window(handle.into(), |_, w, cx| {
        assert_eq!(w.find("prompt-input").focused(), Some(true));
        assert_eq!(w.find("confirm").label(), Some("创建"));
        w.within("dialog").input("   ", cx);
        w.within("dialog").click("confirm", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        assert_eq!(w.find("prompt-error").label(), Some("请输入项目名称"));
        assert_eq!(w.find("prompt-input").focused(), Some(true));
        assert_eq!(w.find("prompt-input").value(), Some("   "));
        assert!(w.try_find(("edit", 11usize)).is_none());
        w.within("dialog").input("  Field notes  ", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        assert!(w.try_find("prompt-error").is_none());
        w.within("dialog").click("confirm", cx);
    })
    .unwrap();
    cx.wait_for(handle.into(), Duration::from_secs(1), |w, _| {
        w.try_find("dialog").is_none()
    })
    .await;
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        assert_eq!(w.find(("edit", 11usize)).label(), Some("Field notes"));
    })
    .unwrap();
}

#[gpui_kit::test]
async fn rename_from_keyboard_cancel_reopen_and_submit(cx: &mut TestAppContext) {
    let handle = studio(cx, 720.);
    for (key, name, expected) in [
        ("escape", "放弃修改", "松间笔记"),
        ("enter", "  新笔记  ", "新笔记"),
    ] {
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            w.click(("edit", 0usize), cx);
        })
        .unwrap();
        cx.wait_for(handle.into(), Duration::from_secs(1), |w, _| {
            w.try_find("prompt-input").is_some()
        })
        .await;
        cx.update_window(handle.into(), |_, w, cx| {
            let bounds = w.within("dialog").find("surface").bounds();
            assert!(bounds.left() >= px(0.) && bounds.right() <= px(720.));
            assert_eq!(w.find("prompt-input").value(), Some("松间笔记"));
            assert_eq!(w.find("confirm").label(), Some("保存"));
            w.within("dialog").input(name, cx);
            assert_eq!(w.find("prompt-input").value(), Some(name));
            w.within("dialog").press(key, cx);
        })
        .unwrap();
        cx.wait_for(handle.into(), Duration::from_secs(1), |w, _| {
            w.try_find("dialog").is_none()
        })
        .await;
        cx.update_window(handle.into(), |_, w, cx| {
            w.render_frame(cx);
            assert_eq!(w.find(("edit", 0usize)).label(), Some(expected));
            assert_eq!(w.find(("pin", 0usize)).label(), Some(expected));
        })
        .unwrap();
    }
}
