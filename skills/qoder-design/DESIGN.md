---
version: 1.0.0
name: Qoder Design System
description: >
  Calm, craft-first desktop and mobile interface system built on low-saturation
  natural palettes (forest green, mint, warm bee, parchment), layered neutral
  surfaces (shell -> framed content panel -> spotlight floating capsule),
  hairline borders, and a signature floating capsule dock that seamlessly morphs
  between a vertical desktop left rail and a horizontal mobile bottom bar.
default_theme: forest-light
themes:
  - forest-light
  - forest-dark
  - mint-light
  - mint-dark
  - bee-light
  - bee-dark
  - light-parchment
  - parchment-dark
  - light
colors:
  shell: "#f6f6f6"
  content: "#ffffff"
  bg-layout: "#ffffff"
  bg-container: "#ffffff"
  bg-elevated: "#f9f9f9"
  bg-spotlight: "#fafafa"
  text: "#141414"
  text-secondary: "#666666"
  border-tertiary: "#e6e6e6"
  sidebar-hover: "#0000000a"
  sidebar-active: "#00000012"
  primary: "#4b6f5a"
  action-fill: "#4b6f5a"
  action-text: "#ffffff"
  success: "#2e8b57"
  warning: "#d48806"
  error: "#cf1322"
  info: "#2f6feb"
typography:
  ui: "System UI Sans (-apple-system, Segoe UI, PingFang SC, Microsoft YaHei)"
  brand: "Instrument Sans"
  code: "JetBrains Mono / SF Mono / Cascadia Code"
  scale:
    page-title: "22px / 32px (600)"
    section-label: "14px / 20px (600)"
    body: "14px / 23px (400)"
    dense-ui: "13px / 18px (400)"
    caption: "12px / 16px (400)"
    micro-tab: "10-11px / 12px (500)"
rounded:
  panel-windows: "12px"
  panel-linux: "8px"
  card: "12px"
  nav-item: "8px"
  control-pill: "16px"
  dock-vertical: "16px"
  dock-horizontal: "22px"
  composer: "20px"
spacing:
  base: "4px"
  scale: "4 / 6 / 8 / 12 / 16 / 20 / 24 / 36"
breakpoints:
  compact-max: "600px"
  expanded-min: "940px"
---

# Qoder Design System · Visual DNA

## 1. Aesthetic Thesis ("What Makes It Feel Like Qoder")

Qoder feels like a **quiet, architectural workspace**, never a noisy SaaS dashboard:

1. **Three-tier surface depth, not heavy drop shadows**:
   - **Shell (`shell`)** holds the chrome (outer frame, sidebar).
   - **Content Panel (`content`)** floats inside the shell with a `1px` `border-tertiary` hairline and `12px` (`8px` on Linux) corner radius.
   - **Spotlight Capsule (`bg-spotlight`)** elevates the floating navigation dock so it reads as an independent, tactile instrument on both PC and mobile.
2. **Low-saturation botanical accent, strictly rationed**:
   - Default `forest-light` uses `#4b6f5a` (deep moss green). Primary color is reserved for active indicators, primary CTAs (`action-fill`), focus rings, and data emphasis—never smeared over large backgrounds or purple/neon gradients.
   - Always use `action-fill` / `action-text` for primary buttons (`mint-light` and `light-parchment` darken `action-fill` automatically to preserve >= 4.5:1 contrast).
3. **Signature Split Floating Dock + Inverted Primary Slot (Qoder 0.6.11)**:
   - On desktop/tablet (`Expanded` / `Medium`), Qoder's Dock defaults to **Split Mode**: **Navigation** stays in an upper floating capsule, **Usage & Avatar** anchor in a lower floating capsule, connected by a subtle `1px` vertical dashed line (`10px` pitch) with a hover/focus **Merge Dock** button.
   - Once **Joined**, both halves unite into one floating capsule (`bg-spotlight` + `border-tertiary`) with a compound `20×2px` **horizontal grip bar** and three signature gestures:
     1. **Split Dock**: short click on the horizontal bar (`< 2px`, or `Enter`/`Space`) splits Navigation back to the top and Usage/Avatar to the bottom.
     2. **Resize Dock (`36px–48px`)**: horizontal drag on the grip bar (`>= 2px`, or `Left`/`Right`/`Home`/`End`) proportionally scales the dock (`scale = width / 36.0`, `1.0x–1.333x`).
     3. **Move Dock (`0.0–1.0`)**: vertical drag on the bottom **Avatar** (`>= 4px`) slides the joined dock along the left rail; short click (`< 4px`) opens the profile/dock settings menu.
   - Supports independent **Dock Appearance** (`FollowTheme` / `Light` / `Dark`) and **Auto-Hide** (collapsing into a `12px`-wide edge capsule of `4px` status dots).
   - The primary quick-action slot (e.g. Create / Compose) uses an **inverted high-contrast fill** (`bg: text`, `fg: bg-spotlight`)—immediately recognizable across desktop and mobile.
4. **Quiet chrome, legible density**:
   - Secondary actions are ghost icon buttons with no resting fill; they reveal `sidebar-hover` on hover and `sidebar-active` when selected.
   - Iconography comes strictly from the 125 curated **Tabler outline/filled icons** (`stroke-width: 1.75`). Never substitute emojis for UI icons.
5. **Restrained hierarchy via whitespace and hairlines**:
   - Prefer `1px` `border-tertiary` dividers and generous padding over nested boxes-inside-boxes.

## 2. Nine Built-in Themes

| Theme Family | Light ID | Dark ID | Character |
|---|---|---|---|
| Forest (Default) | `forest-light` (`#4b6f5a`) | `forest-dark` (`#4d9c61`) | Calm pine & slate |
| Mint | `mint-light` (`#4fa98f`, btn `#277159`) | `mint-dark` (`#62c9a8`) | Fresh botanical teal |
| Bee | `bee-light` (`#0d0d0d`) | `bee-dark` (`#e0c65c`) | Editorial ink & warm honey |
| Parchment | `light-parchment` (`#c96442`, btn `#b05a3b`) | `parchment-dark` (`#e08a68`) | Warm paper & terracotta |
| Neutral Base | `light` | toggles to `forest-dark` | Clean neutral workspace |

Run `python scripts/qoder_tokens.py themes` or `export --stack <stack>` to obtain exact hex/RGBA tokens for all 9 themes and all 112 semantic roles.

## 3. Adaptive Size Classes (PC Left Dock <-> Mobile Bottom Dock)

Structure is driven by **viewport width** (`SizeClass`), never by user-agent or device brand checks:

| Size Class | Width | Frame | Floating Dock | Secondary Nav & Overlays |
|---|---|---|---|---|
| **Expanded** | `>= 940px` | Left floating dock + optional 204–260px sidebar + framed content panel (`6px` outer gutter) | **Vertical left capsule** (`44px` wide, `16px` radius, inverted first action + icons + divider) | Dropdown menus, popovers, centered modal dialogs |
| **Medium** | `600px–939px` | Left floating dock + framed content panel (secondary sidebar collapsed) | **Vertical left capsule** (primary nav with hover tooltips) | Right/left slide-over `Sheet` for secondary detail |
| **Compact** | `< 600px` | `48px` clean top bar + full-bleed content surface + bottom floating dock | **Horizontal bottom capsule** (`max-w: 420px`, `22px` radius, `>= 44px` touch targets, `<= 5` slots, centered or leading inverted CTA) | Overflow destinations inside a **Bottom Sheet**; multi-column grids collapse to 1 column; tables drop non-essential columns |

See `references/adaptive-shell.md` for full geometry, touch-target, safe-area, and interaction rules.

## 4. Non-Negotiable Anti-Patterns

- Never use hard-coded raw hex values in components when a semantic role exists.
- Never use neon/purple AI gradients, glowing borders, or emoji UI icons.
- Never scale a desktop layout down onto a 390px phone screen—restructure via `SizeClass` (vertical dock -> horizontal bottom dock, side-by-side -> stacked, hover menus -> bottom sheets).
- Never drop keyboard accessibility, focus-visible rings (`shadow-focus`), or accessible labels on icon-only dock buttons.
- Never ship primary buttons with contrast below 4.5:1 (always pair `action-fill` with `action-text`).
