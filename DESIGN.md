# DESIGN.md: SPERCAM V.01

## Design Read

Reading this as: single-page browser camera instrument for desktop and mobile users grabbing fast 16:9 snapshots, in an Optical Instrument darkroom style, dial ENERGY 2 / RHYTHM 2 / MOTION 1.

## Identity and Personality

SPERCAM V.01 is a local-only browser camera tool anchored to the navy (`#0f172a`) and cyan (`#38bdf8`) camera mark in `favicon.svg`. The interface behaves like an optical instrument inside a darkroom: a calm, low-glare surround keeps the live 16:9 camera feed as the brightest surface on screen so screen light does not wash out the subject.

## Dials

- **ENERGY 2 (Balanced):** Crisp surfaces, live instrument readouts, and one high-contrast primary shutter action without loud marketing flourishes.
- **RHYTHM 2 (Consistent with breaks):** A structured top instrument bar and two-column workspace split between a narrow snapshot dock and a wide primary camera stage, collapsing cleanly on mobile.
- **MOTION 1 (Calm):** Immediate hover/active transitions and a single 160ms shutter flash on capture, disabled when `prefers-reduced-motion: reduce` is active.

## Color Palette

Core darkroom surfaces and one brand accent from `favicon.svg`, plus functional state indicators only:

| Role | Value | Contrast / Usage |
|---|---|---|
| Page canvas | `#0b1120` | Deep backdrop minimizing monitor spill |
| Instrument shell | `#111a2e` | Main container frame |
| Recessed well | `#162138` | Snapshot dock, control surfaces, secondary buttons |
| Hairline border | `rgba(148, 163, 184, 0.22)` | Structural separation between sections |
| Strong border | `rgba(148, 163, 184, 0.36)` | Hover edges and active interactive boundaries |
| Text primary | `#f1f5f9` | >15:1 on `#111a2e` for headings, controls, and readouts |
| Text secondary | `#9fb0c7` | >6.7:1 on `#162138` for hints, empty states, and metadata |
| Brand accent | `#38bdf8` | Primary capture/enable CTA, focus rings, brand version tag |
| Accent hover / active | `#5ccbfa` / `#0ea5e9` | Distinct pointer hover and press states |
| Ink on accent | `#081221` | >9:1 contrast on `#38bdf8` primary buttons |
| Live state | `#34d399` dot / `#6ee7b7` text | Active camera stream readout |
| Requesting state | `#fbbf24` | Permission prompt and stream startup indicator |
| Error state | `#fca5a5` on `rgba(239, 68, 68, 0.12)` | Camera failure alerts with clear recovery action |

## Typography

- **Font stack:** `system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif` for zero network latency and native legibility across desktop and mobile operating systems.
- **Numeric alignment:** `font-variant-numeric: tabular-nums` on version tag, live video resolution, capture timestamp, and PNG file size so numbers stay steady during updates.
- **Hierarchy:** Single `<h1>` wordmark (`SPERCAM V.01`), section `<h2>` (`Snapshot`) paired with compact metadata, and plain sentence-case UI labels. No decorative uppercase wide-tracked headers.

## Core Layout

- **Desktop (`> 760px`):** Two-column grid (`256px minmax(0, 1fr)`) inside a `960px` max-width shell. The left column holds the persistent 16:9 snapshot dock (`Save PNG`, `Clear`, and drag-out card) so taking a photo never shifts the layout. The right column holds the 16:9 live viewport and control bar underneath.
- **Tablet and Mobile (`<= 760px`):** Single-column stack with the live camera stage first (`order: 1`) and the snapshot dock below (`order: 2`, centered up to `360px` wide) so the live video keeps maximum width.
- **Narrow Mobile (`<= 480px`):** Tightened padding (`12px`), wrapping control bar, and minimum `44px` tap target height on every button, link, and select control.

## Identity Motif and Elevation

- **Optical reticle motif:** Four `14px` L-shaped corner brackets frame the 16:9 live viewport and repeat softly inside the empty snapshot slot, tying live capture and output frame together.
- **Border radius hierarchy:** Shell `16px`, live viewport `10px`, buttons/select/snapshot card `8px`, keyboard keycap `<kbd>` `4px`.
- **Elevation:** One soft outer shadow (`0 18px 40px -12px rgba(2, 6, 23, 0.65)`) anchors the instrument shell against the canvas; internal regions rely on value steps and 1px hairline borders rather than nested drop shadows.

## Motion and States

- **Shutter feedback:** Capture triggers a `160ms` white viewport flash (`opacity` fade) to confirm the exact moment a frame is frozen.
- **Interactive affordances:** Every enabled control sets `cursor: pointer`, distinct hover/active/disabled states, and a `2px solid #38bdf8` focus-visible ring (`2px` offset).
- **Three explicit camera states:** Loading (connecting spinner), Offline (camera turned off with `Enable Camera`), and Error (actionable failure message with `Retry Camera`), alongside Empty and Captured snapshot states.

## Decision Log (R-31)

- **Color:** Deep navy canvas and single cyan accent match `favicon.svg` and keep monitor glare off the user's face during webcam capture.
- **Layout:** Persistent left snapshot dock beside the 16:9 live stage eliminates layout jump on first capture and collapses below video on mobile.
- **Typography:** Native system font with `tabular-nums` renders instantly without blocking `<head>` requests and keeps resolution/size readouts aligned.
- **Spacing:** `20px` structural gaps separate header, dock, stage, and footer while keeping all controls reachable in one viewport.
- **Motif:** Corner viewfinder ticks give the frame an optical camera identity without obstructing the live video center.
- **Motion:** A single 160ms shutter flash confirms capture without distracting loops, and respects `prefers-reduced-motion: reduce`.
- **Controls:** Camera selector, mirror toggle, power toggle, `Space` shortcut, and `Save PNG` / `Clear` actions make every visible workflow state directly operable.
