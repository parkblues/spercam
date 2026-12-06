# DESIGN.md: SPERCAM V.01

## Design Read

Reading this as: single-file browser camera utility for desktop and mobile users taking fast 16:9 snapshots, in a pre-Liquid-Glass iOS and macOS style, dial ENERGY 2 / RHYTHM 2 / MOTION 1.

The interface imitates a native Apple utility, not a dashboard. It follows the operating system appearance, uses system blue as the only accent, and gives the live camera feed the strongest contrast on screen.

## Identity and Personality

SPERCAM behaves like the Camera app shrunk into a browser tab: a black camera unit with a round white shutter, a quiet grouped settings list, and one snapshot card. The camera mark from `favicon.svg` anchors the header next to a large title, and the live view is the brightest surface on the page.

The product is a single-purpose tool, so the interface refuses decoration that does not help the shot: no gradients, no glow, no glass, no blueprint texture, no mascot, no marketing sections. Every visible control either starts the camera, frames it, or exports the frame.

## Dials

- **ENERGY 2 (Balanced):** Large iOS title, one black camera unit, one high-contrast round shutter. Confidence comes from scale and contrast, not from ornament.
- **RHYTHM 2 (Consistent with breaks):** Header bar, then a full-width live stage with a fixed right column for snapshot and settings. On mobile the order becomes stage, settings, snapshot, so the camera keeps full width first.
- **MOTION 1 (Calm):** Hover and press transitions only, a 160ms white shutter flash on capture, a 140ms menu scale-in. All motion is disabled under `prefers-reduced-motion: reduce`.

## Color Palette

Two complete token sets. Light is the default, dark applies through `prefers-color-scheme: dark`, and the page declares `color-scheme` so form controls and scrollbars follow the same appearance.

| Role | Light | Dark | Usage |
|---|---|---|---|
| Page canvas | `#f2f2f7` | `#000000` | App background |
| Card surface | `#ffffff` | `#1c1c1e` | Snapshot dock, settings group |
| Primary text | `#1c1c1e` | `#ffffff` | Headings, labels, values |
| Secondary text | `#636366` | `#9d9da3` | Hints, metadata, status text |
| Tertiary text | `#8e8e93` | `rgba(235,235,245,0.3)` | Disabled labels only |
| Quiet fill | `rgba(120,120,128,0.12)` | `rgba(120,120,128,0.24)` | Status pill, preview slot, hover |
| Strong fill | `rgba(120,120,128,0.2)` | `rgba(120,120,128,0.36)` | Pressed rows, switch track |
| Separator | `rgba(60,60,67,0.18)` | `rgba(84,84,88,0.65)` | Row and menu hairlines |
| Accent fill | `#0071e3` | `#0071e3` | Prominent buttons, switch on |
| Accent text | `#0066cc` | `#4aa3ff` | Menu values, links, focus ring |
| Destructive text | `#d70015` | `#ff6961` | Clear action, error text |
| Live / loading / error dot | `#34c759` / `#ff9f0a` / `#ff3b30` | same | Camera status |

Measured contrast, WCAG relative luminance:

| Pair | Ratio |
|---|---|
| Primary text on card, both themes | 17:1 |
| Secondary text on canvas, light | 5.4:1 |
| Secondary text on card, dark | 6.3:1 |
| Accent text on canvas, light | 5.0:1 |
| Accent text on card, dark | 6.5:1 |
| Accent text on page, dark | 8.0:1 |
| White on accent fill | 4.7:1 |
| Destructive text on card, light | 5.4:1 |
| Destructive text on card, dark | 6.0:1 |

Tertiary text and disabled controls sit below 4.5:1 on purpose. WCAG exempts disabled controls, and those tokens are never used for body copy.

## Typography

- **Font stack:** `-apple-system, BlinkMacSystemFont, "SF Pro Text", "SF Pro Display", system-ui, "Segoe UI", Roboto, sans-serif`. Apple devices get SF, Windows gets Segoe UI, and no font request blocks first paint.
- **Body:** `17px`, line height `1.4`, letter spacing `-0.022em`, matching the iOS text size.
- **Title:** `clamp(1.75rem, 4.5vw, 2.125rem)`, weight `700`, letter spacing `-0.03em`, with `V.01` as a secondary-tone version label on the same baseline.
- **Section labels:** `13px` in secondary tone. No uppercase tracking, no monospace labels.
- **Numbers:** `tabular-nums` on the version label, status readout, capture time, and file size so digits do not shift while the camera state changes.

## Layout

- **Desktop (`> 760px`):** `1040px` max shell. Body grid is `minmax(0, 1fr) 300px` with areas `stage dock` and `stage settings`, so the live stage spans both rows while the snapshot card and settings card stack in the right column.
- **Tablet and mobile (`<= 760px`):** one column, areas `stage`, `settings`, `dock`. The live stage comes first so the camera keeps the full width, settings sit next, and the snapshot card lands last.
- **Narrow mobile (`<= 480px`):** body padding tightens to `16px 12px`, the `Space` hint hides, and the shutter strip padding drops to `12px`.
- **Tap targets:** every button, switch, and menu row is at least `44px` tall.

The camera unit is one black rounded rectangle (`14px`) with a 16:9 viewfinder on top and a control strip below. The strip is a three-column grid: hint, shutter, power. The shutter is a `72px` ring with a `54px` white core, because a circle is the shape users already associate with taking a photo.

## Identity Motif and Elevation

- **Motif:** the black camera unit with a round white shutter, repeated nowhere else so it stays the focal point. The snapshot card mirrors the same 16:9 frame, tying input and output together.
- **Radius hierarchy:** camera unit and floating menu `14px`, cards and control buttons `10px`, snapshot preview `8px`, keycap `5px`, switch track `16px`, shutter `50%`.
- **Elevation:** cards are flat and separated by surface value and `1px` hairlines. The only shadows are the floating menu panel and the switch knob, plus the outer shell shadow removed in favor of page contrast.

## Motion and States

- **Shutter feedback:** a `160ms` white overlay flash (`opacity 0.55` to `0`) confirms the exact frame that was frozen.
- **Menu:** `140ms` scale from `0.96` with a top-right origin, mirrored to bottom-right when the menu flips upward.
- **Press feedback:** buttons scale to `0.98`, the switch knob stretches, rows darken one fill step.
- **Camera states:** Loading (spinner, amber status), Live (green dot with `Live · WxH`), Offline (black overlay, `Enable Camera`), Error (red alert panel with the specific cause and `Retry Camera`).
- **Snapshot states:** Empty (tinted 16:9 slot, `No snapshot yet`) and Captured (stamped preview, `<PIC> · HH:MM:SS · <size> KB`, actions enabled).
- **Keyboard:** `Space` captures when focus is outside a control, menus support `ArrowUp` / `ArrowDown` / `Home` / `End` / `Enter` / `Space` / `Escape` / `Tab`, and every control shows a `2px` accent focus ring.

## Accessibility

- Light and dark both ship and both are verified for text contrast at the ratios above.
- Status changes announce through `role="status"` with `aria-live="polite"`; errors use `role="alert"`.
- Mirror is a real switch button with `aria-checked`, menu triggers expose `aria-haspopup="listbox"` and `aria-expanded`, and the active option is marked with `aria-selected`.
- The visual title is an `h1` followed by an `sr-only` `h2` for the live stage and a visible `h2` for snapshot and settings, so the heading order never skips.
- Control rows use real `<label for>` where a native control exists and labelled buttons where a custom control replaces it.

## Decision Log (R-31)

- **Follow the OS appearance instead of a fixed darkroom theme:** the app is a utility, and people expect the camera sheet to match their device. Both themes are shipped and contrast-checked.
- **Keep the camera on black:** a black unit separates live video from the page in both themes and keeps the feed the brightest object.
- **Right column for snapshot and settings:** capture does not move the viewport, and settings stay visible while framing. Mobile reorders to stage, settings, snapshot so setup happens before the shot.
- **Custom menus instead of native selects:** the native option popup ignores the page theme in dark mode, which produced white text on white. The custom listbox keeps theme, contrast, and keyboard behavior in our control.
- **Switch for Mirror:** a two-state control reads faster as a switch than as a button whose label changes, and it matches the platform.
- **System blue single accent:** matches the platform expectation and removes the need for a second brand color. Accent is limited to primary actions, links, focus, and the switch.
- **No elevation on cards:** the page already separates surfaces by value. Adding shadows to cards would fight the single floating menu and flatten the hierarchy.
- **Motion limited to capture, menus, and press:** each instance confirms an action. Nothing loops, nothing animates for decoration.
