use gpui_kit::{
    AppContext, Context, Entity, TestAppContext, Window,
    base::Root,
    component::{
        IndexPath, Theme,
        dock::{DockArea, DockLayout, DockPlacement},
        input::InputState,
        select::{SelectEvent, SelectState},
    },
    div,
    prelude::*,
    px, size,
    test::{TestAppContextExt, TestWindowExt},
};
use qoder_design_gpui::{
    ConfirmDialog, ContentDialog, ContentDialogVariant, DialogSize, DockOrientation, DockPanel,
    ICONS, Platform, QContextMenuExt, QTheme, QThemeExt, SegmentedSize, SelectOption, Size,
    SizeClass, SwitchSize, THEMES, Tone, Variant, column, icon, init, metrics, row, try_icon,
    window_options,
};
use std::time::Duration;

#[test]
fn colors_round_trip_including_platform_overrides_and_alpha() {
    assert_eq!(THEMES.len(), 9);
    for source in THEMES {
        assert_eq!(source.colors.len(), 112);
        for platform in [Platform::Linux, Platform::Windows] {
            let ui = QTheme::new(source.id, platform).unwrap();
            assert_eq!(ui.opaque_shell().a, 1.);
            assert_eq!(ui.radius(), px(f32::from(platform.content_radius())));
            for &(key, _) in source.colors {
                let color = ui.role(key).to_rgb();
                let rgba = [color.r, color.g, color.b, color.a].map(|v| (v * 255.).round() as u8);
                assert_eq!(
                    rgba,
                    source.color_on(platform, key).unwrap().rgba(),
                    "{} {key}",
                    source.id
                );
            }
            for key in [
                "shadow-border",
                "shadow-raised",
                "shadow-raised-focus",
                "shadow-focus",
                "shadow-forge-card",
                "shadow-forge-card-hover",
            ] {
                let mapped = ui.shadows(key).unwrap();
                let baseline = source.shadow(key).unwrap();
                assert_eq!(mapped.len(), baseline.len());
                for (value, original) in mapped.iter().zip(baseline) {
                    assert_eq!(value.inset, original.inset);
                    assert_eq!(value.offset.x, px(original.x.into()));
                    assert_eq!(value.offset.y, px(original.y.into()));
                    assert_eq!(value.blur_radius, px(original.blur.into()));
                    assert_eq!(value.spread_radius, px(original.spread.into()));
                    assert_eq!(value.color, qoder_design_gpui::color(original.color));
                }
            }
        }
    }
}

#[test]
fn size_class_thresholds_and_dock_orientation_stay_consistent() {
    assert_eq!(SizeClass::from_width(px(390.)), SizeClass::Compact);
    assert_eq!(SizeClass::from_width(px(599.)), SizeClass::Compact);
    assert_eq!(SizeClass::from_width(px(600.)), SizeClass::Medium);
    assert_eq!(SizeClass::from_width(px(720.)), SizeClass::Medium);
    assert_eq!(SizeClass::from_width(px(939.)), SizeClass::Medium);
    assert_eq!(SizeClass::from_width(px(940.)), SizeClass::Expanded);
    assert_eq!(SizeClass::from_width(px(1180.)), SizeClass::Expanded);

    assert_eq!(
        SizeClass::Compact.dock_orientation(),
        DockOrientation::Horizontal
    );
    assert_eq!(
        SizeClass::Medium.dock_orientation(),
        DockOrientation::Vertical
    );
    assert_eq!(
        SizeClass::Expanded.dock_orientation(),
        DockOrientation::Vertical
    );
    assert_eq!(SizeClass::Expanded.columns(3, 2, 1), 3);
    assert_eq!(SizeClass::Medium.columns(3, 2, 1), 2);
    assert_eq!(SizeClass::Compact.columns(3, 2, 1), 1);
}

#[test]
fn mode_pairs_aliases_and_unknown_names() {
    for source in THEMES {
        let ui = QTheme::new(source.id, Platform::Linux).unwrap();
        assert_ne!(ui.is_dark(), ui.toggled().is_dark());
        assert_eq!(ui.toggled().platform(), Platform::Linux);
        if source.id != "light" {
            assert_eq!(ui.toggled().toggled().id(), ui.id());
        }
    }
    let dark = QTheme::native("dark").unwrap();
    assert_eq!(dark.id(), "forest-dark");
    assert!(QTheme::native("unknown").is_none());
    assert!(dark.get("invalid").is_none());
    assert!(dark.shadows("invalid").is_none());
}

#[test]
fn all_tabler_names_resolve_without_the_fallback() {
    assert_eq!(ICONS.len(), 125);
    for (name, _) in ICONS {
        assert!(try_icon(name).is_some(), "{name}");
    }
    assert!(try_icon("absent").is_none());
    let _ = icon("absent");
}

#[gpui_kit::test]
fn every_theme_installs_and_constructs_the_public_controls(cx: &mut TestAppContext) {
    cx.update(|cx| {
        init(cx, QTheme::default());
        for source in THEMES {
            for platform in [Platform::Windows, Platform::Linux] {
                let ui = QTheme::new(source.id, platform).unwrap();
                ui.apply(cx);
                assert_eq!(cx.qoder().id(), source.id);
                assert_eq!(cx.qoder().platform(), platform);
                let installed = Theme::global(cx);
                assert_eq!(installed.is_dark(), source.dark);
                assert_eq!(installed.colors.primary, ui.primary());
                assert_eq!(installed.colors.button_primary, ui.role("action-fill"));
                assert_eq!(installed.colors.sidebar, ui.opaque_shell());
                assert_eq!(installed.window_radius, ui.radius());
                for kind in [
                    Variant::Primary,
                    Variant::Secondary,
                    Variant::Ghost,
                    Variant::Outline,
                    Variant::Danger,
                ] {
                    for size in [Size::Small, Size::Medium, Size::Large] {
                        let _ = ui.button("btn", kind, size);
                    }
                }
                for tone in [
                    Tone::Neutral,
                    Tone::Accent,
                    Tone::Success,
                    Tone::Warning,
                    Tone::Danger,
                    Tone::Info,
                ] {
                    let _ = ui.badge("ok", tone);
                }
                for size in [SwitchSize::Small, SwitchSize::Medium] {
                    for checked in [true, false] {
                        let _ = ui.switch_with_state("switch", "test", size, checked, true);
                    }
                }
                let _ = ui.shell().child(
                    ui.panel().child(ui.toolbar()).child(
                        ui.card()
                            .child(ui.table_header())
                            .child(ui.table_row())
                            .child(ui.activity(&[0, 1, 2, 3, 4, 5, 100])),
                    ),
                );
            }
        }
    });
}

struct Picker {
    state: Entity<SelectState<Vec<SelectOption<u8>>>>,
    confirmed: Vec<Option<u8>>,
}

impl Render for Picker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        column().p(px(16.)).child(
            cx.qoder()
                .select("priority", &self.state, "Priority")
                .placeholder("Choose a priority"),
        )
    }
}

#[gpui_kit::test]
fn select_commits_typed_values_and_ignores_disabled_items(cx: &mut TestAppContext) {
    cx.update(|cx| init(cx, QTheme::default()));
    let mut view = None;
    let handle = cx.open_window(size(px(280.), px(210.)), |window, cx| {
        let picker = cx.new(|cx: &mut Context<Picker>| {
            let choices = vec![
                SelectOption::new(10, "Normal"),
                SelectOption::new(20, "Reserved").disabled(true),
                SelectOption::new(30, "High").badge(Tone::Warning),
            ];
            let state = cx.new(|cx| SelectState::new(choices, None, window, cx));
            cx.subscribe(&state, |this, _, event: &SelectEvent<_>, _| {
                let SelectEvent::Confirm(value) = event;
                this.confirmed.push(*value);
            })
            .detach();
            Picker {
                state,
                confirmed: vec![],
            }
        });
        view = Some(picker.clone());
        Root::new(picker, window, cx)
    });
    let view = view.unwrap();
    let item = |i| format!("list-item-{}", IndexPath::new(i));
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        assert_eq!(w.find("priority").label(), Some("Priority"));
        assert_eq!(w.find("priority").value(), Some("Choose a priority"));
        w.click("priority", cx);
        assert_eq!(w.find(item(1)).label(), Some("Reserved"));
        w.click(item(1), cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        assert!(view.read(cx).confirmed.is_empty());
        assert_eq!(w.find("priority").expanded(), Some(true));
        w.click(item(2), cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        assert_eq!(view.read(cx).confirmed, [Some(30)]);
        assert_eq!(view.read(cx).state.read(cx).selected_value(), Some(&30));
        assert_eq!(w.find("priority").expanded(), Some(false));
        assert_eq!(w.find("priority").value(), Some("High"));
        assert_eq!(w.find("priority").focused(), Some(true));
    })
    .unwrap();
}

struct Form {
    input: Entity<InputState>,
    enabled: bool,
    agreed: bool,
    hits: usize,
}
impl Render for Form {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = cx.qoder();
        column()
            .gap(px(10.))
            .p(px(20.))
            .child(ui.input("name", &self.input, "Name").prefix(icon("pencil")))
            .child(
                ui.primary_button("save", "Save")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.hits += 1;
                        cx.notify()
                    })),
            )
            .child(
                ui.primary_button("locked", "Locked")
                    .disabled(true)
                    .on_click(cx.listener(|this, _, _, _| this.hits += 100)),
            )
            .child(
                ui.checkbox("agree", "Agree", self.agreed)
                    .on_change(cx.listener(|this, value, _, cx| {
                        this.agreed = *value;
                        cx.notify()
                    })),
            )
            .child(
                ui.switch("mode", "Switch theme", SwitchSize::Medium, self.enabled)
                    .on_change({
                        let view = cx.weak_entity();
                        move |value, _, _, cx| {
                            view.update(cx, |this, cx| {
                                this.enabled = value;
                                ui.toggled().apply(cx);
                                cx.notify();
                            })
                            .unwrap();
                        }
                    }),
            )
            .child(
                ui.switch_with_state("fixed", "Locked switch", SwitchSize::Small, false, true)
                    .on_change(|_, _, _, _| panic!("disabled switch fired")),
            )
    }
}

#[gpui_kit::test]
fn native_focus_typing_actions_and_controlled_state(cx: &mut TestAppContext) {
    cx.update(|cx| init(cx, QTheme::default()));
    let mut view = None;
    let handle = cx.open_window(size(px(480.), px(320.)), |window, cx| {
        let form = cx.new(|cx| Form {
            input: cx.new(|cx| InputState::new(window, cx)),
            enabled: false,
            agreed: false,
            hits: 0,
        });
        view = Some(form.clone());
        Root::new(form, window, cx)
    });
    let view = view.unwrap();
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        assert_eq!(
            w.find("save").bounds().size.height,
            px(metrics::BUTTON_HEIGHTS[1].into())
        );
        assert_eq!(w.find("mode").bounds().size, size(px(32.), px(20.)));
        assert_eq!(w.find("fixed").bounds().size, size(px(28.), px(16.)));
        w.click("name", cx);
        assert_eq!(w.find("name").focused(), Some(true));
        w.input("松间 · Studio", cx);
        assert_eq!(w.find("name").value(), Some("松间 · Studio"));
        w.click("save", cx);
        w.click("locked", cx);
        assert_eq!(view.read(cx).hits, 1);
        w.click("agree", cx);
        assert_eq!(w.find("agree").checked(), Some(true));
        w.click("mode", cx);
        assert!(view.read(cx).enabled);
        assert!(cx.qoder().is_dark());
        assert_eq!(w.find("name").value(), Some("松间 · Studio"));
        w.click("fixed", cx);
        assert_eq!(w.find("fixed").disabled(), Some(true));
    })
    .unwrap();
}

struct DesktopShowcase {
    confirmed: usize,
    canceled: usize,
    content_saved: usize,
    menu_hits: usize,
    danger_hits: usize,
    segment: usize,
    sidebar_open: bool,
    history_pos: usize,
    dock: Entity<DockArea>,
}

impl Render for DesktopShowcase {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = cx.qoder();
        let owner = cx.weak_entity();
        let owner_confirm = owner.clone();
        let owner_content = owner.clone();
        let owner_dropdown = owner.clone();
        let owner_ctx = owner.clone();
        let owner_icon = owner.clone();
        ui.window_frame(
            window,
            cx,
            column()
                .size_full()
                .child(
                    ui.title_bar().child(
                        row()
                            .gap(px(8.))
                            .child(
                                ui.workbench_controls("wb")
                                    .sidebar_open(self.sidebar_open)
                                    .sidebar_shortcut("Ctrl+B")
                                    .on_toggle_sidebar(cx.listener(|this, _, _, cx| {
                                        this.sidebar_open = !this.sidebar_open;
                                        cx.notify();
                                    }))
                                    .can_back(self.history_pos > 0)
                                    .can_forward(self.history_pos < 2)
                                    .back_shortcut("Alt+Left")
                                    .forward_shortcut("Alt+Right")
                                    .on_back(cx.listener(|this, _, _, cx| {
                                        this.history_pos = this.history_pos.saturating_sub(1);
                                        cx.notify();
                                    }))
                                    .on_forward(cx.listener(|this, _, _, cx| {
                                        this.history_pos = (this.history_pos + 1).min(2);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                ui.segmented("seg", self.segment)
                                    .size(SegmentedSize::Small)
                                    .item("总览")
                                    .item_with_icon("code", "代码")
                                    .disabled_item("禁用")
                                    .on_change(cx.listener(|this, ix, _, cx| {
                                        this.segment = *ix;
                                        cx.notify();
                                    })),
                            ),
                    ),
                )
                .child(
                    row()
                        .p(px(12.))
                        .gap(px(8.))
                        .child(ui.primary_button("open-confirm", "删除").on_click(
                            move |_, w, cx| {
                                let ok_owner = owner_confirm.clone();
                                let cancel_owner = owner_confirm.clone();
                                ConfirmDialog::new("删除项目", "删除后不可恢复。")
                                    .size(DialogSize::Small)
                                    .destructive(true)
                                    .icon("alert-triangle", Tone::Danger)
                                    .actions("取消", "删除")
                                    .on_cancel(move |_, cx| {
                                        let _ = cancel_owner.update(cx, |this, cx| {
                                            this.canceled += 1;
                                            cx.notify();
                                        });
                                    })
                                    .open(w, cx, move |_, cx| {
                                        let _ = ok_owner.update(cx, |this, cx| {
                                            this.confirmed += 1;
                                            cx.notify();
                                        });
                                        true
                                    });
                            },
                        ))
                        .child(
                            ui.button("open-content", Variant::Outline, Size::Medium)
                                .child("编辑配置")
                                .on_click(move |_, w, cx| {
                                    let save_owner = owner_content.clone();
                                    ContentDialog::new("导出配置")
                                        .description("Qoder 0.6.11 ContentDialog")
                                        .variant(ContentDialogVariant::Compact)
                                        .size(DialogSize::Default)
                                        .actions("取消", "保存")
                                        .toolbar(|ui, _, _| {
                                            div()
                                                .text_size(px(12.))
                                                .text_color(ui.subtle())
                                                .child("工具栏")
                                                .into_any_element()
                                        })
                                        .footer_leading(|ui, _, _| {
                                            div()
                                                .text_size(px(12.))
                                                .text_color(ui.subtle())
                                                .child("自动保存")
                                                .into_any_element()
                                        })
                                        .on_ok(move |_, cx| {
                                            let _ = save_owner.update(cx, |this, cx| {
                                                this.content_saved += 1;
                                                cx.notify();
                                            });
                                            true
                                        })
                                        .open(w, cx, |_, _, _| {
                                            div().child("主体内容").into_any_element()
                                        });
                                }),
                        )
                        .child(ui.dropdown_button(
                            "actions-menu",
                            "操作",
                            move |ui, menu, _, _| {
                                let o1 = owner_dropdown.clone();
                                let o2 = owner_dropdown.clone();
                                menu.item(ui.menu_label("常用"))
                                    .item(ui.menu_item_icon("copy", "复制").on_click(
                                        move |_, _, cx| {
                                            let _ = o1.update(cx, |this, cx| {
                                                this.menu_hits += 1;
                                                cx.notify();
                                            });
                                        },
                                    ))
                                    .item(ui.menu_separator())
                                    .item(ui.menu_danger_icon("trash", "移除").on_click(
                                        move |_, _, cx| {
                                            let _ = o2.update(cx, |this, cx| {
                                                this.danger_hits += 1;
                                                cx.notify();
                                            });
                                        },
                                    ))
                            },
                        ))
                        .child(ui.icon_dropdown(
                            "icon-menu",
                            "dots",
                            "更多",
                            move |ui, menu, _, _| {
                                let o = owner_icon.clone();
                                menu.item(ui.menu_item("刷新").on_click(move |_, _, cx| {
                                    let _ = o.update(cx, |this, cx| {
                                        this.menu_hits += 10;
                                        cx.notify();
                                    });
                                }))
                            },
                        ))
                        .child(
                            div()
                                .id("ctx-target")
                                .px(px(8.))
                                .py(px(4.))
                                .child("右键区域")
                                .qoder_context_menu(move |ui, menu, _, _| {
                                    let o = owner_ctx.clone();
                                    menu.item(ui.menu_item("右键操作").on_click(move |_, _, cx| {
                                        let _ = o.update(cx, |this, cx| {
                                            this.menu_hits += 100;
                                            cx.notify();
                                        });
                                    }))
                                }),
                        ),
                )
                .child(div().flex_1().min_h_0().child(self.dock.clone())),
        )
    }
}

#[gpui_kit::test]
async fn desktop_chrome_dialogs_menus_segmented_and_dock_panel(cx: &mut TestAppContext) {
    cx.update(|cx| {
        init(cx, QTheme::default());
        cx.set_reduce_motion(true);
        let opts = window_options(size(px(960.), px(640.)), cx);
        assert!(opts.titlebar.is_some());
        assert_eq!(opts.window_min_size, Some(size(px(360.), px(540.))));
        let _menu_bar = cx.qoder().app_menu_bar(cx);
    });
    let mut view = None;
    let handle = cx.open_window(size(px(900.), px(620.)), |window, cx| {
        let showcase = cx.new(|cx| {
            let ui = cx.qoder();
            let (dock, _) = ui.dock_area("test-dock", None, window, cx);
            dock.update(cx, |area, cx| {
                let main_tab = DockPanel::builder("editor", "编辑器")
                    .icon("file-code")
                    .closable(true)
                    .handle(cx, |_, _, _| div().child("main").into_any_element());
                let side_tab = DockPanel::handle("outline", "大纲", cx, |_, _, _| {
                    div().child("outline").into_any_element()
                });
                area.set_center(DockLayout::tabs().panel_view(main_tab, cx), window, cx);
                area.set_dock(
                    DockPlacement::Right,
                    DockLayout::tabs().panel_view(side_tab, cx),
                    window,
                    cx,
                );
            });
            DesktopShowcase {
                confirmed: 0,
                canceled: 0,
                content_saved: 0,
                menu_hits: 0,
                danger_hits: 0,
                segment: 0,
                sidebar_open: true,
                history_pos: 1,
                dock,
            }
        });
        view = Some(showcase.clone());
        Root::new(showcase, window, cx)
    });
    let view = view.unwrap();

    // Workbench controls + SegmentedControl + DockPanel right toggle
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        let wb = gpui_kit::ElementId::from("wb");
        w.click((wb.clone(), "sidebar-toggle"), cx);
        assert!(!view.read(cx).sidebar_open);
        w.click((wb.clone(), "back"), cx);
        assert_eq!(view.read(cx).history_pos, 0);
        assert_eq!(w.find((wb.clone(), "back")).disabled(), Some(true));
        w.click((wb, "forward"), cx);
        assert_eq!(view.read(cx).history_pos, 1);

        w.click(("seg", 1usize), cx);
        assert_eq!(view.read(cx).segment, 1);
        assert_eq!(w.find(("seg", 2usize)).disabled(), Some(true));
        w.click(("seg", 2usize), cx);
        assert_eq!(view.read(cx).segment, 1);

        // Open ConfirmDialog and confirm
        w.click("open-confirm", cx);
    })
    .unwrap();
    cx.wait_for(handle.into(), Duration::from_secs(1), |w, _| {
        w.try_find("confirm-ok").is_some()
    })
    .await;
    cx.update_window(handle.into(), |_, w, cx| {
        w.within("dialog").click("confirm-ok", cx);
    })
    .unwrap();
    cx.wait_for(handle.into(), Duration::from_secs(1), |w, _| {
        w.try_find("dialog").is_none()
    })
    .await;
    assert_eq!(cx.read_entity(&view, |v, _| v.confirmed), 1);

    // Open ConfirmDialog and cancel via Esc
    cx.update_window(handle.into(), |_, w, cx| {
        w.click("open-confirm", cx);
    })
    .unwrap();
    cx.wait_for(handle.into(), Duration::from_secs(1), |w, _| {
        w.try_find("confirm-cancel").is_some()
    })
    .await;
    cx.update_window(handle.into(), |_, w, cx| {
        w.within("dialog").click("confirm-cancel", cx);
    })
    .unwrap();
    cx.wait_for(handle.into(), Duration::from_secs(1), |w, _| {
        w.try_find("dialog").is_none()
    })
    .await;
    assert_eq!(cx.read_entity(&view, |v, _| v.canceled), 1);

    // Open ContentDialog and submit
    cx.update_window(handle.into(), |_, w, cx| {
        w.click("open-content", cx);
    })
    .unwrap();
    cx.wait_for(handle.into(), Duration::from_secs(1), |w, _| {
        w.try_find("content-dialog-ok").is_some()
    })
    .await;
    cx.update_window(handle.into(), |_, w, cx| {
        w.within("dialog").click("content-dialog-ok", cx);
    })
    .unwrap();
    cx.wait_for(handle.into(), Duration::from_secs(1), |w, _| {
        w.try_find("dialog").is_none()
    })
    .await;
    assert_eq!(cx.read_entity(&view, |v, _| v.content_saved), 1);

    // Dropdown menu keyboard selection hits destructive item
    cx.update_window(handle.into(), |_, w, cx| {
        w.click("actions-menu", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        w.press("up", cx);
        w.press("enter", cx);
    })
    .unwrap();
    assert_eq!(cx.read_entity(&view, |v, _| v.danger_hits), 1);

    // Icon dropdown triggers its item
    cx.update_window(handle.into(), |_, w, cx| {
        w.click("icon-menu", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, w, cx| {
        w.render_frame(cx);
        w.press("down", cx);
        w.press("enter", cx);
    })
    .unwrap();
    assert_eq!(cx.read_entity(&view, |v, _| v.menu_hits), 10);
}
