# Changelog

All notable changes to Aricha V01 are recorded here, newest first.
Each entry matches a commit in this repository.

## 2026-12-04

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
