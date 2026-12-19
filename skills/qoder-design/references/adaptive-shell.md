# Adaptive Shell & Qoder 0.6.11 Split Floating Dock Specification

**Core rule: Adaptation is restructuring, never scaling.**
A Qoder application uses **one single navigation & account model** (`primary CTA`, `destinations`, `account/usage/avatar`) and renders it through Qoder 0.6.11's **Split Floating Capsule Dock** on desktop/tablet and its **Bottom Floating Capsule Bar** on phone/compact screens.

---

## 1. Shared Navigation & Dock State Model

Every Qoder app declares its destinations and persistent Dock preferences once:

```text
AppNavigation {
  primary_action: Option<{ id, icon, label }>     // Inverted Qoder signature slot
  destinations:   Vec<{ id, icon, label, short_label, group }>
  account_slots:  Vec<{ id, icon, label }>        // Usage / Guide / Avatar
  active_id:      DestinationId
}

DockPreferences (persisted across desktop sessions, preserved across mobile resizes) {
  joined:     bool    // default: false (Qoder 0.6.11 Split Mode)
  width:      36..=48 // default: 36px; scale = width / 36.0 (1.0x..=1.333x)
  position:   0.0..=1.0 // vertical rail alignment when joined (0=top, 0.5=center, 1=bottom)
  auto_hide:  bool    // collapses desktop dock to a 12px edge dot capsule
  appearance: FollowTheme | Light | Dark // independent capsule surface contrast
}
```

---

## 2. Qoder 0.6.11 Desktop Split Dock Mechanics (`Expanded` & `Medium`)

### A. Two Structural Modes

1. **Split Mode (`joined = false`, Default)**:
   - **Upper Capsule (`split-dock-navigation`)** pins to the top of the left rail and holds primary actions + destinations.
   - **Lower Capsule (`split-dock-account`)** pins to the bottom of the left rail and holds usage, notifications/updates, and the user Avatar.
   - **Middle Connector (`split-dock-connector`)** spans the gap with a centered `1px` vertical dashed line (`3px` dash every `10px`) and a circular **Merge Dock (`合并 Dock`)** button (`24px`, `link` icon) that unites the two capsules into a single bar.
   - *(Web/CSS optional craft)*: When the gap shrinks below `50% width + 16px`, Qoder's CSS `border-shape: shape(...)` draws a liquid metaball neck merging the two capsules smoothly.

2. **Joined Mode (`joined = true`)**:
   - Navigation and Account unite into a single vertical capsule separated by a compound **horizontal grip bar** (`20px × 1.5–2px`, hit area `>= 10–12px` tall, `cursor: ew-resize`).
   - Vertical placement along the left rail is controlled by `position ∈ [0.0, 1.0]`:
     `offsetY = max(0, railHeight - capsuleHeight) * position` (or flexbox `flex-grow: position` above and `1 - position` below).
   - Optionally displays a subtle **lightbulb (`bulb`) trigger** for the 3-step interactive **Dock 操作指南** (dismissible via "不再展示").

### B. Three Signature Gestures (Exact Thresholds)

| Gesture | Target | Trigger & Threshold | Keyboard Equivalent | Result |
|---|---|---|---|---|
| **1. Split / Merge Dock** | Horizontal grip bar (joined) / Merge button (split) | Pointer up with `|dx| < 2px` | `Enter` / `Space` on grip handle | Toggles `joined`; navigation stays top, usage & avatar drop to bottom (or rejoin) |
| **2. Resize Dock** | Horizontal grip bar (joined) | Horizontal drag `|dx| >= 2px` | `ArrowLeft`/`ArrowRight` (`±2px`), `Home` (`36px`), `End` (`48px`) | Scales width smoothly in `36px..=48px`; buttons (`28 * scale`), icons (`16 * scale`), padding (`4 * scale`), and radius (`16 * scale`) zoom proportionally |
| **3. Move Dock** | Avatar button (joined only!) | Vertical drag `hypot(dx, dy) >= 4px` (suppresses click) | Settings sheet / snap preset | Slides joined capsule along rail: `clamp(0, 1, startPos + dy / (railH - capsuleH))`; short click (`< 4px`) opens account/dock settings menu normally |

### C. Auto-Hide Dot Capsule & Independent Appearance

- **Auto-Hide (`auto_hide = true`)**: When collapsed, the entire dock shrinks into a `12px`-wide edge capsule showing `4px × 4px` dots (one per destination; active destination tinted with `primary`, inactive `45%` subtle). Clicking or hovering the left edge expands the full Dock.
- **Independent Appearance (`FollowTheme | Light | Dark`)**: Allows floating a crisp dark capsule over a light workspace or a bright light capsule over a dark workspace by resolving the paired Qoder theme (`toggled()`).

---

## 3. Cross-Screen Mapping (`Expanded` -> `Medium` -> `Compact`)

| Class | Breakpoint | Outer Shell | Dock Form | Secondary Nav & Overlays |
|---|---|---|---|---|
| `Expanded` | `width >= 940px` | `shell` + `6px` gutter + left Split Dock + optional `204–260px` sidebar + framed `content` panel (`1px border-tertiary`) | Vertical **Split / Joined Dock** (`36–48px` scalable, movable, auto-hideable) | Dropdowns, Popovers, Right Sheets, Centered Dialogs; 3-col grids |
| `Medium` | `600px <= width < 940px` | `shell` + `6px` gutter + left Split Dock + framed `content` panel (sidebar collapsed) | Vertical **Split / Joined Dock** (acts as primary nav with tooltips) | Right Slide-over Sheets; 2-col grids |
| `Compact` | `width < 600px` | `48px` clean top bar + full-bleed `content` surface + bottom safe area | **Bottom Horizontal Floating Capsule** (`max-w: 420px`, `22px` radius, `bg-spotlight`, inherits `appearance`, max **5 slots** including centered/leading inverted CTA + `More`) | **Do not port desktop split/resize/avatar-drag gestures to touch bars.** Route overflow destinations, account, usage, and dock appearance settings into a **Bottom Sheet** (`>= 44px` rows). Preserve desktop `joined`/`width`/`position` state intact when returning to `>= 600px`. |

---

## 4. Floating Capsule Geometry Reference

| Token / Property | Vertical Rail (`36px` base, multiply by `scale = width / 36`) | Horizontal Mobile Bar (`Compact < 600px`) |
|---|---|---|
| Background | `bg-spotlight` (via `dock_palette(appearance)`) | `bg-spotlight` (via `dock_palette(appearance)`) |
| Border | `1px solid border-tertiary` | `1px solid border-tertiary` |
| Elevation | `shadow-border` | `shadow-raised` |
| Capsule Width | `36px..=48px` | `min(100% - 24px, 420px)` |
| Capsule Radius | `16px * scale` | `22px` |
| Capsule Padding | `4px * scale` | `5px 6px` |
| Inverted CTA (`dock_action`) | `28px * scale`, radius `12px * scale`, icon `16px * scale` | `44×44px`, radius `16px`, icon `18px` |
| Nav Slot (`dock_item`) | `28px * scale`, radius `11px * scale`, icon `16px * scale` | `flex: 1`, `min-w: 48px`, `h: 46px`, icon `18px` + `10px` caption |
| Grip Handle (`dock-handle`) | `20px * scale` × `2px` bar inside `12px * scale` `ew-resize` hit zone | Omitted on touch bar |
| Split Connector | `1px × 3px` vertical dashes @ `10px` pitch + `24px * scale` Merge button | Omitted on touch bar |
| Auto-Hide Pill | `12px` wide, `4px` dots, `4px` gap, `rounded-full` | Omitted on touch bar |

---

## 5. Content Restructuring Rules for `Compact` (`< 600px`)

1. **Top Toolbar (`48px`)**: Brand mark + bold current page title on left; compact theme dot + dark-mode toggle on right (drop full breadcrumbs).
2. **Cards & Featured Strips**: Stack `1-up` vertically or use horizontal scroll-snap cards.
3. **Tables & Lists**: Keep primary name, primary status, and 1–2 high-frequency actions; drop secondary columns.
4. **Search & Filter Bars**: Stack title above a full-width row (`search: flex-1`, `filter: 112px`).
5. **Touch & Safe Areas**: Every interactive control `>= 44×44px` hit target; respect `env(safe-area-inset-bottom)` / system gesture insets; hide hover-only `<kbd>` hints.
