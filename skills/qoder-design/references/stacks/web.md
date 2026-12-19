# Stack Playbook · Web (HTML / CSS / Tailwind / React / Vue)

Use this playbook for web apps, Electron/Tauri frontends, PWAs, and responsive dashboards.

## 1. Generate Exact Tokens First

Never guess colors. Export tokens directly from `data/portable.json`:

```bash
python "$QD/scripts/qoder_tokens.py" export --stack css --theme forest-light -o src/styles/qoder-light.css
python "$QD/scripts/qoder_tokens.py" export --stack css --theme forest-dark  -o src/styles/qoder-dark.css
# Or Tailwind CSS v4 @theme:
python "$QD/scripts/qoder_tokens.py" export --stack tailwind --theme forest-light
```

Pair light and dark scopes via `:root[data-theme="forest-light"]` and `:root[data-theme="forest-dark"]`. Persist only the theme ID string in `localStorage`.

## 2. Adaptive Shell & Qoder 0.6.11 Split Dock CSS Blueprint

Use **container queries** (preferred) or viewport media queries at `600px` and `940px`. On desktop/tablet (`>= 600px`), implement Qoder 0.6.11's **Split Dock** grid (`split-dock-sections` + dashed connector + compound grip resize `36–48px` + avatar vertical move `0–1`):

```css
.q-shell {
  --q-dock-width: 36px; /* 36px..48px; scale = var(--q-dock-width) / 36px */
  --q-dock-scale: 1;
  --q-dock-pos: 0.5;    /* 0..1 vertical placement when joined */
  display: grid;
  height: 100dvh;
  background: var(--q-shell);
  color: var(--q-text);
  font: 400 13px/1.5 -apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Microsoft YaHei", sans-serif;
  padding: 6px;
  gap: 6px;
  grid-template-columns: var(--q-dock-width) 210px minmax(0, 1fr);
}

/* Split Dock vertical rail (default: data-joined="false") */
.q-split-dock {
  display: grid;
  height: 100%;
  min-height: 0;
  grid-template-columns: max-content;
  grid-template-rows: minmax(0, max-content) minmax(24px, 1fr) auto minmax(0, 0fr);
  transition: grid-template-rows 0.34s cubic-bezier(0.32, 0, 0.16, 1);
}
.q-split-dock[data-joined="true"] {
  grid-template-rows: minmax(0, max-content) minmax(16px, 0fr) auto minmax(0, 1fr);
}
.q-split-dock[data-joined="true"] .q-split-dock-body {
  translate: 0 calc(max(0px, var(--rail-h, 100%) - 100%) * var(--q-dock-pos));
}

.q-dock-connector {
  position: relative;
  display: grid;
  place-items: center;
}
.q-split-dock[data-joined="false"] .q-dock-connector::before {
  content: "";
  position: absolute;
  inset-block: 6px;
  width: 1px;
  background: linear-gradient(to bottom, transparent 35%, var(--q-border-tertiary) 35% 65%, transparent 65%) center / 100% 10px round;
}
.q-dock-grip {
  width: 100%;
  height: 12px;
  display: grid;
  place-items: center;
  cursor: ew-resize;
  touch-action: none;
}
.q-dock-grip::after {
  content: "";
  width: calc(20px * var(--q-dock-scale));
  height: 2px;
  border-radius: 999px;
  background: color-mix(in srgb, var(--q-text) 24%, transparent);
}
.q-dock-grip:is(:hover, :focus-visible, [data-resizing="true"])::after {
  background: color-mix(in srgb, var(--q-text) 60%, transparent);
}

.q-dock {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: calc(4px * var(--q-dock-scale));
  padding: calc(4px * var(--q-dock-scale));
  border-radius: calc(16px * var(--q-dock-scale));
  background: var(--q-bg-spotlight);
  border: 1px solid var(--q-border-tertiary);
  box-shadow: 0 1px 2px rgb(0 0 0 / 0.06);
}

.q-dock-action {
  width: calc(28px * var(--q-dock-scale));
  height: calc(28px * var(--q-dock-scale));
  border-radius: calc(12px * var(--q-dock-scale));
  background: var(--q-text);
  color: var(--q-bg-spotlight);
}

.q-panel {
  min-width: 0;
  min-height: 0;
  display: flex;
  flex-direction: column;
  background: var(--q-content);
  border: 1px solid var(--q-border-tertiary);
  border-radius: var(--q-content-radius, 12px);
  overflow: hidden;
}

/* Medium (600px..939px): hide secondary sidebar, keep left Split Dock */
@media (max-width: 939.98px) {
  .q-shell { grid-template-columns: var(--q-dock-width) minmax(0, 1fr); }
  .q-sidebar { display: none; }
}

/* Compact (<600px): full-bleed panel + floating bottom capsule dock */
@media (max-width: 599.98px) {
  .q-shell {
    display: flex;
    flex-direction: column;
    padding: 0;
    gap: 0;
    background: var(--q-content);
  }
  .q-panel {
    flex: 1;
    border: 0;
    border-radius: 0;
  }
  .q-dock-wrap {
    position: sticky;
    bottom: 0;
    padding: 6px 12px calc(12px + env(safe-area-inset-bottom));
    display: flex;
    justify-content: center;
    background: var(--q-content);
  }
  .q-dock {
    flex-direction: row;
    justify-content: space-around;
    width: min(100%, 420px);
    padding: 5px 6px;
    border-radius: 22px;
    box-shadow: 0 8px 24px rgb(0 0 0 / 0.12);
  }
  .q-dock-action {
    width: 44px;
    height: 44px;
    border-radius: 16px;
  }
  .q-dock-item {
    flex: 1;
    min-width: 48px;
    min-height: 46px;
    border-radius: 16px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2px;
    font-size: 10px;
  }
}
```

**Pointer Gesture Thresholds (exact Qoder 0.6.11 parity)**:
- Grip bar (`role="slider"`, `aria-valuemin="36"`, `aria-valuemax="48"`): `|dx| < 2px` on pointerup -> split (`joined = false`); `|dx| >= 2px` -> resize width `clamp(36, 48, startW + dx)`.
- Avatar trigger (`joined === true` only): `hypot(dx, dy) < 4px` -> open account/dock settings menu; `>= 4px` -> suppress click and slide `--q-dock-pos` in `0..1`.

## 3. Web Craft Rules

- Use **Tabler Icons** (`@tabler/icons-react`, `@tabler/icons-vue`, or inline SVG with `strokeWidth={1.75}`). Never use emoji icons.
- Respect `prefers-reduced-motion: reduce`.
- Ensure `:focus-visible` uses a clear `2px solid var(--q-primary)` ring; never `outline: none` without replacement.
- Keep desktop body reading measure `<= 768px` (wide mode `968px`) in workspace/document modes.
