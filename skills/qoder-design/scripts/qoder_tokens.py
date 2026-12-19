#!/usr/bin/env python3
"""Query and export Qoder Design tokens from portable.json for any UI stack.

Zero external dependencies (Python 3 standard library only).

Examples:
  python scripts/qoder_tokens.py themes
  python scripts/qoder_tokens.py search primary --theme forest-light
  python scripts/qoder_tokens.py icons star
  python scripts/qoder_tokens.py export --stack css --theme forest-light
  python scripts/qoder_tokens.py export --stack tailwind --theme mint-dark
  python scripts/qoder_tokens.py export --stack flutter --theme forest-light
  python scripts/qoder_tokens.py export --stack swiftui --theme forest-light
  python scripts/qoder_tokens.py export --stack compose --theme forest-dark
  python scripts/qoder_tokens.py export --stack gpui --theme forest-light
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path
from typing import Any

DATA_PATH = Path(__file__).resolve().parent.parent / "data" / "portable.json"

ESSENTIAL_ROLES = [
    "shell",
    "content",
    "bg-layout",
    "bg-container",
    "bg-elevated",
    "bg-spotlight",
    "bg-mask",
    "text",
    "text-secondary",
    "text-tertiary",
    "text-quaternary",
    "border-tertiary",
    "border-secondary",
    "sidebar-hover",
    "sidebar-active",
    "fill",
    "fill-secondary",
    "fill-tertiary",
    "fill-quaternary",
    "primary",
    "primary-hover",
    "primary-active",
    "primary-bg",
    "primary-border",
    "primary-text",
    "action-fill",
    "action-hover",
    "action-active",
    "action-text",
    "success",
    "success-bg",
    "warning",
    "warning-bg",
    "error",
    "error-bg",
    "info",
    "info-bg",
]


def load_data() -> dict[str, Any]:
    return json.loads(DATA_PATH.read_text(encoding="utf-8"))


def resolve_theme(data: dict[str, Any], theme_id: str) -> tuple[str, dict[str, Any]]:
    aliases = data.get("aliases", {})
    resolved = aliases.get(theme_id, theme_id)
    themes = data["themes"]
    if resolved not in themes:
        valid = ", ".join(themes.keys())
        sys.exit(f"Unknown theme '{theme_id}'. Valid themes: {valid}")
    return resolved, themes[resolved]


def theme_colors(theme: dict[str, Any], platform: str) -> dict[str, str]:
    colors = dict(theme["colors"])
    if platform == "linux":
        colors.update(theme.get("linux", {}).get("colors", {}))
    return colors


def hex_to_css(hex8: str) -> str:
    h = hex8.lstrip("#").lower()
    if len(h) == 8 and h.endswith("ff"):
        return f"#{h[:6]}"
    return f"#{h}"


def hex_to_argb_int(hex8: str) -> str:
    h = hex8.lstrip("#").upper()
    rr, gg, bb, aa = h[0:2], h[2:4], h[4:6], h[6:8]
    return f"0x{aa}{rr}{gg}{bb}"


def hex_to_swift_color(hex8: str) -> str:
    h = hex8.lstrip("#")
    r = int(h[0:2], 16) / 255.0
    g = int(h[2:4], 16) / 255.0
    b = int(h[4:6], 16) / 255.0
    a = int(h[6:8], 16) / 255.0
    return f"Color(.sRGB, red: {r:.4f}, green: {g:.4f}, blue: {b:.4f}, opacity: {a:.4f})"


def camel(name: str) -> str:
    parts = name.split("-")
    return parts[0] + "".join(p.capitalize() for p in parts[1:])


def pascal(name: str) -> str:
    return "".join(p.capitalize() for p in name.split("-"))


def cmd_themes(data: dict[str, Any], _: argparse.Namespace) -> None:
    print(f"{'ID':<18} {'Label':<12} {'Mode':<6} {'Primary':<10} {'Action':<10} {'Shell':<10} {'Content':<10}")
    print("-" * 82)
    for tid, t in data["themes"].items():
        c = t["colors"]
        mode = "dark" if t["dark"] else "light"
        print(
            f"{tid:<18} {t['label']:<12} {mode:<6} "
            f"{hex_to_css(c['primary']):<10} {hex_to_css(c['action-fill']):<10} "
            f"{hex_to_css(c['shell']):<10} {hex_to_css(c['content']):<10}"
        )


def cmd_search(data: dict[str, Any], args: argparse.Namespace) -> None:
    tid, theme = resolve_theme(data, args.theme)
    colors = theme_colors(theme, args.platform)
    query = args.query.lower()
    matches = [(k, v) for k, v in colors.items() if query in k.lower() or query in v.lower()]
    print(f"# Theme: {tid} ({theme['label']}, platform={args.platform}) — {len(matches)} role(s)")
    for k, v in matches:
        print(f"  {k:<28} {v}   (css: {hex_to_css(v)})")


def cmd_icons(data: dict[str, Any], args: argparse.Namespace) -> None:
    query = (args.query or "").lower()
    icons = [i["name"] for i in data["icons"] if query in i["name"].lower()]
    print(f"# Qoder Tabler icons matching '{query}': {len(icons)} / {len(data['icons'])}")
    for i in range(0, len(icons), 5):
        print("  " + "  ".join(f"{name:<22}" for name in icons[i : i + 5]))


def cmd_metrics(data: dict[str, Any], args: argparse.Namespace) -> None:
    query = (args.query or "").lower()
    for k, v in data["metrics"].items():
        if not query or query in k.lower():
            print(f"  {k:<28} {v}")


def export_css(tid: str, theme: dict[str, Any], colors: dict[str, str], metrics: dict[str, Any], all_roles: bool) -> str:
    keys = list(colors.keys()) if all_roles else [k for k in ESSENTIAL_ROLES if k in colors]
    lines = [
        f"/* Qoder Design Tokens — {tid} ({theme['label']}) */",
        f":root[data-theme='{tid}'], :root {{",
        f"  color-scheme: {'dark' if theme['dark'] else 'light'};",
    ]
    for k in keys:
        lines.append(f"  --q-{k}: {hex_to_css(colors[k])};")
    lines.extend([
        "  /* Adaptive shell breakpoints & floating dock geometry */",
        "  --q-bp-compact: 600px;",
        "  --q-bp-expanded: 940px;",
        f"  --q-content-radius: {metrics['contentRadius']}px;",
        "  --q-dock-vertical-radius: 16px;",
        "  --q-dock-horizontal-radius: 22px;",
        "  --q-dock-touch-target: 44px;",
        "}",
    ])
    return "\n".join(lines)


def export_tailwind(tid: str, theme: dict[str, Any], colors: dict[str, str]) -> str:
    lines = [
        f"/* Tailwind CSS v4 @theme — Qoder Design ({tid} / {theme['label']}) */",
        "@theme {",
    ]
    for k in ESSENTIAL_ROLES:
        if k in colors:
            lines.append(f"  --color-q-{k}: {hex_to_css(colors[k])};")
    lines.extend([
        "  --radius-q-panel: 12px;",
        "  --radius-q-dock-v: 16px;",
        "  --radius-q-dock-h: 22px;",
        "  --radius-q-item: 8px;",
        "  --radius-q-control: 16px;",
        "}",
    ])
    return "\n".join(lines)


def export_flutter(tid: str, theme: dict[str, Any], colors: dict[str, str]) -> str:
    cls = f"Qoder{pascal(tid)}Palette"
    lines = [
        f"// Qoder Design Tokens — {tid} ({theme['label']})",
        "import 'package:flutter/material.dart';",
        "",
        f"abstract final class {cls} {{",
        f"  static const bool isDark = {'true' if theme['dark'] else 'false'};",
    ]
    for k in ESSENTIAL_ROLES:
        if k in colors:
            lines.append(f"  static const Color {camel(k)} = Color({hex_to_argb_int(colors[k])});")
    lines.extend([
        "  static const double bpCompact = 600;",
        "  static const double bpExpanded = 940;",
        "  static const double dockVerticalRadius = 16;",
        "  static const double dockHorizontalRadius = 22;",
        "}",
    ])
    return "\n".join(lines)


def export_swiftui(tid: str, theme: dict[str, Any], colors: dict[str, str]) -> str:
    name = f"Qoder{pascal(tid)}Tokens"
    lines = [
        f"// Qoder Design Tokens — {tid} ({theme['label']})",
        "import SwiftUI",
        "",
        f"enum {name} {{",
    ]
    for k in ESSENTIAL_ROLES:
        if k in colors:
            lines.append(f"    static let {camel(k)} = {hex_to_swift_color(colors[k])}")
    lines.extend([
        "    static let compactMaxWidth: CGFloat = 600",
        "    static let expandedMinWidth: CGFloat = 940",
        "    static let dockVerticalRadius: CGFloat = 16",
        "    static let dockHorizontalRadius: CGFloat = 22",
        "}",
    ])
    return "\n".join(lines)


def export_compose(tid: str, theme: dict[str, Any], colors: dict[str, str]) -> str:
    name = f"Qoder{pascal(tid)}Tokens"
    lines = [
        f"// Qoder Design Tokens — {tid} ({theme['label']})",
        "import androidx.compose.ui.graphics.Color",
        "import androidx.compose.ui.unit.dp",
        "",
        f"object {name} {{",
    ]
    for k in ESSENTIAL_ROLES:
        if k in colors:
            lines.append(f"    val {camel(k)} = Color({hex_to_argb_int(colors[k])})")
    lines.extend([
        "    val compactMaxWidth = 600.dp",
        "    val expandedMinWidth = 940.dp",
        "    val dockVerticalRadius = 16.dp",
        "    val dockHorizontalRadius = 22.dp",
        "}",
    ])
    return "\n".join(lines)


def export_gpui(tid: str, theme: dict[str, Any], platform: str) -> str:
    plat = "Platform::Linux" if platform == "linux" else "Platform::Windows"
    return "\n".join([
        f"// Qoder Design GPUI bootstrap — {tid} ({theme['label']})",
        "use qoder_design_gpui::{Platform, QTheme, QThemeExt, SizeClass, application, init};",
        "",
        "fn bootstrap() {",
        "    application().run(|cx| {",
        f"        let theme = QTheme::new(\"{tid}\", {plat}).expect(\"built-in theme\");",
        "        init(cx, theme);",
        "        // Inside Render::render(window, cx):",
        "        // let ui = cx.qoder();",
        "        // let size_class = SizeClass::of(window);",
        "        // let dock = ui.floating_dock(size_class.dock_orientation())...;",
        "        // ui.adaptive_shell(size_class, dock, sidebar, content)",
        "    });",
        "}",
    ])


def cmd_export(data: dict[str, Any], args: argparse.Namespace) -> None:
    tid, theme = resolve_theme(data, args.theme)
    colors = theme_colors(theme, args.platform)
    metrics = data["metrics"]
    if args.stack == "css":
        out = export_css(tid, theme, colors, metrics, args.all)
    elif args.stack == "tailwind":
        out = export_tailwind(tid, theme, colors)
    elif args.stack == "flutter":
        out = export_flutter(tid, theme, colors)
    elif args.stack == "swiftui":
        out = export_swiftui(tid, theme, colors)
    elif args.stack == "compose":
        out = export_compose(tid, theme, colors)
    elif args.stack == "gpui":
        out = export_gpui(tid, theme, args.platform)
    else:
        sys.exit(f"Unsupported stack: {args.stack}")
    if args.output:
        Path(args.output).write_text(out + "\n", encoding="utf-8")
        print(f"Wrote {args.output}")
    else:
        print(out)


def main() -> None:
    parser = argparse.ArgumentParser(description="Qoder Design token query & cross-stack exporter")
    sub = parser.add_subparsers(dest="cmd", required=True)

    sub.add_parser("themes", help="List all 9 Qoder themes and core swatches")

    p_search = sub.add_parser("search", help="Search color roles or hex values in a theme")
    p_search.add_argument("query", help="Substring to match against role name or #RRGGBBAA")
    p_search.add_argument("--theme", default="forest-light")
    p_search.add_argument("--platform", choices=["windows", "linux"], default="windows")

    p_icons = sub.add_parser("icons", help="Search the 125 curated Tabler icon names")
    p_icons.add_argument("query", nargs="?", default="")

    p_metrics = sub.add_parser("metrics", help="Inspect layout & control metrics")
    p_metrics.add_argument("query", nargs="?", default="")

    p_export = sub.add_parser("export", help="Export exact Qoder tokens for a target stack")
    p_export.add_argument(
        "--stack",
        required=True,
        choices=["css", "tailwind", "flutter", "swiftui", "compose", "gpui"],
    )
    p_export.add_argument("--theme", default="forest-light")
    p_export.add_argument("--platform", choices=["windows", "linux"], default="windows")
    p_export.add_argument("--all", action="store_true", help="Include all 112 roles (CSS stack)")
    p_export.add_argument("-o", "--output", help="Write output to a file instead of stdout")

    args = parser.parse_args()
    data = load_data()
    {
        "themes": cmd_themes,
        "search": cmd_search,
        "icons": cmd_icons,
        "metrics": cmd_metrics,
        "export": cmd_export,
    }[args.cmd](data, args)


if __name__ == "__main__":
    main()
