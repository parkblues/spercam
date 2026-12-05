# SPERCAM V.01

SPERCAM V.01 is a single-file browser camera utility (`index.html`) for capturing 16:9 PNG snapshots from a connected webcam and saving or dragging them directly out of the browser. Every frame is cropped, mirrored if toggled, encoded, and stored in memory inside the browser with no backend, build step, or runtime dependencies.

## Capture and Drag-Out Workflow

```mermaid
flowchart LR
    Load["DOMContentLoaded"] --> Request["getUserMedia (1280x720 ideal, audio false)"]
    Request -->|Granted| Live["Live 16:9 video feed + device list"]
    Request -->|Denied / Missing / Insecure| Err["Error overlay + Retry Camera"]
    Live -->|Turn Off| Off["Offline overlay + Enable Camera"]
    Off -->|Enable Camera / Turn On| Request
    Err -->|Retry Camera| Request

    Live -->|Mirror toggle / Camera switch / PIC select| Live
    Live -->|Capture Photo or Space key| Crop["Center 16:9 crop onto 1280x720 canvas (mirrored if active)"]
    Crop --> Stamp["Draw bottom-left stamp (HH:MM:SS | DD-MM-YYYY + PIC)"]
    Stamp --> Encode["Single canvas.toBlob('image/png')"]
    Encode --> Blob["Object URL -> Save PNG / anchor download"]
    Encode --> Reader["FileReader data URL -> draggable img preview"]
    Blob --> Drag["Chromium DownloadURL or native img drag"]
    Reader --> Drag
```

## Technical Specifications

| Property | Value | Source in `index.html` |
|---|---|---|
| Output resolution | `1280 x 720` px | Fixed canvas export dimensions |
| Aspect ratio | `16:9` | Viewport, preview slot, and center-crop math |
| Output format | `image/png` | Single `canvas.toBlob` call per capture |
| File naming pattern | `<HHMMSS>_<DDMMYYYY>_<PIC>.png` (example: `091030_10122026_ADYA.png`) | Assigned to `<a download>` and `DownloadURL` |
| Audio capture | Disabled (`audio: false`) | Video-only `getUserMedia` constraint |
| Mirror behavior | Preview and exported PNG match | Applies `scaleX(-1)` on `<video>` and canvas draw; stamp stays upright |
| Capture stamp | Bottom-left overlay (`HH:MM:SS \| DD-MM-YYYY` + `PIC`) | Rendered onto `<canvas>` after `context.restore()` |
| Default PIC options | `ADYA`, `NAB`, `HIL`, `FAD`, `NAM`, `SATPAM` | Editable `PIC_OPTIONS` array in `index.html`, saved in `localStorage` |
| Capture shortcut | `Space` key | Active when stream is live and focus is not on a form control |
| Layout breakpoints | `> 760px` (2-col), `<= 760px` (1-col), `<= 480px` (phone) | CSS media queries |
| Minimum tap target | `44px` height | Applied to all buttons and `<select>` controls |
| Runtime dependencies | `0` | Pure HTML, CSS, and browser Web APIs |
| Data retention | Latest 1 snapshot in memory | Previous blob URL revoked on next capture, `Clear`, or `pagehide` |

## UI State Matrix

| State | Trigger | Viewport / Dock Behavior | Available Actions |
|---|---|---|---|
| Connecting | `DOMContentLoaded`, `Enable Camera`, `Retry Camera`, or camera switch | Spinner overlay (`Connecting to camera...`) and amber `Requesting camera...` status | Wait for permission prompt |
| Live | `getUserMedia` resolves | Live 16:9 video with corner reticle and green `Live · WxH` status | `Capture Photo` (`Space`), `PIC` dropdown, device `<select>`, `Mirror`, `Turn Off` |
| Offline | Clicking `Turn Off` | Dark overlay (`Camera is off`) and `Camera offline` status | `Enable Camera`, `Turn On`, `Mirror` |
| Error | Permission denied (`NotAllowedError`), missing camera (`NotFoundError`), device busy (`NotReadableError`), track ended, or non-HTTPS origin | Red alert panel (`role="alert"`) with specific cause and `Camera unavailable` / `Camera disconnected` status | `Retry Camera`, `Mirror` |
| Snapshot Empty | Initial load or clicking `Clear` | Dashed preview well (`No snapshot yet`) with `Ready` meta readout | Capture a live frame first |
| Snapshot Captured | `Capture Photo` or `Space` completes | Preview image with bottom-left stamp, `<PIC> · HH:MM:SS · <size> KB` readout, and enabled dock controls | Drag preview out, click preview, `Save PNG`, `Clear` |

## Browser Export Behavior

| Browser / Method | Transfer Mechanism | Filename Behavior |
|---|---|---|
| Chromium / Edge (drag out) | `dragstart` sets `DownloadURL` (`image/png:<filename>:<blobUrl>`) | Preserves `<HHMMSS>_<DDMMYYYY>_<PIC>.png` on drop |
| Firefox / Safari (drag out) | Native `<img>` drag backed by `FileReader` data URL | Browser assigns default image filename on drop |
| All browsers (click / `Save PNG`) | `<a href="<blobUrl>" download="<filename>">` | Saves `<HHMMSS>_<DDMMYYYY>_<PIC>.png` directly |

## Project Structure

| File | Role |
|---|---|
| [index.html](index.html) | Complete application markup, Optical Instrument CSS, and camera/capture JavaScript |
| [DESIGN.md](DESIGN.md) | Visual direction, color contrast table, layout rules, dials, and decision log |
| [README.md](README.md) | Architecture workflow, technical specifications, UI state matrix, and usage guide |
| [CHANGELOG.md](CHANGELOG.md) | Commit-matched change history, newest first |
| [favicon.svg](favicon.svg) | Vector camera icon (`#0f172a` plate, `#38bdf8` camera body) used as favicon and header mark |
| [apple-touch-icon.png](apple-touch-icon.png) | 180x180 iOS home-screen icon referenced in `<head>` |
| [icon-192.png](icon-192.png) | 192x192 PNG icon asset stored in repo |
| [icon-512.png](icon-512.png) | 512x512 PNG icon asset stored in repo |

## Running Locally

Browser camera APIs (`navigator.mediaDevices.getUserMedia`) require a secure context (`https://` or `http://localhost`). Serve the folder over HTTP rather than opening `index.html` via `file://`:

```powershell
python -m http.server 8000
```

Or using Node:

```powershell
npx serve .
```

Then open `http://localhost:8000` (or the port printed by `serve`) in a desktop or mobile browser.

## Customizing PIC Options

The `PIC` dropdown values live in `PIC_OPTIONS` near the top of the `<script>` block in [index.html](index.html). Edit, add, or remove string entries in that array and reload the page; the dropdown updates automatically and stores the last chosen name under `localStorage` key `spercam.selectedPic`.

## Related Documents

- [DESIGN.md](DESIGN.md) for palette contrast ratios, layout breakpoints, and design rationale.
- [CHANGELOG.md](CHANGELOG.md) for the chronological record of repository changes.
