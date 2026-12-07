# Changelog

All notable changes to SPERCAM are listed here, newest first.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [07-12-2026] Restore native img OS drag without link wrapper

### Fixed
- Restored `draggable="true"` and native `FileReader` data URL preview on `#snapshotImg` inside `<div id="snapshotPreview">` (no `<a href>` wrapper), fixing OS Desktop/Explorer drag broken by `clearData()` and synthetic `File` items in `c204c27`.
- `#snapshotImg` `dragstart` sets `DownloadURL` (`image/png:<HHMMSS>_<DDMMYYYY>_<PIC>.png:<blobUrl>`) and `effectAllowed = 'copy'` without clearing native image drag data, while keeping click-to-save and `Save PNG` on hidden `<a id="downloadLink">`.

## [07-12-2026] Clean file drag-and-drop without new-tab or download.png fallback

### Fixed
- Dragging the captured snapshot onto another drop target or browser tab no longer opens a new tab (`blob:` URI navigation) or falls back to `download.png`. Replaced the `<a id="snapshotLink">` wrapper around `#snapshotImg` with a `<div id="snapshotPreview" role="button">` drag host, disabled native image dragging (`draggable="false"` / `pointer-events: none`) on `#snapshotImg`, and moved programmatic downloads to a hidden `<a id="downloadLink">`.
- `dragstart` on `#snapshotPreview` now calls `e.dataTransfer.clearData()`, sets `effectAllowed = 'copyMove'` so both copy and move dropzones accept without a block cursor, attaches a real `new File([blob], '<HHMMSS>_<DDMMYYYY>_<PIC>.png', { type: 'image/png' })` via `e.dataTransfer.items.add()`, sets Chromium `DownloadURL`, and attaches the snapshot thumbnail with `setDragImage`.
- Added a monotonic `captureToken` guard in `captureSnapshot` and `clearSnapshot` so rapid captures or clearing mid-encode cannot leave stale preview state, and wired `snapshotImg.src` directly to the Blob URL without an extra `FileReader` base64 pass.

### Verified
- Live browser drag-and-drop test against a same-origin iframe harness in Chromium confirmed `copy` and `move` drops both received `filesCount: 1`, `fileName: "152530_07122026_ADYA.png"`, `fileType: "image/png"`, `hasUriList: false`, `hasHtml: false`, 0 console errors, and no new tab opened.

## [06-12-2026] Apple-style redesign

Visual redesign in the style of iOS and macOS before Liquid Glass. Capture behavior, file naming, and the PNG stamp are unchanged.

### Fixed
- Dark mode: the native Camera dropdown opened with a white background and white text, so options were unreadable. Native selects ignore the app theme in some browsers, so the Camera selector now uses the same custom menu as PIC, themed for light and dark.
- Dark mode: the first version of the custom menu stayed white because its dark styles were overridden by the base rule. Menu colors and shadow are now theme tokens that switch with the system appearance.

### Added
- Custom PIC and Camera menus styled like an iOS pull-down menu: rounded floating panel, hairline separators, checkmark on the selected name, and press and hover highlights.
  - Keyboard support: Arrow Up and Down, Home, End, Enter or Space to choose, Escape to close, Tab to leave.
  - Closes on outside click and returns focus to the PIC button.
  - Opens upward when there is no room below.
  - Pressing Space inside the menu never triggers a capture.
- iOS-style switch for Mirror, exposed to assistive tech as a switch with an on or off state.
- Light and dark appearance that follows the system setting, with both themes covered.
- "Capture settings" group with a note stating that the PIC name and capture time are stamped on every photo.
- Theme color meta tags for light and dark.

### Changed
- Header uses a large iOS-style title with a status capsule. The status dot still shows offline, loading, live, and error.
- Camera area is a black unit with the viewfinder on top and a control strip below: round white shutter in the center, a `Space` hint on the left, and Turn Off or Turn On on the right.
- Capture Photo is now the round shutter button. Its accessible name is still "Capture Photo".
- Snapshot dock is a white card with a 16:9 preview, a tinted Save PNG button, and a red Clear button.
- PIC and Camera selection live in an inset grouped list with the Mirror switch.
- Type uses the Apple system font stack (SF on Apple devices) with iOS-like sizes and spacing.
- One blue accent is used for primary actions, links, focus rings, and the switch.
- Mobile order is now camera, settings, snapshot, so the PIC can be set before capturing.
- Brand icon hides itself if `favicon.svg` is missing instead of showing a broken image.

### Removed
- Corner reticle brackets on the viewfinder and the empty snapshot slot.
- Heavy outer shell, borders, and the large container shadow.
- Native `<select>` for PIC and Camera, replaced by the custom menu above.
- The "Mirror: On" and "Mirror: Off" text swap, replaced by the switch.

### Notes
- `favicon.svg` and `apple-touch-icon.png` are referenced but are not part of this delivery. Add them next to `index.html`.
- Tested in headless Chromium with a fake camera in light, dark, and a 390px wide viewport. Real camera permission prompts, Safari, and Firefox were not tested.

## Baseline: V.01 original build

Starting point for this changelog. Features present before the redesign:

- Live webcam preview with automatic start on page load, 1280x720 requested.
- 16:9 capture to a 1280x720 PNG, stamped with time, date, and the selected PIC.
- Files named `HHMMSS_DDMMYYYY_PIC.png`.
- Save by button, click, or drag from the preview.
- Space key shortcut for capture.
- PIC list set in code (`PIC_OPTIONS`) and remembered in local storage.
- Camera device selector, mirror toggle, and camera on or off control.
- Loading, offline, and error states with retry.
- Everything processed locally in the browser.

## History: Aricha V01

All notable changes to Aricha V01 are recorded here, newest first.
Each entry matches a commit in this repository.

## 2026-12-05

### Add MIT License

- Added `LICENSE` (MIT License, Copyright 2026 Rey Florencio, Client: Perum Percetakan Uang RI).
- Referenced `LICENSE` in `README.md` repository table and added a `License` section.

### Polish README.md layout and reference sections

- Rebuilt `README.md` with a centered SVG brand hero, quick-jump section links, a three-stage Mermaid capture and export pipeline, concrete stamp vs filename comparison, desktop and mobile ASCII layout diagrams, control reference table, and a collapsible repository and color token reference.

### Export filename format HHMMSS_DDMMYYYY_PIC.png

- Updated captured and dragged PNG filenames in `index.html` from `spercam-snapshot-<timestamp>.png` to `<HHMMSS>_<DDMMYYYY>_<PIC>.png` (for example `091030_10122026_ADYA.png`), sanitizing any path-unsafe characters in custom PIC names so Chromium `DownloadURL` drag and direct saves work cleanly.
- Updated `README.md` file naming specifications and browser export behavior table to match.

### Simplify capture stamp to plain white Arial with soft shadow

- Updated `drawCaptureStamp` in `index.html` to render the bottom-left timestamp (`HH:MM:SS | DD-MM-YYYY`) and PIC name in plain white Arial (`26px Arial, sans-serif`, `#ffffff`) with no bordered box.
- Replaced the dark card backing with a soft elliptical radial shadow scrim behind the label plus a soft drop shadow (`rgba(0, 0, 0, 0.85)`, `8px` blur) for legibility over bright or dark areas.

### Bottom-left capture timestamp and PIC selector

- Added a `PIC` dropdown next to `Capture Photo` with options `ADYA`, `NAB`, `HIL`, `FAD`, `NAM`, and `SATPAM`, populated from an editable `PIC_OPTIONS` array at the top of `<script>` in `index.html` with inline instructions for adding, editing, or removing entries.
- Persisted the selected PIC in `localStorage` (`spercam.selectedPic`) and included the active PIC in the snapshot dock metadata readout (`<PIC> · HH:MM:SS · <size> KB`) and image `alt` text.
- Added `drawCaptureStamp` to burn a translucent bottom-left stamp (`HH:MM:SS | DD-MM-YYYY` above the selected PIC) onto every exported `1280x720` PNG after `context.restore()`, keeping stamp text upright even when `Mirror: On` is active.
- Updated `README.md` workflow diagram, specifications table, and customization section to document the stamp and `PIC_OPTIONS`.

### Optical Instrument UI refresh, DESIGN.md, and README.md

- Redesigned `index.html` using an Optical Instrument darkroom direction (`#0b1120` canvas, `#111a2e` shell, `#38bdf8` cyan accent, subtle 14px viewport corner brackets, and 160ms shutter flash with `prefers-reduced-motion` support) while keeping the desktop left snapshot dock and mobile stacked layout.
- Added `DESIGN.md` defining color contrast tokens, typography rules, responsive breakpoints, ENERGY 2 / RHYTHM 2 / MOTION 1 dials, and a one-line decision log.
- Added functional controls: live header status readout (`Live · WxH`), camera device selector via `enumerateDevices()`, `Mirror: Off/On` toggle applied to both live video and exported PNG, `Turn Off/On` camera power toggle, `Space` capture shortcut, and `Save PNG` / `Clear` dock actions with capture timestamp and file size metadata.
- Added explicit Connecting, Offline, and Error viewport overlays with specific error guidance for denied permissions, missing cameras, in-use devices, disconnected tracks, and non-HTTPS origins.
- Replaced duplicate PNG encoding (`toBlob` + `toDataURL`) with a single `canvas.toBlob('image/png')` pass backed by `URL.createObjectURL` and `FileReader`.
- Added `README.md` with a Mermaid capture workflow diagram, technical specifications table, UI state matrix, browser drag-export comparison, and project structure reference.

## 2026-12-04

### Snapshot preview moved to the left of the live view

- On desktop the snapshot now sits in a left column beside the 16:9 live view, with the capture button under the video.
- The preview box is always visible with an empty state ("No snapshot yet"), so the layout does not jump when the first photo is taken.
- Hint text appears only after a capture, when there is something to drag or save.
- Below 760px wide the layout collapses to one column: video, capture button, then the snapshot underneath, so the video never gets squeezed.
- Container widened from 680px to 860px on desktop to make room for the side column.

### Rebrand to SPERCAM V.01

- App renamed from Aricha WebCam to SPERCAM V.01 across the page title, header, and saved file names.
- Header now pairs the app icon with the wordmark; the version sits as a small label so the name stays the focal point.
- Saved snapshots are named `spercam-snapshot-<timestamp>.png`.
- New icon set: `favicon.svg` (vector, scales from 16px to any size), `apple-touch-icon.png` (180px), `icon-192.png`, and `icon-512.png`.
- Icon design: a camera body and lens on a navy plate with the same cyan accent as the interface, no gradient, so it stays readable at favicon size.
- Dark interface kept for a camera tool: a dark surround keeps the video the brightest thing on screen and limits glare.

### d8f9bff: Drag-out snapshot finished

- Snapshot can be dragged out of the browser as a real image file.
- Chromium browsers name the dragged file `aricha-snapshot-<timestamp>.png`.
- Clicking the snapshot, or focusing it and pressing Enter, downloads it.
- Drag payload comes from the `<img>` itself so it carries image data, not just a URL.
- Keyboard focus ring added to the snapshot card.

### a33787d: Draggable preview replaces clipboard copy

- Removed the clipboard write and the thumbnail gallery.
- Added a preview card under the capture button showing the latest snapshot.
- Snapshot is draggable after capture.

### 293c855: Wide mode and clipboard copy

- Preview and capture locked to a 16:9 widescreen crop.
- Capture centered and cropped to match the visible frame.
- Snapshot was written straight to the clipboard on capture.

### a571817: Initial commit

- Single-file webcam app (`index.html`), no build step, no dependencies.
- Live preview via `getUserMedia`, capture button, snapshot gallery with click-to-download.
- Camera permission errors shown in the preview area with a retry button.
