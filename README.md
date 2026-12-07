<div align="center">

<img src="favicon.svg" alt="SPERCAM V.01" width="72" height="72">

<h1>SPERCAM V.01</h1>

<p>Single-file browser camera utility for capturing 16:9 PNG snapshots with a burned-in timestamp and PIC stamp, ready to save or drag straight out of the browser.</p>

<p><code>1280x720 16:9 PNG</code> · <code>Local Browser Processing</code> · <code>Zero Dependencies</code></p>

<p>
  <a href="#capture-and-export-workflow">Workflow</a> ·
  <a href="#stamp-and-filename-format">Stamp &amp; Filename</a> ·
  <a href="#responsive-layout">Layout</a> ·
  <a href="#technical-specifications">Specs</a> ·
  <a href="#controls-and-states">States</a> ·
  <a href="#customizing-pic-options">PIC Setup</a> ·
  <a href="#running-locally">Run Locally</a>
</p>

</div>

---

## Capture and Export Workflow

Every capture runs locally inside [index.html](index.html) using browser Web APIs. Mirroring flips the live video and canvas draw while leaving the bottom-left stamp upright.

```mermaid
flowchart LR
    subgraph Cam["Camera Lifecycle"]
        Load["DOMContentLoaded + initPicSelect()"] --> Media["getUserMedia (1280x720 ideal, audio false)"]
        Media -->|Granted| Live["Live 16:9 feed + enumerateDevices()"]
        Media -->|Denied / Missing / Insecure| Err["Error overlay + Retry Camera"]
        Live -->|Turn Off| Off["Offline overlay + Enable Camera"]
        Off -->|Enable Camera / Turn On| Media
        Err -->|Retry Camera| Media
    end

    subgraph Proc["Frame Processing"]
        Live -->|Capture Photo or Space| Crop["Center 16:9 crop onto 1280x720 canvas"]
        Crop --> Mirror["Apply scaleX(-1) if Mirror: On, then restore()"]
        Mirror --> Stamp["Draw bottom-left white Arial stamp + soft radial shadow"]
    end

    subgraph Out["Export Paths"]
        Stamp --> Encode["Single canvas.toBlob('image/png')"]
        Encode --> Blob["Object URL -> #downloadLink & Chromium DownloadURL"]
        Encode --> Reader["FileReader data URL -> draggable #snapshotImg"]
        Blob --> Drag["OS Desktop/Explorer DownloadURL or native img drag"]
        Reader --> Drag
    end
```

## Stamp and Filename Format

Each snapshot pairs an upright bottom-left image stamp with a matching sortable filename:

| Output Surface | Format Pattern | Example Output |
|---|---|---|
| Burned-in image stamp (line 1) | `HH:MM:SS \| DD-MM-YYYY` (`26px Arial`, `#ffffff`) | `09:10:30 \| 10-12-2026` |
| Burned-in image stamp (line 2) | `<PIC>` (`26px Arial`, `#ffffff`) | `ADYA` |
| Dragged and saved filename | `<HHMMSS>_<DDMMYYYY>_<PIC>.png` | `091030_10122026_ADYA.png` |
| Dock metadata readout | `<PIC> · HH:MM:SS · <size> KB` | `ADYA · 09:10:30 · 1237 KB` |

> [!TIP]
> Exported filenames use compact `HHMMSS` digits without colons because Chromium `DownloadURL` splits metadata on `:` (`mime:filename:url`) and Windows forbids `:` in filenames.

## Responsive Layout

The interface keeps the persistent snapshot dock on the left on desktop (`> 760px`) so taking the first photo never causes layout shift, and stacks the live stage on top at tablet and phone widths (`<= 760px`):

```text
Desktop (> 760px, max 960px shell)
+-------------------------------------------------------------------+
| [icon] SPERCAM V.01                          [*] Live · 1280x720  |
+----------------------+--------------------------------------------+
| Snapshot   ADYA · KB |                                            |
| +------------------+ |        16:9 Live Camera Viewport           |
| |  Stamped Preview | |        (Optical corner brackets)           |
| +------------------+ |                                            |
| [ Save PNG ] [Clear] |  [ Capture Photo (Space) ]   PIC [ ADYA v ]|
| Drag or click save.  |  [ Camera Device v ] [Mirror] [Turn Off]   |
+----------------------+--------------------------------------------+
| 16:9 PNG · 1280x720                 Processed locally in browser. |
+-------------------------------------------------------------------+

Mobile (<= 760px, 44px minimum tap height on all controls)
[ 16:9 Live Viewport ] -> [ Capture + PIC ] -> [ Device / Mirror / Power ] -> [ Snapshot Dock ]
```

## Technical Specifications

| Property | Value | Implementation in `index.html` |
|---|---|---|
| Output resolution | `1280 x 720` px | Fixed `<canvas>` export dimensions |
| Aspect ratio | `16:9` | Viewport, preview dock, and center-crop calculation |
| Output format | `image/png` | Single `canvas.toBlob` call per capture |
| File naming pattern | `<HHMMSS>_<DDMMYYYY>_<PIC>.png` | Assigned to `<a download>` and `DownloadURL` |
| Stamp typography | `26px Arial, sans-serif` (`#ffffff`) | Drawn after `context.restore()` inside `drawCaptureStamp` |
| Stamp legibility | Elliptical radial scrim + drop shadow | `rgba(0,0,0,0.52)` fade + `rgba(0,0,0,0.85)` `8px` blur |
| Default PIC options | `ADYA`, `NAB`, `HIL`, `FAD`, `NAM`, `SATPAM` | Editable `PIC_OPTIONS` array persisted via `localStorage` |
| Audio capture | Disabled (`audio: false`) | Video-only `getUserMedia` request |
| Capture shortcut | `Space` key | Triggers capture when live and focus is outside controls |
| Layout breakpoints | `> 760px`, `<= 760px`, `<= 480px` | Desktop 2-col, stacked tablet, 2-col phone grid |
| Minimum tap target | `44px` height | Enforced on every `<button>` and `<select>` |
| Memory lifecycle | Latest 1 snapshot in memory | Previous blob URL revoked on capture, `Clear`, or `pagehide` |
| Runtime dependencies | `0` | Zero external scripts, fonts, or build tools |

## Controls and States

### Control Reference

| Control | Element ID | Behavior |
|---|---|---|
| Capture Photo | `#snapBtn` | Center-crops frame to `1280x720`, draws stamp, encodes PNG, triggers `160ms` shutter flash |
| PIC selector | `#picSelect` | Selects active PIC label and saves choice to `localStorage` (`spercam.selectedPic`) |
| Camera device | `#cameraSelect` | Lists `videoinput` devices from `enumerateDevices()`; disabled when `<= 1` camera or offline |
| Mirror toggle | `#mirrorBtn` | Flips `<video>` preview (`scaleX(-1)`) and exported frame while keeping text stamp upright |
| Camera power | `#cameraToggleBtn` | Stops media tracks (`Turn Off`) or restarts stream (`Turn On`) |
| Preview / Save PNG | `#snapshotPreview` / `#saveBtn` | Clicking either downloads `<HHMMSS>_<DDMMYYYY>_<PIC>.png` via `#downloadLink`; dragging `#snapshotImg` (`draggable="true"`) exports to Desktop/Explorer without an `<a>` link wrapper |
| Clear | `#clearBtn` | Revokes blob URL, hides image, resets metadata to `Ready`, disables `Save PNG` and `Clear` |

### UI State Matrix

| State | Trigger | Viewport / Dock State | Available Actions |
|---|---|---|---|
| Connecting | `DOMContentLoaded`, `Enable Camera`, `Retry Camera`, or device switch | Spinner overlay (`Connecting to camera...`) and amber `Requesting camera...` status | Wait for permission prompt |
| Live | `getUserMedia` resolves | Live 16:9 video with corner brackets and green `Live · WxH` status | `Capture Photo` (`Space`), `PIC`, device `<select>`, `Mirror`, `Turn Off` |
| Offline | Clicking `Turn Off` | Dark overlay (`Camera is off`) and `Camera offline` status | `Enable Camera`, `Turn On`, `Mirror` |
| Error | `NotAllowedError`, `NotFoundError`, `NotReadableError`, track `ended`, or insecure origin | Red alert panel (`role="alert"`) with specific error cause and error status | `Retry Camera`, `Mirror` |
| Snapshot Empty | Initial load or `Clear` | Dashed preview slot (`No snapshot yet`) and `Ready` readout | Capture a live frame first |
| Snapshot Captured | `Capture Photo` or `Space` completes | Stamped preview image, `<PIC> · HH:MM:SS · <size> KB`, enabled dock controls | Drag preview out, click preview, `Save PNG`, `Clear` |

### Browser Export Behavior

| Browser / Method | Transfer Mechanism | Filename Behavior |
|---|---|---|
| Chromium / Edge (drag to Desktop or Explorer) | `#snapshotImg` (`draggable="true"`) inside `<div id="snapshotPreview">` keeps native image drag and sets `DownloadURL` (`image/png:<filename>:<blobUrl>`) with `effectAllowed = 'copy'` | Drops `<HHMMSS>_<DDMMYYYY>_<PIC>.png` to Desktop or Explorer without opening a link tab |
| Firefox / Safari (drag out) | Native `<img>` drag backed by `FileReader` data URL with no `<a>` link wrapper | Browser assigns default image filename on drop |
| Google Drive / Google Forms / web apps | Cross-origin tabs block synthetic script-created `File` drops under browser security rules | Click `Save PNG` (or preview) and drag the file from Chrome Downloads popup into Drive or Forms |
| All browsers (click / `Save PNG`) | Hidden `<a id="downloadLink">` with `blob:` URL and `download="<filename>"` | Saves `<HHMMSS>_<DDMMYYYY>_<PIC>.png` directly |

## Customizing PIC Options

The `PIC` dropdown is populated from `PIC_OPTIONS` at the top of the `<script>` block in [index.html](index.html). Edit, add, or remove entries directly and reload the page:

```js
// Edit, add, or remove PIC names below; the PIC dropdown updates automatically.
// Keep at least one string entry so every captured photo carries a PIC label.
const PIC_OPTIONS = [
    'ADYA',
    'NAB',
    'HIL',
    'FAD',
    'NAM',
    'SATPAM'
];
```

Custom entries with spaces or OS-reserved characters (`\ / : * ? " < > |`) are printed verbatim on the bottom-left image stamp and sanitized to `_` in the exported filename.

<details>
<summary>Project Structure and Design Tokens</summary>

### Repository Files

| File | Role |
|---|---|
| [index.html](index.html) | Complete application markup, Optical Instrument CSS, and camera/capture JavaScript |
| [DESIGN.md](DESIGN.md) | Visual direction (`ENERGY 2 / RHYTHM 2 / MOTION 1`), contrast palette, breakpoints, and decision log |
| [README.md](README.md) | Workflow diagrams, stamp specs, control reference, state matrix, and usage guide |
| [CHANGELOG.md](CHANGELOG.md) | Commit-matched change history, newest first |
| [LICENSE](LICENSE) | MIT License (2026 Rey Florencio, Client: Perum Percetakan Uang RI) |
| [favicon.svg](favicon.svg) | Vector camera icon (`#0f172a` plate, `#38bdf8` camera body) used as favicon and header mark |
| [apple-touch-icon.png](apple-touch-icon.png) | 180x180 iOS home-screen icon referenced in `<head>` |
| [icon-192.png](icon-192.png) | 192x192 PNG icon asset stored in repo |
| [icon-512.png](icon-512.png) | 512x512 PNG icon asset stored in repo |

### Core Color Tokens

| Token | Hex / Value | Purpose |
|---|---|---|
| `--bg-canvas` | `#0b1120` | Low-glare backdrop |
| `--bg-shell` | `#111a2e` | Main instrument frame |
| `--bg-well` | `#162138` | Snapshot dock and secondary control surfaces |
| `--text-primary` | `#f1f5f9` | Headings, control labels, and primary readouts (>15:1 on shell) |
| `--text-secondary` | `#9fb0c7` | Hints, empty states, and metadata (>6.7:1 on well) |
| `--accent` | `#38bdf8` | Primary capture CTA, focus rings, and brand version tag |

</details>

## Running Locally

> [!NOTE]
> Browser camera APIs (`navigator.mediaDevices.getUserMedia`) require a secure context (`https://` or `http://localhost`). Serve this directory over HTTP instead of opening `index.html` via `file://`.

```powershell
python -m http.server 8000
```

Or using Node:

```powershell
npx serve .
```

Then open `http://localhost:8000` (or the port printed by `serve`) in a desktop or mobile browser.

## Related Documents

- [DESIGN.md](DESIGN.md) for palette contrast ratios, layout breakpoints, and R-31 design rationale.
- [CHANGELOG.md](CHANGELOG.md) for the chronological record of commits in this repository.

## License

Licensed under the [MIT License](LICENSE).

- Copyright (c) 2026 Rey Florencio
- Client: Perum Percetakan Uang RI
