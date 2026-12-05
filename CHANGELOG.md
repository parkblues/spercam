# Changelog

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
