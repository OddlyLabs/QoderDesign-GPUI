---
name: qoder-design
description: >
  Universal Qoder Design System skill for building calm, craft-first applications
  with authentic Qoder visual identity across any platform and screen size:
  Rust GPUI (qoder-design-gpui), Web (HTML/CSS/Tailwind/React/Vue), Flutter,
  SwiftUI, and Android Jetpack Compose. Provides exact offline design tokens
  (9 themes x 112 semantic color roles, 6 shadows, 85 metrics, 125 Tabler icons)
  and a unified adaptive shell specification where desktop left floating capsule
  docks seamlessly morph into mobile bottom floating capsule bars. Trigger when
  the user asks to build, restyle, adapt, or review an app/page/component in
  Qoder style, Qoder Design, Forest/Mint/Bee/Parchment themes, or responsive
  floating-dock / mobile-bottom-bar navigation.
metadata:
  version: "1.0.0"
  source: "QoderDesign + QoderDesign-GPUI"
---

# Qoder Design · Universal Cross-Platform Design Skill

Build applications in any tech stack that feel unmistakably **Qoder**: calm natural palettes, crisp three-tier neutral surfaces (`shell` -> framed `content` panel -> elevated `bg-spotlight` capsule), hairline `1px` borders, restrained botanical accent (`#4b6f5a` default), and a **signature floating capsule dock** that shares one navigation model between PC left rail and mobile bottom bar.

Let `$QD` denote **this skill's root directory** (the directory containing this `SKILL.md`).

---

## Step 1 · Detect Target Context (Always Do First)

Before writing any UI code, determine three things from the project workspace (or ask once if ambiguous):

1. **Stack**:
   - `Cargo.toml` with `qoder-design-gpui` or `gpui` -> read `$QD/references/stacks/gpui.md`
   - `package.json` / `.html` / `.css` / React / Vue / Tailwind -> read `$QD/references/stacks/web.md`
   - `pubspec.yaml` -> read `$QD/references/stacks/flutter.md`
   - `*.xcodeproj` / `Package.swift` / `build.gradle*` (Compose) -> read `$QD/references/stacks/native-mobile.md`
2. **Surface Mode** (choose layout posture):
   - **Operate (Workspace / Tool / App)**: use the Qoder Adaptive Shell (`shell` + floating capsule dock + optional sidebar + framed `content` panel), `13px` dense UI labels, hairline dividers, persistent focusable inputs.
   - **Read (Docs / Notes / Editorial)**: keep line length `<= 768px` (wide `968px`), `14px / 23px` reading rhythm, clean typography with `primary-bg` inline code pills.
   - **Showcase / Landing**: generous whitespace, centered framed product preview (`radius: 16px`), Instrument Sans headline, crisp CTA (`action-fill`).
3. **Theme Family** (default `forest-light` + paired `forest-dark`):
   - `forest-light` / `forest-dark` (default calm pine)
   - `mint-light` / `mint-dark` (fresh botanical teal)
   - `bee-light` / `bee-dark` (editorial black & warm honey)
   - `light-parchment` / `parchment-dark` (warm paper & terracotta)
   - `light` (neutral light, pairs with `forest-dark`)

---

## Step 2 · Pull Exact Tokens (Never Guess Hex Values)

Always inspect or export exact tokens from `$QD/data/portable.json` using the bundled zero-dependency CLI:

```bash
python "$QD/scripts/qoder_tokens.py" themes
python "$QD/scripts/qoder_tokens.py" search <role-or-hex> --theme forest-light
python "$QD/scripts/qoder_tokens.py" icons <keyword>
python "$QD/scripts/qoder_tokens.py" export --stack <css|tailwind|flutter|swiftui|compose|gpui> --theme forest-light
```

Core visual DNA and semantic role mapping live in `$QD/DESIGN.md`. Read it once per project.

---

## Step 3 · Apply Cross-Device Adaptive Architecture

Read `$QD/references/adaptive-shell.md` whenever building an app shell, navigation, or multi-viewport page.

**Non-negotiable rule: Adaptation ≠ Scaling.** Drive layout from **logical window width (`SizeClass`)**, never device model checks:

| Size Class | Width | Outer Chrome | Floating Dock Form | Overflow & Layout |
|---|---|---|---|---|
| **Expanded** | `>= 940px` | `shell` + `6px` gutter + optional `204–260px` sidebar + framed `content` panel (`12px` radius, `8px` Linux) | **Left Qoder 0.6.11 Split Dock** (default split: nav top + dashed connector/merge + usage/avatar bottom; joined: grip bar click-to-split / drag-to-resize `36–48px`, avatar drag-to-move `0–1`, auto-hide `12px` dot pill, independent appearance) | Dropdowns, popovers, centered modal dialogs, 3-column grids |
| **Medium** | `600px–939px` | `shell` + `6px` gutter + framed `content` panel (sidebar collapsed) | **Left Qoder 0.6.11 Split Dock** (primary nav with hover tooltips, full split/resize/move/auto-hide support) | Slide-over `Sheet` for secondary detail, 2-column grids |
| **Compact** | `< 600px` | Clean `48px` top bar + full-bleed `content` surface + bottom safe area | **Bottom horizontal floating capsule** (`max-w: 420px`, `22px` radius, `bg-spotlight` inheriting `appearance`, `>= 44×44px` touch targets, `<= 5` slots including inverted CTA; desktop split/resize/move preferences stay preserved) | Extra nav items, account & dock settings move into a **Bottom Sheet** (`44px+` rows); 1-column cards/forms; tables keep Name + Status + primary action only |

---

## Step 4 · Craft & Anti-Pattern Gate

Enforce every rule below before considering the UI complete:

1. **Surface restraint**: Use `shell` -> `content` -> `bg-spotlight` with `1px border-tertiary`. Avoid heavy blur/glow cards, purple/neon AI gradients, or thick decorative left accent stripes.
2. **Primary CTA contrast**: Always pair `action-fill` with `action-text` (never blindly put white text on `mint-light`'s raw `primary`).
3. **Icons**: Use Tabler icons (`stroke-width: 1.75`) from `qoder_tokens.py icons`. Never use emojis as UI icons.
4. **Controls & density**: Follow the `4px` spacing grid. Give icon-only buttons accessible labels and tooltips; preserve visible focus rings (`shadow-focus` / `2px solid primary`).
5. **Dark mode parity**: Verify both light and dark paired themes (`forest-light` + `forest-dark`); never hard-code `#fff` or `#000` inside components.
6. **Reduced motion & IME**: Respect `prefers-reduced-motion` / `set_reduce_motion`; never submit forms while an IME composition is active.

---

## Step 5 · Visual Verification Loop

Before delivering UI changes, render and inspect the real output at **all three size classes** (when a renderer/browser/screenshot harness is available):

- **Expanded**: `1180×780` (light + dark)
- **Medium**: `720×780` (verify sidebar collapse, no horizontal clipping or squeezed buttons)
- **Compact (Phone)**: `390×844` (light + dark + overflow Bottom Sheet; verify bottom floating capsule is centered, `>= 44px` touch targets, zero horizontal overflow)

For `qoder-design-gpui` repositories, run:

```bash
cargo test --locked -j 1
cargo run --locked -j 1 --example studio -- --screenshots
```

Inspect the rendered PNGs directly and fix any clipping, misaligned controls, or contrast regressions before shipping.
