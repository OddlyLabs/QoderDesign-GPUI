# Stack Playbook · Flutter (iOS / Android / Desktop / Web)

Use this playbook when building cross-platform Flutter apps with authentic Qoder styling and unified desktop/mobile navigation.

## 1. Generate Exact Dart Tokens

```bash
python "$QD/scripts/qoder_tokens.py" export --stack flutter --theme forest-light -o lib/theme/qoder_light.dart
python "$QD/scripts/qoder_tokens.py" export --stack flutter --theme forest-dark  -o lib/theme/qoder_dark.dart
```

Wrap semantic roles in a `ThemeExtension<QoderPalette>` alongside `ThemeData.from(colorScheme: ...)` so widgets read `context.qoder.bgSpotlight`, `context.qoder.actionFill`, `context.qoder.borderTertiary`, etc.

## 2. SizeClass & AdaptiveShell Pattern

Use `LayoutBuilder` (not `Platform.isIOS` / `Platform.isAndroid`) so iPad split-screen, foldables, and resized desktop windows work automatically:

```dart
enum QoderSizeClass { compact, medium, expanded }

QoderSizeClass qoderSizeClassOf(double width) {
  if (width < 600) return QoderSizeClass.compact;
  if (width < 940) return QoderSizeClass.medium;
  return QoderSizeClass.expanded;
}
```

- **Expanded (`>= 940`)**: `ColoredBox(color: q.shell)` -> `Padding(6)` -> `Row([SplitFloatingDock, SizedBox(6), Sidebar(210), SizedBox(6), Expanded(FramedPanel)])`.
  - Default **Split Mode** (`joined = false`): top navigation capsule + `Expanded` vertical dashed connector with centered Merge button + bottom usage/avatar capsule.
  - **Joined Mode** (`joined = true`): single capsule positioned vertically via `Spacer(flex: (pos * 1000).round())` / `Spacer(flex: ((1 - pos) * 1000).round())`; horizontal grip bar (`GestureDetector`: tap `< 2px` splits, horizontal drag resizes `36..48`); avatar (`GestureDetector`: tap `< 4px` opens menu, vertical drag moves `pos`).
- **Medium (`600..939`)**: `Row([SplitFloatingDock, SizedBox(6), Expanded(FramedPanel)])`.
- **Compact (`< 600`)**: `Scaffold(backgroundColor: q.content, body: ..., bottomNavigationBar: SafeArea(child: Padding(EdgeInsets.fromLTRB(12, 6, 12, 12), child: HorizontalFloatingDock)))` (keeps desktop `joined`/`width`/`position` intact while inheriting `appearance`).

## 3. Floating Capsule Dock Styling

- Container: `DecoratedBox` with `color: q.bgSpotlight`, `border: Border.all(color: q.borderTertiary, width: 1)`, `borderRadius: BorderRadius.circular(isCompact ? 22 : 16)`, and subtle shadow (`BoxShadow(blurRadius: isCompact ? 16 : 4, color: Colors.black.withValues(alpha: isCompact ? 0.10 : 0.05))`).
- Signature CTA (`dockAction`): `44×44` (mobile) or `34×34` (desktop), `color: q.text`, icon `color: q.bgSpotlight`, radius `16` / `12`.
- Overflow ("More") destination on `Compact`: open `showModalBottomSheet` styled with `backgroundColor: q.content`, `shape: RoundedRectangleBorder(borderRadius: BorderRadius.vertical(top: Radius.circular(16)))`, and `44px+` rows.
- Icons: use `tabler_icons` (or `lucide_icons` as fallback with `1.75` stroke visual weight).
- Accessibility: wrap every icon-only dock button in `Tooltip` and `Semantics(button: true, selected: isActive, label: label)`.
