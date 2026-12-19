//! Capture the real GPUI renderer without moving the desktop pointer.
use super::*;
use gpui_kit::{AnyWindowHandle, App, AsyncApp, Result, test::TestWindowExt};
use std::{fs, io, time::Duration};

const OUTPUT: &str = "target/screenshots";
const WIDE: f32 = 1180.;
const COMPACT: f32 = 720.;
const MOBILE: f32 = 390.;
const HEIGHT: f32 = 780.;
const MOBILE_HEIGHT: f32 = 844.;

pub(super) fn run() {
    qoder_design_gpui::application().run(|cx| {
        qoder_design_gpui::init(cx, QTheme::default());
        gpui_kit::component::set_locale("zh-CN");
        cx.set_reduce_motion(true);
        cx.spawn(async |cx| {
            if let Err(err) = capture(cx).await {
                eprintln!("Studio screenshot failed: {err:#}");
                std::process::exit(1);
            }
            cx.update(|cx| cx.quit());
        })
        .detach();
    });
}

async fn capture(cx: &mut AsyncApp) -> Result<()> {
    fs::create_dir_all(OUTPUT)?;
    let (handle, studio) = cx
        .update(|cx| {
            let bounds = Bounds::centered(None, size(px(WIDE), px(HEIGHT)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                show: false,
                focus: false,
                ..Default::default()
            };
            gpui_kit::open_window(options, cx, |w, cx| cx.new(|cx| Studio::new(w, cx)))
        })
        .await?;
    resize(handle, WIDE, cx).await?;
    // A hidden window needs a frame to start decoding the embedded cover images.
    handle.update(cx, |_, w, cx| w.render_frame(cx))?;
    cx.background_executor()
        .timer(Duration::from_millis(800))
        .await;
    handle.update(cx, |_, w, cx| -> Result<()> {
        // Keep the OS pointer location from highlighting an arbitrary row.
        w.simulate_mouse_move(gpui_kit::point(px(-1.), px(-1.)), cx);
        save("projects-light", w, cx)?;
        cx.qoder().toggled().apply(cx);
        save("projects-dark", w, cx)?;
        QTheme::default().apply(cx);
        // Capture Qoder 0.6.11 joined Dock (resized to 42px) and its 3-step guide dialog.
        studio.update(cx, |app, cx| {
            app.dock.update(cx, |d, cx| {
                d.set_joined(true, cx);
                d.set_width(42., cx);
                d.set_position(0.35, cx);
            });
        });
        save("dock-joined-light", w, cx)?;
        w.click("dock-guide", cx);
        w.simulate_mouse_move(gpui_kit::point(px(-1.), px(-1.)), cx);
        save("dock-guide-light", w, cx)?;
        w.press("escape", cx);
        studio.update(cx, |app, cx| {
            app.dock.update(cx, |d, cx| {
                d.set_joined(false, cx);
                d.reset_width(cx);
                d.set_position(0.5, cx);
            });
        });
        for (page, name) in [
            (Page::Controls, "controls-light"),
            (Page::Themes, "themes-light"),
            (Page::Icons, "icons-light"),
        ] {
            studio.update(cx, |app, cx| app.go(page, w, cx));
            save(name, w, cx)?;
        }
        studio.update(cx, |app, cx| app.go(Page::Controls, w, cx));
        for (section, name) in [
            (catalog::Section::Fields, "fields-light"),
            (catalog::Section::Dates, "dates-light"),
            (catalog::Section::Feedback, "feedback-light"),
            (catalog::Section::Table, "table-light"),
            (catalog::Section::Charts, "charts-light"),
            (catalog::Section::Navigation, "navigation-light"),
            (catalog::Section::Content, "content-light"),
            (catalog::Section::Messages, "messages-light"),
            (catalog::Section::Tools, "tools-light"),
            (catalog::Section::Workspace, "workspace-light"),
            (catalog::Section::Collections, "collections-light"),
        ] {
            studio.update(cx, |app, cx| {
                app.show_section(section, cx);
            });
            save(name, w, cx)?;
            if section == catalog::Section::Tools {
                for (tab, title) in [(1usize, "preferences-light"), (2, "survey-light")] {
                    w.within("tool-tabs").click(tab, cx);
                    save(title, w, cx)?;
                }
            } else if section == catalog::Section::Charts {
                for (tab, title) in [
                    (1usize, "distribution-light"),
                    (2, "range-light"),
                    (3, "flow-light"),
                ] {
                    w.within("chart-tabs").click(tab, cx);
                    save(title, w, cx)?;
                }
                w.within("chart-tabs").click(0usize, cx);
            }
        }
        studio.update(cx, |app, cx| {
            app.go(Page::Projects, w, cx);
            app.edit(None, w, cx);
        });
        Ok(())
    })??;
    handle.update(cx, |_, w, cx| -> Result<()> {
        save("prompt-light", w, cx)?;
        w.press("enter", cx);
        Ok(())
    })??;
    handle.update(cx, |_, w, cx| -> Result<()> {
        w.render_frame(cx);
        if !w.try_find("prompt-error").is_some_and(|el| el.visible()) {
            return Err(io::Error::other("project name validation did not appear").into());
        }
        save("prompt-error", w, cx)?;
        w.press("escape", cx);
        Ok(())
    })??;
    resize(handle, COMPACT, cx).await?;
    handle.update(cx, |_, w, cx| -> Result<()> {
        save("compact-light", w, cx)?;
        w.click("filter", cx);
        w.simulate_mouse_move(gpui_kit::point(px(-1.), px(-1.)), cx);
        if w.find("filter").expanded() != Some(true) {
            return Err(io::Error::other("status filter did not open").into());
        }
        save("select-light", w, cx)?;
        w.press("escape", cx);
        studio.update(cx, |app, cx| app.go(Page::Controls, w, cx));
        for (section, name) in [
            (catalog::Section::Fields, "fields-compact"),
            (catalog::Section::Dates, "dates-compact"),
            (catalog::Section::Charts, "charts-compact"),
            (catalog::Section::Messages, "messages-compact"),
            (catalog::Section::Workspace, "workspace-compact"),
            (catalog::Section::Collections, "collections-compact"),
        ] {
            studio.update(cx, |app, cx| {
                app.show_section(section, cx);
            });
            save(name, w, cx)?;
        }
        cx.qoder().toggled().apply(cx);
        studio.update(cx, |app, cx| {
            app.show_section(catalog::Section::Content, cx);
        });
        save("content-dark", w, cx)?;
        QTheme::default().apply(cx);
        studio.update(cx, |app, cx| app.go(Page::Projects, w, cx));
        Ok(())
    })??;
    resize_to(handle, MOBILE, MOBILE_HEIGHT, cx).await?;
    handle.update(cx, |_, w, cx| -> Result<()> {
        w.simulate_mouse_move(gpui_kit::point(px(-1.), px(-1.)), cx);
        save("mobile-light", w, cx)?;
        cx.qoder().toggled().apply(cx);
        save("mobile-dark", w, cx)?;
        QTheme::default().apply(cx);
        w.click("dock-more", cx);
        w.simulate_mouse_move(gpui_kit::point(px(-1.), px(-1.)), cx);
        save("mobile-sheet-light", w, cx)?;
        w.close_sheet(cx);
        studio.update(cx, |app, cx| app.go(Page::Themes, w, cx));
        save("mobile-themes-light", w, cx)
    })?
}

// On Windows a hidden window defers its initial placement until it is shown.
// Request the content size explicitly and wait for the asynchronous resize.
async fn resize(handle: AnyWindowHandle, width: f32, cx: &mut AsyncApp) -> Result<()> {
    resize_to(handle, width, HEIGHT, cx).await
}

async fn resize_to(
    handle: AnyWindowHandle,
    width: f32,
    height: f32,
    cx: &mut AsyncApp,
) -> Result<()> {
    let target = size(px(width), px(height));
    handle.update(cx, |_, w, _| w.resize(target))?;
    for _ in 0..100 {
        cx.background_executor()
            .timer(Duration::from_millis(20))
            .await;
        let actual = handle.update(cx, |_, w, _| w.viewport_size())?;
        if (actual.width - target.width).abs() <= px(1.)
            && (actual.height - target.height).abs() <= px(1.)
        {
            return Ok(());
        }
    }
    let actual = handle.update(cx, |_, w, _| w.viewport_size())?;
    Err(io::Error::other(format!("expected a {target:?} viewport, got {actual:?}")).into())
}

fn save(name: &str, w: &mut Window, cx: &mut App) -> Result<()> {
    // Allow measured reveals (Collapsible/Accordion) to measure on frame 1 and paint settled on frame 2.
    w.render_frame(cx);
    w.simulate_next_frame(cx);
    w.render_frame(cx);
    let image = w.render_to_image()?;
    if image.width() <= 1 || image.height() <= 1 {
        return Err(io::Error::other(format!("empty render target for {name}")).into());
    }
    let path = format!("{OUTPUT}/{name}.png");
    image.save(&path)?;
    println!("{path} ({} × {})", image.width(), image.height());
    Ok(())
}
