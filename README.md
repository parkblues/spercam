<div align="center">

<img src="favicon.svg" alt="SPERCAM V.01 icon" width="96" height="96">

<h1>SPERCAM V.01</h1>

<p><strong>A single-file browser camera that stamps every snapshot with the time and PIC.</strong><br>
Capture a 16:9 PNG, then save it or drag it straight out of the browser.</p>

![Output](https://img.shields.io/badge/output-1280x720_PNG-38bdf8)
![Processing](https://img.shields.io/badge/processing-local_browser-2ea44f)
![Dependencies](https://img.shields.io/badge/runtime_dependencies-0-555555)
[![License](https://img.shields.io/badge/license-Apache_2.0-blue)](LICENSE)

<p>
  <a href="#running-locally">Run Locally</a> ·
  <a href="#controls-and-states">Controls</a> ·
  <a href="#stamp-and-filename-format">Stamp &amp; Filename</a> ·
  <a href="#customizing-pic-options">PIC Setup</a> ·
  <a href="#technical-specifications">Specs</a> ·
  <a href="#troubleshooting">Troubleshooting</a>
</p>

</div>

---

## Overview

SPERCAM V.01 takes a camera frame, burns in the time, date, and PIC name, and exports it as a PNG with a matching filename.

- **Ready to file.** The filename carries the time, date, and PIC.
- **Local processing.** Capture and export run inside [index.html](index.html) using browser Web APIs.
- **Nothing to install for the app.** It uses no external scripts, fonts, or build tools.

| Step | What you do | What happens |
| :---: | --- | --- |
| 1 | Allow camera access | The live 16:9 feed starts |
| 2 | Choose a **PIC** | The choice is saved for next time |
| 3 | Press **Capture Photo** or <kbd>Space</kbd> | The stamped PNG appears in the snapshot dock |
| 4 | Click **Save PNG** or drag the preview | The file leaves the browser |

## Running Locally

> [!IMPORTANT]
> Camera access (`navigator.mediaDevices.getUserMedia`) requires a secure context: `https://` or `http://localhost`. Serve the folder over HTTP instead of opening `index.html` through `file://`.

Run one of these commands in the project folder:

```sh
python -m http.server 8000
```

```sh
npx serve .
```

Open `http://localhost:8000`, or the address printed by `serve`, on the same computer.

> [!NOTE]
> To use a phone or another device, host the folder over **HTTPS**. `localhost` on a phone points to the phone itself, and a plain `http://` network address is not a secure context.

## Controls and States

### Control Reference

| Control | Element ID | Behavior |
| --- | --- | --- |
| **Capture Photo** | `#snapBtn` | Center-crops the frame to `1280x720`, draws the stamp, encodes PNG, and triggers a `160ms` shutter flash |
| **PIC selector** | `#picSelect` | Selects the active PIC label and saves it to `localStorage` (`spercam.selectedPic`) |
| **Camera device** | `#cameraSelect` | Lists `videoinput` devices from `enumerateDevices()`; disabled when offline or with one camera or none |
| **Mirror** | `#mirrorBtn` | Flips the `<video>` preview (`scaleX(-1)`) and the exported frame; the text stamp stays upright |
| **Camera power** | `#cameraToggleBtn` | Stops the media tracks (`Turn Off`) or restarts the stream (`Turn On`) |
| **Preview / Save PNG** | `#snapshotPreview` / `#saveBtn` | Click either to download through `#downloadLink`; drag `#snapshotImg` (`draggable="true"`) to the Desktop or Explorer |
| **Clear** | `#clearBtn` | Revokes the blob URL, hides the image, resets metadata to `Ready`, and disables `Save PNG` and `Clear` |

<kbd>Space</kbd> captures a photo when the camera is live and focus is outside the controls.

### UI State Matrix

| State | Trigger | Viewport and dock | Available actions |
| --- | --- | --- | --- |
| **Connecting** | `DOMContentLoaded`, `Enable Camera`, `Retry Camera`, or device switch | Spinner overlay (`Connecting to camera...`) and amber `Requesting camera...` status | Answer the permission prompt |
| **Live** | `getUserMedia` resolves | Live 16:9 video with corner brackets and green `Live · WxH` status | `Capture Photo` (`Space`), `PIC`, device selector, `Mirror`, `Turn Off` |
| **Offline** | `Turn Off` | Dark overlay (`Camera is off`) and `Camera offline` status | `Enable Camera`, `Turn On`, `Mirror` |
| **Error** | `NotAllowedError`, `NotFoundError`, `NotReadableError`, track `ended`, or insecure origin | Red alert panel (`role="alert"`) with the cause, plus error status | `Retry Camera`, `Mirror` |
| **Snapshot empty** | Initial load or `Clear` | Dashed preview slot (`No snapshot yet`) and `Ready` readout | Capture a live frame |
| **Snapshot captured** | Capture completes | Stamped preview, `<PIC> · HH:MM:SS · <size> KB`, dock controls enabled | Drag or click the preview, `Save PNG`, `Clear` |

## Stamp and Filename Format

Each snapshot pairs an upright bottom-left image stamp with a matching filename.

| Output | Format | Example |
| --- | --- | --- |
| Image stamp, line 1 | `HH:MM:SS \| DD-MM-YYYY` | `09:10:30 \| 10-12-2026` |
| Image stamp, line 2 | `<PIC>` | `ADYA` |
| Saved or dragged file | `<HHMMSS>_<DDMMYYYY>_<PIC>.png` | `091030_10122026_ADYA.png` |
| Dock readout | `<PIC> · HH:MM:SS · <size> KB` | `ADYA · 09:10:30 · 1237 KB` |

> [!TIP]
> Filenames use `HHMMSS` without colons. Chromium `DownloadURL` splits its metadata on `:` (`mime:filename:url`), and Windows forbids `:` in filenames.

Filenames sort by time of day first, then date.

### Browser Export Behavior

| Browser or target | How it transfers | Result |
| --- | --- | --- |
| **All browsers**, click or `Save PNG` | Hidden `<a id="downloadLink">` with a `blob:` URL and `download="<filename>"` | Saves with the stamped filename |
| **Chrome and Edge**, drag to Desktop or Explorer | Native image drag inside `<div id="snapshotPreview">` sets `DownloadURL` (`image/png:<filename>:<blobUrl>`) with `effectAllowed = 'copy'` | Drops with the stamped filename, without opening a tab |
| **Firefox and Safari**, drag out | Native `<img>` drag backed by a `FileReader` data URL, with no `<a>` link wrapper | The browser assigns a default filename |
| **Google Drive, Forms, and web apps** | Browser security blocks script-created `File` drops across origins | Click `Save PNG`, then drag the file from the downloads popup |

## Customizing PIC Options

The **PIC** dropdown is filled from `PIC_OPTIONS` at the top of the `<script>` block in [index.html](index.html). Edit the list and reload the page.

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

Names with spaces or reserved characters (`\ / : * ? " < > |`) print as written on the image stamp. In the filename, those characters become `_`.

## Technical Specifications

| Property | Value | Implementation in `index.html` |
| --- | --- | --- |
| Output resolution | `1280 x 720` px | Fixed `<canvas>` export dimensions |
| Aspect ratio | `16:9` | Viewport, preview dock, and center-crop calculation |
| Camera request | `1280x720` ideal, `audio: false` | Video-only `getUserMedia` request |
| Output format | `image/png` | One `canvas.toBlob` call per capture |
| File naming pattern | `<HHMMSS>_<DDMMYYYY>_<PIC>.png` | Assigned to `<a download>` and `DownloadURL` |
| Stamp typography | `26px Arial, sans-serif`, `#ffffff` | Drawn after `context.restore()` inside `drawCaptureStamp` |
| Stamp legibility | Elliptical radial scrim and drop shadow | `rgba(0,0,0,0.52)` fade and `rgba(0,0,0,0.85)` `8px` blur |
| PIC options | `ADYA`, `NAB`, `HIL`, `FAD`, `NAM`, `SATPAM` | `PIC_OPTIONS` array; the selected value persists in `localStorage` |
| Capture shortcut | <kbd>Space</kbd> | Works when live and focus is outside controls |
| Layout breakpoints | `> 760px`, `<= 760px`, `<= 480px` | Two columns, stacked, and two-column phone grid |
| Minimum tap target | `44px` height | Every `<button>` and `<select>` |
| Memory lifecycle | Latest snapshot only | Previous blob URL revoked on capture, `Clear`, or `pagehide` |
| Runtime dependencies | `0` | No external scripts, fonts, or build tools |

> [!NOTE]
> Only the latest snapshot is kept. Save it before you capture the next one.

## Capture and Export Workflow

Mirroring flips the live video and the canvas draw. The stamp is drawn afterward, so it stays upright.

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

## Responsive Layout

On desktop (`> 760px`), the snapshot dock stays on the left, so the first photo causes no layout shift. At `<= 760px`, the live stage moves to the top.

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

## Troubleshooting

| Problem | What to do |
| --- | --- |
| The camera does not start | Check that the address is `https://` or `http://localhost`. |
| Permission was denied | Allow the camera in the browser's site settings, then click **Retry Camera**. |
| No camera is found | Connect a camera, then click **Retry Camera**. |
| The camera cannot be read | Close other apps that use it, then click **Retry Camera**. |
| The camera selector is disabled | The app needs a live stream and at least two cameras. |
| Edges are missing from the photo | The export is center-cropped to 16:9. Keep the subject near the middle. |
| A dragged file has a generic name | Use **Save PNG**, especially in Firefox and Safari. |
| Drive or Forms rejects the drag | Save first, then drag the downloaded file. |

<details>
<summary><strong>Project Structure and Design Tokens</strong></summary>

### Repository Files

| File | Role |
| --- | --- |
| [index.html](index.html) | Application markup, Optical Instrument CSS, and camera and capture JavaScript |
| [DESIGN.md](DESIGN.md) | Visual direction (`ENERGY 2 / RHYTHM 2 / MOTION 1`), contrast palette, breakpoints, and decision log |
| [README.md](README.md) | Usage guide, stamp specs, control reference, state matrix, and workflow diagram |
| [CHANGELOG.md](CHANGELOG.md) | Commit-matched change history, newest first |
| [LICENSE](LICENSE) | Apache License 2.0 |
| [NOTICE](NOTICE) | Copyright holders and client |
| [favicon.svg](favicon.svg) | Vector camera icon (`#0f172a` plate, `#38bdf8` camera body), used as favicon and header mark |
| [apple-touch-icon.png](apple-touch-icon.png) | 180x180 iOS home-screen icon referenced in `<head>` |
| [icon-192.png](icon-192.png) | 192x192 PNG icon asset |
| [icon-512.png](icon-512.png) | 512x512 PNG icon asset |

### Core Color Tokens

| Token | Value | Purpose |
| --- | --- | --- |
| `--bg-canvas` | `#0b1120` | Low-glare backdrop |
| `--bg-shell` | `#111a2e` | Main instrument frame |
| `--bg-well` | `#162138` | Snapshot dock and secondary control surfaces |
| `--text-primary` | `#f1f5f9` | Headings, control labels, and primary readouts (>15:1 on shell) |
| `--text-secondary` | `#9fb0c7` | Hints, empty states, and metadata (>6.7:1 on well) |
| `--accent` | `#38bdf8` | Primary capture button, focus rings, and brand version tag |

</details>

## Related Documents

- [DESIGN.md](DESIGN.md): palette contrast ratios, layout breakpoints, and R-31 design rationale.
- [CHANGELOG.md](CHANGELOG.md): chronological record of commits in this repository.

## License

Licensed under the [Apache License, Version 2.0](LICENSE). See [NOTICE](NOTICE).

Copyright (C) 2026 Rey Florencio & (C) 2026 Ninetyn Solutions

Client: Perum Percetakan Uang RI
