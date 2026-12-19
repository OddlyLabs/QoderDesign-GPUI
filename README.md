<div align="center">

# Qoder Design GPUI

**面向 Rust 原生桌面应用的 Qoder 0.6.11 风格设计系统与组件库**

一行依赖接入 **GPUI 0.3 + GPUI Kit 1.0**、**9 套主题 × 112 个语义色角色**、**125 枚 Tabler 图标**、**Qoder 0.6.11 桌面交互规范**，以及「PC 左侧悬浮坞 ↔ 手机底部悬浮胶囊」三档自适应外壳。

<p>
  <a href="rust-toolchain.toml"><img src="https://img.shields.io/badge/Rust-1.100%2B-orange?style=flat-square&logo=rust" alt="Rust 1.100+"></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/GPUI-0.3%20%C2%B7%20Kit%201.0-4b6f5a?style=flat-square" alt="GPUI 0.3 · Kit 1.0"></a>
  <a href="#九套内置主题与令牌"><img src="https://img.shields.io/badge/Themes-9%20%C3%97%20112%20roles-277159?style=flat-square" alt="9 Themes × 112 roles"></a>
  <a href="docs/screenshots/icons-light.png"><img src="https://img.shields.io/badge/Tabler%20Icons-125%20SVG-3b6e8c?style=flat-square" alt="125 Tabler Icons"></a>
  <a href="src/lib.rs"><img src="https://img.shields.io/badge/unsafe-forbidden-2e8b57?style=flat-square" alt="unsafe forbidden"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-666666?style=flat-square" alt="MIT License"></a>
</p>

<p>
  <a href="#核心亮点">核心亮点</a> ·
  <a href="#视觉画廊">视觉画廊</a> ·
  <a href="#快速体验松间-studio">运行 Studio</a> ·
  <a href="#快速接入">快速接入</a> ·
  <a href="#组件与能力全景">组件全景</a> ·
  <a href="#九套内置主题与令牌">主题令牌</a> ·
  <a href="#跨技术栈设计-skill">跨端 Skill</a> ·
  <a href="#可选-cargo-特性">可选特性</a> ·
  <a href="#开发与验证">开发验证</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/projects-dark.png">
  <img src="docs/screenshots/projects-light.png" width="100%" alt="松间 Studio 项目库 — 支持亮暗色自适应、Qoder 0.6.11 分离式悬浮坞、状态筛选与数据表">
</picture>

<sub>上图为 Windows 原生 GPUI 渲染实拍（1180 × 780 逻辑像素），自动跟随 GitHub 亮/暗模式切换。</sub>

</div>

---

## 核心亮点

- **克制的 Qoder 视觉 DNA，一键全局换肤**
  基于上游通用设计库 [OddlyLabs/QoderDesign](https://github.com/OddlyLabs/QoderDesign)，内置 **9 套主题 × 112 个语义色角色 × 6 组阴影配方**，以及 Linux / Windows 平台表面映射。调用 `ui.toggled().apply(cx)` 即可在不丢失输入状态的情况下瞬时切换全应用明暗主题。
- **忠实还原 Qoder 0.6.11 桌面交互细节**
  - **分离式 / 可调大小悬浮坞（`SplitDock`）**：默认拆分（导航居顶、用量与头像贴底、中间虚线与合并按钮）；合并后支持点横杠拆分、拖横杠在 `36–48px` 内等比缩放（支持键盘方向键 / `Home` / `End`）、拖头像上下滑动、独立明暗外观与 `12px` 贴边圆点自动隐藏。
  - **无边框窗口与工作台 Chrome**：原生 Windows / Linux 窗口控制按钮与 macOS 红绿灯安全区（`title_bar` / `window_frame` / `window_options`），配合侧栏折叠 + 前进/后退 + 快捷键提示控制簇（`workbench_controls`）。
  - **分层弹窗与破坏性确认**：对齐 Qoder 0.6.11 `ContentDialog`（Standard / Compact 双形态、工具栏、底栏左侧槽位）与 `ConfirmDialog`（默认防误触关闭、危险色操作与键盘 `Enter`/`Esc`）。
  - **右键菜单与工作区控件**：`QContextMenuExt`（鼠标右键 + `Shift+F10`）、右侧勾选标记、`14px` 图标危险项、`ShortcutTooltip`、分段切换（`SegmentedControl`）与零样板 IDE 多面板停靠区（`DockPanel` / `dock_area`）。
- **三档逻辑宽度自适应（PC 左侧坞 ↔ 手机底部胶囊）**
  由逻辑窗口宽度 `SizeClass` 驱动结构重组而非等比缩放：宽屏（`>= 940px`）显示悬浮坞 + 二级侧栏 + 内容面板；中屏（`600–939px`）自动收起二级侧栏；紧凑宽度（`< 600px`，最小支持 `360px`）自动形变为底部横向悬浮胶囊栏与底部抽屉。
- **高覆盖桌面控件 + 零 `unsafe` 工程保障**
  全库 `#![forbid(unsafe_code)]`，除 Qoder 封装层外直接透出 `gpui`、`component` 与 `design`，配套无头 GPUI 交互测试与自动化真机渲染截图管线。
- **附带跨栈设计 Skill & 离线 Token CLI**
  仓库内置 [skills/qoder-design](skills/qoder-design/SKILL.md) 与零依赖脚本 [qoder_tokens.py](skills/qoder-design/scripts/qoder_tokens.py)，可将同一套 Qoder 令牌与自适应布局规范直接导出到 **CSS / Tailwind / Flutter / SwiftUI / Android Compose / GPUI**。

---

## 视觉画廊

<table>
  <tr>
    <td width="50%">
      <img src="docs/screenshots/dock-joined-light.png" width="100%" alt="Qoder 0.6.11 合并态悬浮坞（拖拽缩放与上下定位）">
      <div align="center"><sub><b>Qoder 0.6.11 合并态悬浮坞</b> · 36–48px 缩放与垂直定位</sub></div>
    </td>
    <td width="50%">
      <img src="docs/screenshots/dock-guide-light.png" width="100%" alt="Dock 3 步操作指南弹窗">
      <div align="center"><sub><b>Dock 3 步交互指南</b> · 拆分 / 调大小 / 移动</sub></div>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="docs/screenshots/workspace-light.png" width="100%" alt="工作台控制条、分段切换与多面板工作区">
      <div align="center"><sub><b>工作台 Chrome & 分段切换</b> · 侧栏控制、轮播、网格与 DockArea</sub></div>
    </td>
    <td width="50%">
      <img src="docs/screenshots/feedback-light.png" width="100%" alt="反馈、菜单、确认弹窗与内容弹窗">
      <div align="center"><sub><b>浮层、右键菜单与分层弹窗</b> · Dropdown / ConfirmDialog / ContentDialog</sub></div>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="docs/screenshots/charts-light.png" width="100%" alt="内置 7 类数据图表">
      <div align="center"><sub><b>数据可视化</b> · 折线 / 柱状 / 面积 / 饼图 / 雷达 / K 线 / 桑基图</sub></div>
    </td>
    <td width="50%">
      <img src="docs/screenshots/themes-light.png" width="100%" alt="9 套主题与 112 个可搜索颜色角色">
      <div align="center"><sub><b>9 套主题与 112 色角色</b> · 支持平台切换与一键复制 RGBA</sub></div>
    </td>
  </tr>
</table>

<table>
  <tr>
    <td width="33.3%">
      <img src="docs/screenshots/mobile-light.png" width="100%" alt="紧凑宽度亮色底部悬浮胶囊栏">
      <div align="center"><sub><b>Compact 亮色</b> · 390 × 844 底部胶囊</sub></div>
    </td>
    <td width="33.3%">
      <img src="docs/screenshots/mobile-dark.png" width="100%" alt="紧凑宽度暗色底部悬浮胶囊栏">
      <div align="center"><sub><b>Compact 暗色</b> · 自动配对森林暗色</sub></div>
    </td>
    <td width="33.3%">
      <img src="docs/screenshots/mobile-sheet-light.png" width="100%" alt="紧凑宽度底部抽屉导航">
      <div align="center"><sub><b>溢出底部抽屉</b> · >= 44px 触控行高</sub></div>
    </td>
  </tr>
</table>

<details>
<summary><b>展开全部 24 张原生渲染截图索引</b></summary>

<br>

- 亮暗主界面：[projects-light](docs/screenshots/projects-light.png) · [projects-dark](docs/screenshots/projects-dark.png) · [compact-light](docs/screenshots/compact-light.png)
- Qoder 0.6.11 悬浮坞：[dock-joined-light](docs/screenshots/dock-joined-light.png) · [dock-guide-light](docs/screenshots/dock-guide-light.png)
- 手机 / 紧凑宽度：[mobile-light](docs/screenshots/mobile-light.png) · [mobile-dark](docs/screenshots/mobile-dark.png) · [mobile-sheet-light](docs/screenshots/mobile-sheet-light.png)
- 组件与业务场景：[controls-light](docs/screenshots/controls-light.png) · [fields-light](docs/screenshots/fields-light.png) · [select-light](docs/screenshots/select-light.png) · [feedback-light](docs/screenshots/feedback-light.png) · [table-light](docs/screenshots/table-light.png) · [charts-light](docs/screenshots/charts-light.png) · [navigation-light](docs/screenshots/navigation-light.png) · [content-light](docs/screenshots/content-light.png) · [content-dark](docs/screenshots/content-dark.png) · [messages-light](docs/screenshots/messages-light.png) · [workspace-light](docs/screenshots/workspace-light.png) · [collections-light](docs/screenshots/collections-light.png)
- 主题、图标与校验：[themes-light](docs/screenshots/themes-light.png) · [icons-light](docs/screenshots/icons-light.png) · [prompt-light](docs/screenshots/prompt-light.png) · [prompt-error](docs/screenshots/prompt-error.png)

</details>

---

## 快速体验：松间 Studio

仓库内置交互式组件与主题工作台 **松间 Studio**，可直接体验全部控件、检索颜色色值、复制 Tabler 图标调用代码、拖动缩放窗口观察三档自适应切换。

### 环境要求

- Git、rustup 与系统编译工具链（仓库通过 [rust-toolchain.toml](rust-toolchain.toml) 锁定 **Rust 1.100.1**）
- Windows：MSVC 工具链与 Windows SDK；Linux：桌面图形环境与中文字体（如 `fonts-noto-cjk`）

### 运行示例

```sh
# 启动完整组件与主题探索器（默认森林亮色）
cargo run --locked -j 1 --example studio

# 以指定主题启动（例如薄荷暗色 / 蜜色暗色 / 羊皮纸）
cargo run --locked -j 1 --example studio -- mint-dark

# 运行极简 Hello 示例
cargo run --locked -j 1 --example hello
```

> `-j 1` 用于限制 Cargo 并发编译任务数，避免在内存紧张的机器上编译 GPUI 时占满内存。

<details>
<summary><b>在松间 Studio 里可以体验哪些交互？</b></summary>

| 模块 | 体验项 |
| --- | --- |
| **Qoder 0.6.11 侧边导航坞** | 默认拆分：导航胶囊居顶，用量与头像贴底，中间虚线带「合并 Dock」按钮。合并后：① **点横杠**拆分；② **左右拖横杠**（或键盘方向键 / `Home` / `End`）在 `36–48px` 缩放；③ **上下拖头像**移动整条 Dock；短点头像打开设置抽屉（样式分段切换 / 自动隐藏），点灯泡打开 3 步指南 |
| **项目库、收藏与归档** | `Ctrl+F`（macOS `⌘F`）查找，`Ctrl+N` 新建；点击项目名重命名，点击状态徽标行内编辑进度，回车提交、`Esc` 取消 |
| **反馈与弹窗** | 试用「评审状态」下拉菜单、「`...`」危险操作菜单、右键菜单、破坏性 `ConfirmDialog`、分层 `ContentDialog`、Popover 与抽屉 `Sheet` |
| **工作区与停靠面板** | 顶部体验 `WorkbenchControls`（侧栏折叠 + 前进/后退）与 `SegmentedControl`，切到「停靠」标签体验多面板 `DockArea` |
| **主题与图标库** | 切换 9 套主题与 Linux/Windows 平台映射，搜索 `primary` / `shell` / `#4B6F5A` 一键复制 `#RRGGBBAA`；搜索 `star` 一键复制 `icon("star-filled")` |

</details>

---

## 快速接入

### 1. 添加依赖

当前版本为 `0.1.0`（尚未发布到 crates.io），可通过 Git 或本地路径直接引入，只需一个直接依赖：

```toml
[dependencies]
# 通过 Git 引入
qoder-design-gpui = { git = "https://github.com/OddlyLabs/QoderDesign-GPUI.git" }

# 或与仓库并排放置时使用本地路径
# qoder-design-gpui = { path = "../QoderDesign-GPUI" }
```

可参考独立验证项目 [tests/consumer/Cargo.toml](tests/consumer/Cargo.toml) 与 [examples/hello.rs](examples/hello.rs)。

### 2. 最小可运行应用（含无边框标题栏与主题切换）

```rust
use qoder_design_gpui::{
    QTheme, QThemeExt, SwitchSize, application, column, init, row, window_options,
    gpui::{Context, Window, prelude::*, px, size},
};

struct AppView;

impl Render for AppView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = cx.qoder();
        ui.window_frame(
            window,
            cx,
            column()
                .size_full()
                .child(ui.title_bar().child(row().gap(px(8.)).child("我的 Qoder 应用")))
                .child(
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
                        ),
                ),
        )
    }
}

fn main() {
    application().run(|cx| {
        init(cx, QTheme::default());
        let opts = window_options(size(px(960.), px(640.)), cx);
        qoder_design_gpui::gpui::open_window(opts, cx, |window, cx| {
            window.set_window_title("Qoder Design");
            cx.new(|_| AppView)
        })
        .detach_and_log_err(cx);
    });
}
```

### 3. 破坏性确认弹窗、分层内容弹窗与右键菜单

```rust
use qoder_design_gpui::{
    ConfirmDialog, ContentDialog, DialogSize, QContextMenuExt, Tone,
    gpui::{App, Window, div, prelude::*},
};

// 1) Qoder 0.6.11 破坏性确认弹窗（默认防遮罩误关）
fn confirm_delete(window: &mut Window, cx: &mut App) {
    ConfirmDialog::new("删除工作区", "移除后本地缓存将被清空，且无法撤销。")
        .size(DialogSize::Small)
        .destructive(true)
        .icon("alert-triangle", Tone::Danger)
        .actions("取消", "删除")
        .open(window, cx, |_, _| true);
}

// 2) Qoder 0.6.11 分层内容弹窗（支持工具栏与底栏左侧槽位）
fn open_export(window: &mut Window, cx: &mut App) {
    ContentDialog::new("导出配置")
        .description("包含当前主题、窗口布局与快捷键映射")
        .actions("取消", "导出")
        .open(window, cx, |_, _, _| div().child("表单字段区域").into_any_element());
}

// 3) 右键菜单（同时支持 Shift+F10 键盘呼出、右侧勾选与危险项）
fn item_with_menu() -> impl IntoElement {
    div()
        .id("doc-row")
        .child("设计规范.md")
        .qoder_context_menu(|ui, menu, _, _| {
            menu.item(ui.menu_item_icon("pencil", "重命名"))
                .item(ui.menu_separator())
                .item(ui.menu_danger_icon("trash", "删除"))
        })
}
```

### 4. 带类型值的下拉选择

用 `SelectOption::new(30u8, "高").badge(Tone::Warning)` 可在触发器与下拉列表中展示带语义徽标的文本，同时在回调中直接读取强类型值 `Some(30)`。在视图初始化时创建一次 `SelectState` 并复用，订阅 `SelectEvent::Confirm` 即可响应确认。完整示例见 [examples/studio/library.rs](examples/studio/library.rs) 与 [tests/native.rs](tests/native.rs)。

---

## 组件与能力全景

| 类别 | 模块与核心接口 |
| --- | --- |
| **自适应外壳与 Qoder 0.6.11 悬浮坞** | [src/adaptive.rs](src/adaptive.rs) — `SizeClass`、`DockState`、`DockAppearance`、`DockOrientation`、`SplitDock`、`split_dock`、`dock_avatar`、`dock_palette`、`adaptive_shell`、`floating_dock`、`dock_action`、`dock_item` |
| **无边框标题栏与工作台 Chrome** | [src/chrome.rs](src/chrome.rs) — `window_options`、`window_frame`、`title_bar`、`workbench_controls`、`WorkbenchControls` |
| **通用弹窗、确认框与模态输入** | [src/dialog.rs](src/dialog.rs) & [src/prompt.rs](src/prompt.rs) — `ConfirmDialog`、`ContentDialog`、`DialogSize`、`ContentDialogVariant`、`dialog`、`alert_dialog`、`dialog_header`、`dialog_footer`、`TextPrompt` |
| **右键菜单、下拉菜单与系统菜单栏** | [src/menu.rs](src/menu.rs) — `QContextMenuExt`（`qoder_context_menu`）、`popup_menu`、`menu_item`、`menu_item_icon`、`menu_danger`、`menu_danger_icon`、`menu_label`、`menu_separator`、`dropdown_button`、`icon_dropdown`、`app_menu_bar`、`shortcut_tooltip` |
| **窗口与基础布局** | [src/layout.rs](src/layout.rs) — `shell`、`panel`、`toolbar`、`nav_item`、`card`、`table_header`、`table_row`、`empty`、`activity`、`theme_card`、`row`、`column` |
| **基础控件与状态徽标** | [src/controls.rs](src/controls.rs) — `button`、`primary_button`、`icon_button`、`switch`、`switch_with_state`、`checkbox`、`input`、`search_input`、`textarea`、`slider`、`progress`、`badge`、`tone`、`icon`、`try_icon` |
| **复合表单与日期时间** | [src/fields.rs](src/fields.rs) & [src/select.rs](src/select.rs) — `form`、`field`、`radio`、`radio_group`、`number_input`、`otp_input`、`select` + `SelectOption<T>`、`combobox`、`rating`、`color_picker`、`color_select`、`calendar`、`date_picker`、`time_field` |
| **浮层、通知与加载骨架** | [src/feedback.rs](src/feedback.rs) — `alert`、`notification`、`tag`、`live_region`、`spinner`、`skeleton`、`shimmer`、`tooltip`、`popover`、`hover_card`、`menu_button`、`sheet` |
| **数据表、树与 7 类图表** | [src/data.rs](src/data.rs) — 虚拟化 `data_table`、`pagination`、`tree`、`line_chart`、`bar_chart`、`area_chart`、`pie_chart`、`radar_chart`、`candlestick_chart`、`sankey_chart` |
| **导航、分段切换与信息展示** | [src/navigation.rs](src/navigation.rs) — `tabs`、`segmented`（`SegmentedControl` / `SegmentedSize`）、`breadcrumb`、`stepper`、`accordion`、`collapsible`、`group_box`、`separator`、`label`、`link`、`avatar`、`avatar_group`、`description_list` |
| **文档、代码编辑器与 Diff** | [src/content.rs](src/content.rs) — `markdown`、`editor`、`diff`、`clipboard`、`status_bar`、`resizable_panel` |
| **AI 消息流与工具区** | [src/messages.rs](src/messages.rs) & [src/tools.rs](src/tools.rs) — `message`、`bubble`、`message_scroller`、`attachment`、`marker`、`action_bar`、`counter`、`keycap`、`command`、`empty_state`、`settings`、`questionnaire`、`speech_button`、`speech_waveform` |
| **工作区、IDE 停靠与虚拟列表** | [src/workspace.rs](src/workspace.rs) & [src/collections.rs](src/collections.rs) — `sidebar`、`carousel`、`grid_layout`、`scroll_y`、`dock_area`、`DockPanel`、`DockPanelBuilder`、`dock_title`、`list`、`list_item`、`searchable_list_item`、`virtual_list`、`native_menu_button` |

> **状态持有约定**：`InputState`、`TextareaState`、`SelectState`、`SliderState`、`TableState`、`EditorState`、`DiffState`、`DockState` 等实体应在视图初始化时通过 `cx.new(...)` 创建一次并在 `render` 中复用，确保切换主题或重绘时状态与输入焦点不丢失。

---

## 九套内置主题与令牌

| 主题家族 | 亮色 ID | 暗色 ID | 视觉气质 |
| --- | --- | --- | --- |
| **森林（默认）** | `forest-light`（`#4b6f5a`） | `forest-dark`（`#4d9c61`） | 克制松林与石板灰 |
| **薄荷** | `mint-light`（`#4fa98f`） | `mint-dark`（`#62c9a8`） | 清爽植物青绿 |
| **蜜色** | `bee-light`（`#0d0d0d`） | `bee-dark`（`#e0c65c`） | 刊物墨黑与暖蜜金 |
| **羊皮纸** | `light-parchment`（`#c96442`） | `parchment-dark`（`#e08a68`） | 温润纸感与陶土色 |
| **中性基础** | `light` | 切换至 `forest-dark` | 简洁中性工作台 |

- `dark` 是 `forest-dark` 的别名；`QTheme::native(id)` 在 Linux 上自动启用 Linux 样式映射，其余桌面系统采用 Windows 基准。
- 已知角色使用 `ui.role("primary")` 读取，外部动态名称使用 `ui.get(name)` 安全查询；保留原始透明通道可用 `ui.source().color_on(ui.platform(), "shell")`。
- 按钮与主操作请始终使用 `action-fill` / `action-text`（`mint-light` 与 `light-parchment` 已自动压暗按钮填充色以保证 ≥ 4.5:1 对比度）。

---

## 可选 Cargo 特性

默认特性集为空（零额外编译开销）。需要代码高亮、系统语音识别、高精度小数、元素调试器或无头测试工具时，可在 `Cargo.toml` 按需开启：

```toml
[dependencies]
qoder-design-gpui = { git = "https://github.com/OddlyLabs/QoderDesign-GPUI.git", features = ["syntect", "speech"] }
```

| 特性名 | 透传底层能力 | 适用场景 |
| --- | --- | --- |
| `syntect` | `gpui-kit/syntect` | `editor` / `diff` 语法高亮 |
| `tree-sitter` | `gpui-kit/tree-sitter` | Tree-sitter 增量语法解析基础 |
| `tree-sitter-languages` | `gpui-kit/tree-sitter-languages` | 多语言 Tree-sitter 语法包 |
| `speech` | `gpui-kit/speech` | `speech_button` / `speech_waveform` 原生语音识别 |
| `decimal` | `gpui-kit/decimal` | 财务 / 数值高精度小数支持 |
| `inspector` | `gpui-kit/inspector` | 开发态 GPUI 实时元素检查器 |
| `test-support` | `gpui-kit/test-support` | 下游应用编写无头 GPUI 交互测试 |

---

## 跨技术栈设计 Skill

为了区分“原生组件代码”与“跨端设计资产”，本仓库的覆盖范围如下：

| 层次 | 位置 | 语言与平台覆盖 |
| --- | --- | --- |
| **原生组件库代码** | `src/`（`qoder-design-gpui`） | **Rust 桌面原生应用**（Windows / macOS / Linux，支持 `< 600px` 紧凑视口自适应） |
| **跨栈设计 Skill & Token CLI** | [skills/qoder-design](skills/qoder-design/SKILL.md) | **Web（CSS / Tailwind / React / Vue）、Flutter（Dart）、SwiftUI（Swift）、Android Jetpack Compose（Kotlin）、Rust GPUI** 的统一视觉规范、自适应蓝图与离线 Token 导出器 |

零依赖 CLI（仅需 Python 3 标准库）可直接从 [portable.json](skills/qoder-design/data/portable.json) 检索颜色、指标与 125 枚图标，并导出目标栈令牌代码：

```sh
python skills/qoder-design/scripts/qoder_tokens.py themes
python skills/qoder-design/scripts/qoder_tokens.py search primary --theme forest-light
python skills/qoder-design/scripts/qoder_tokens.py icons sidebar
python skills/qoder-design/scripts/qoder_tokens.py export --stack tailwind --theme forest-light
python skills/qoder-design/scripts/qoder_tokens.py export --stack flutter --theme forest-dark
python skills/qoder-design/scripts/qoder_tokens.py export --stack swiftui --theme bee-light
python skills/qoder-design/scripts/qoder_tokens.py export --stack compose --theme light-parchment
```

详细文档：
- [SKILL.md](skills/qoder-design/SKILL.md) 与 [DESIGN.md](skills/qoder-design/DESIGN.md)：视觉 DNA、9 套主题体系与反模式门禁
- [references/adaptive-shell.md](skills/qoder-design/references/adaptive-shell.md)：`Expanded` / `Medium` / `Compact` 几何规范与 Qoder 0.6.11 Split Dock 手势阈值
- 技术栈手册：[gpui.md](skills/qoder-design/references/stacks/gpui.md) · [web.md](skills/qoder-design/references/stacks/web.md) · [flutter.md](skills/qoder-design/references/stacks/flutter.md) · [native-mobile.md](skills/qoder-design/references/stacks/native-mobile.md)

---

## 仓库结构

```text
QoderDesign-GPUI/
├── src/                    # qoder-design-gpui 核心库（零 unsafe）
│   ├── theme.rs            # 9 套主题 × 112 语义色 × 6 阴影映射
│   ├── adaptive.rs         # SizeClass 三档自适应外壳 & Qoder 0.6.11 SplitDock
│   ├── chrome.rs           # 无边框窗口选项、WindowBorder、TitleBar 与 WorkbenchControls
│   ├── dialog.rs / prompt.rs  # ConfirmDialog、ContentDialog 与 TextPrompt
│   ├── menu.rs             # 右键菜单、下拉菜单、应用菜单栏与 ShortcutTooltip
│   ├── controls.rs / fields.rs / select.rs   # 基础控件、表单与强类型下拉
│   ├── feedback.rs / navigation.rs / data.rs # 浮层、分段切换、数据表与 7 类图表
│   ├── content.rs / messages.rs / tools.rs   # Markdown、编辑器、Diff、AI 消息与工具
│   └── workspace.rs / collections.rs         # DockPanel/DockArea、网格与虚拟列表
├── examples/
│   ├── hello.rs            # 最小接入示例
│   └── studio/             # 松间 Studio（交互式组件目录、主题/图标检索与截图渲染器）
├── tests/
│   ├── native.rs           # 无头 GPUI 原生组件集成测试
│   └── consumer/           # 独立消费方 Cargo 工程（仅依赖 qoder-design-gpui）
├── skills/qoder-design/    # 跨栈 AI 设计 Skill、portable.json 与 qoder_tokens.py
└── docs/screenshots/       # Windows 原生 GPUI 实拍预览图
```

---

## 开发与验证

提交改动前，运行以下完整检查链：

```sh
cargo fmt --all -- --check
cargo clippy --locked -j 1 --all-targets -- -D warnings
cargo test --locked -j 1
cargo build --locked -j 1 --examples
cargo build --locked -j 1 --manifest-path tests/consumer/Cargo.toml
cargo doc --locked -j 1 --no-deps
cargo run --locked -j 1 --example studio -- --screenshots
```

- `cargo test` 覆盖库单元测试、原生集成测试（`tests/native.rs`）、松间 Studio 交互测试与文档示例测试。
- `--screenshots` 在隐藏原生窗口中调用真实 GPUI 渲染器，将全部尺寸（`1180 × 780`、`720 × 780`、`390 × 844`）PNG 输出至 `target/screenshots/`，核查视觉无回归后再同步至 `docs/screenshots/`。

---

## 致谢与许可

- 设计令牌与视觉参考源自通用设计库 [OddlyLabs/QoderDesign](https://github.com/OddlyLabs/QoderDesign)，底层渲染与基础控件基于 [GPUI Kit](https://github.com/longbridge/gpui-kit)（GPUI 0.3 + GPUI Kit 1.0）。
- 本项目为非官方设计参考与开源组件实现，采用 [MIT License](LICENSE) 开源；另见 [Qoder Design Kit 许可](licenses/MIT-Qoder-Design-Kit.txt) 与 [Tabler Icons 许可](licenses/MIT-Tabler-Icons.txt)。
