# Stack Playbook · Native Mobile (SwiftUI & Android Jetpack Compose)

Use this playbook for native iOS/iPadOS/macOS (SwiftUI) and Android/Tablet/Desktop (Jetpack Compose) apps. Translate Qoder's expressive layer (palette, hairline surfaces, floating capsule dock, inverted CTA) while honoring each OS's native ergonomics.

## 1. Export Exact Native Tokens

```bash
# SwiftUI
python "$QD/scripts/qoder_tokens.py" export --stack swiftui --theme forest-light -o QoderTokens.swift
# Jetpack Compose
python "$QD/scripts/qoder_tokens.py" export --stack compose --theme forest-light -o QoderTokens.kt
```

## 2. SwiftUI (iOS / iPadOS / macOS)

- **Drive structure from `GeometryReader` / `@Environment(\.horizontalSizeClass)`**:
  - `width < 600` (`Compact`): full-bleed `content` background, clean navigation bar, and `.safeAreaInset(edge: .bottom)` hosting the horizontal floating capsule (`maxWidth: 420`, `RoundedRectangle(cornerRadius: 22, style: .continuous)` filled with `bgSpotlight`, stroked with `borderTertiary` 1pt, soft shadow).
  - `600 <= width < 940` (`Medium`): `HStack(spacing: 6)` with left vertical floating capsule (`cornerRadius: 16`) + framed panel (`cornerRadius: 12`).
  - `width >= 940` (`Expanded`): left vertical floating capsule + secondary sidebar (`210pt`) + framed panel.
- **Signature CTA**: `Button` with `frame(width: 44, height: 44)` (compact) / `34×34` (desktop), `background(Qoder.text)`, `foregroundStyle(Qoder.bgSpotlight)`, continuous rounded rect (`16` / `12`).
- **Overflow**: present remaining destinations in `.sheet(isPresented:)` with `.presentationDetents([.medium])`.
- **Native idioms**: keep iOS swipe-back gestures, Dynamic Type scaling, and `.accessibilityLabel` on icon-only dock items.

## 3. Android Jetpack Compose

- **Drive structure from `WindowWidthSizeClass` (Material 3 Adaptive)**:
  - `Compact` (`< 600.dp`): `Scaffold(containerColor = Qoder.content, bottomBar = { FloatingCapsuleBar(...) })` respecting `WindowInsets.navigationBars`.
  - `Medium` (`600.dp..839.dp` or `< 940.dp`): left vertical `Surface` capsule (`shape = RoundedCornerShape(16.dp)`, `color = Qoder.bgSpotlight`, `border = BorderStroke(1.dp, Qoder.borderTertiary)`) + framed content `Surface(shape = RoundedCornerShape(12.dp))`.
  - `Expanded` (`>= 940.dp`): left vertical capsule + persistent sidebar + framed content panel.
- **Signature CTA**: `Surface` / `IconButton` sized `44.dp` (`minInteractiveComponentSize` 48.dp hit slop on touch), container `Qoder.text`, content `Qoder.bgSpotlight`.
- **Overflow**: use `ModalBottomSheet(containerColor = Qoder.content)` for destinations beyond the 5-slot bottom capsule limit.
- **Native idioms**: support Predictive Back, `contentDescription` on every icon button, and `imePadding()` so bottom inputs rise cleanly above the soft keyboard.
