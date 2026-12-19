# Stack Playbook · Rust GPUI (`qoder-design-gpui`)

Use this playbook when building native Rust desktop/companion applications with `qoder-design-gpui` (GPUI 0.3 + GPUI Kit 1.0 + `qoder-design-kit`).

## 1. Setup

```toml
[dependencies]
qoder-design-gpui = { path = "../QoderDesign-GPUI" }
```

Bootstrap once before opening the first window:

```rust
use qoder_design_gpui::{QTheme, application, init};

application().run(|cx| {
    init(cx, QTheme::default()); // forest-light; uses Platform::Linux on Linux, Windows elsewhere
    gpui_kit::component::set_locale("zh-CN"); // optional
    // open_window(...)
});
```

## 2. Adaptive Shell & Qoder 0.6.11 Split Dock (PC Rail <-> Mobile Bottom Capsule)

Hold a persistent `Entity<DockState>` in your root view (`cx.new(DockState::new)` and subscribe to `DockEvent::Changed`), then drive layout from `SizeClass::of(window)`:

```rust
use qoder_design_gpui::{DockOrientation, DockState, QThemeExt, SizeClass, column};

let ui = cx.qoder();
let size_class = SizeClass::of(window);
let dock_snap = self.dock.read(cx);
let scale = dock_snap.scale();
let dock_ui = ui.dock_palette(dock_snap.appearance());

let dock = if size_class.dock_orientation().is_vertical() {
    ui.split_dock("floating-dock", &self.dock)
        .navigation(dock_ui.scaled_dock_action("new", "plus", "New", scale).on_click(...))
        .navigation(dock_ui.scaled_dock_item("home", "layout-grid", "Home", active == 0, scale).on_click(...))
        .account(dock_ui.scaled_dock_item("usage", "bolt", "Usage", false, scale).on_click(...))
        .account(ui.dock_avatar(&self.dock, "dock-avatar", "A", "Account", cx, |w, cx| { /* menu */ }))
        .dots(dest_count, Some(active))
        .on_avatar_click(|w, cx| { /* menu on short click when joined */ })
        .into_any_element()
} else {
    dock_ui.floating_dock(DockOrientation::Horizontal)
        .child(dock_ui.dock_item("home", "layout-grid", "Home", active == 0, DockOrientation::Horizontal))
        .child(dock_ui.dock_action("new", "plus", "New", DockOrientation::Horizontal))
        .child(dock_ui.dock_item("more", "dots", "More", false, DockOrientation::Horizontal))
        .into_any_element()
};

let sidebar = size_class.is_expanded().then(|| self.sidebar(cx).into_any_element());
let content = if size_class.is_compact() {
    column().size_full().child(toolbar).child(body)
} else {
    ui.panel().child(toolbar).child(body)
};

ui.adaptive_shell(size_class, dock, sidebar, content)
```

This gives you Qoder 0.6.11's full desktop gestures out of the box (split-by-default rail with dashed connector & merge button, `< 2px` grip click to split, `>= 2px` horizontal drag resize `36–48px` + `Left`/`Right`/`Home`/`End` keyboard slider, `>= 4px` vertical avatar drag `0.0–1.0`, auto-hide `12px` dot capsule, and independent Follow/Light/Dark dock appearance), while morphing cleanly to a touch-first bottom floating capsule below `600px`.

## 3. Component Mapping

| Category | Methods on `cx.qoder()` |
|---|---|
| Adaptive & Split Dock | `SizeClass`, `DockState`, `DockAppearance`, `DockOrientation`, `split_dock`, `dock_avatar`, `dock_palette`, `scaled_dock_action`, `scaled_dock_item`, `adaptive_shell`, `floating_dock`, `dock_action`, `dock_item`, `dock_divider`, `shell`, `panel`, `toolbar`, `nav_item`, `card`, `row`, `column` |
| Window Chrome & Workbench | `window_options`, `window_frame`, `title_bar`, `workbench_controls` (`WorkbenchControls`: sidebar toggle + back/forward navigation with shortcut tooltips) |
| Forms & Inputs | `button`, `primary_button`, `icon_button`, `switch`, `checkbox`, `input`, `search_input`, `textarea`, `slider`, `progress`, `select` + `SelectOption<T>`, `form`, `field`, `radio`, `radio_group`, `number_input`, `otp_input`, `combobox`, `rating`, `color_picker`, `color_select`, `calendar`, `date_picker`, `time_field` |
| Dialogs & Overlays | `ConfirmDialog`, `ContentDialog` (`Standard`/`Compact`), `DialogSize`, `dialog`, `alert_dialog`, `dialog_header`, `dialog_footer`, `content_dialog_surface`, `TextPrompt`, `badge`, `tag`, `alert`, `notification`, `tooltip`, `shortcut_tooltip`, `popover`, `hover_card`, `menu_button`, `sheet`, `spinner`, `skeleton`, `shimmer`, `live_region` |
| Menus & Context Menus | `QContextMenuExt` (`qoder_context_menu`), `popup_menu`, `menu_item`, `menu_item_icon`, `menu_danger`, `menu_danger_icon`, `menu_label`, `menu_separator`, `dropdown_button`, `dropdown_button_with_anchor`, `icon_dropdown`, `app_menu_bar` |
| Data & Charts | `data_table`, `pagination`, `tree`, `activity`, `line_chart`, `bar_chart`, `area_chart`, `pie_chart`, `radar_chart`, `candlestick_chart`, `sankey_chart` |
| Navigation & Content | `tabs`, `segmented` (`SegmentedControl`, `SegmentedSize`), `breadcrumb`, `stepper`, `accordion`, `collapsible`, `group_box`, `separator`, `label`, `link`, `avatar`, `avatar_group`, `description_list`, `markdown`, `editor`, `diff`, `clipboard`, `status_bar`, `resizable_panel` |
| Messages & Tools | `message`, `bubble`, `message_scroller`, `attachment`, `marker`, `action_bar`, `counter`, `keycap`, `command`, `empty_state`, `settings`, `questionnaire`, `speech_button`, `speech_waveform` |
| Workspace & Lists | `sidebar`, `carousel`, `grid_layout`, `scroll_y`, `dock_area`, `DockPanel`, `DockPanelBuilder`, `dock_title`, `list`, `list_item`, `searchable_list_item`, `virtual_list`, `native_menu_button` |
| Optional Cargo Features | `syntect`, `tree-sitter`, `tree-sitter-languages`, `speech`, `decimal`, `inspector`, `test-support` |

## 4. GPUI Pitfalls to Avoid

- Create persistent states (`InputState`, `TextareaState`, `SelectState`, `SliderState`, `TableState`, `EditorState`, `DiffState`) **once** in `View::new` via `cx.new(...)`, never inside `render()`.
- Switching theme with `ui.toggled().apply(cx)` updates both `QTheme` and `gpui_kit::component::Theme` globally without destroying view state.
- Every icon-only button must call `.accessibility_label(...)` and every `QInput` must be bounded inside a flex container with `.min_w_0()`.
- Keep `window_min_size` down to `360×540` if you want desktop users to test or use the compact mobile layout live.
