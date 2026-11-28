<h1 align="center">Ideogram 3 Pro - Text-to-Image and Photo Editing Studio for Windows 10/11</h1>

<p align="center"><i>Ideogram 3 Pro generates posters, logos, and social graphics from text prompts and edits existing images with style controls on Windows 10/11. This page documents requirements, configuration paths, CLI flags, keyboard shortcuts, and troubleshooting for designers and marketing teams running the desktop build.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-dc2626?style=flat&labelColor=161b22" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Ideogram 3 Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://ricardo-io-1992.github.io/ideogram-3-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Ideogram 3 Pro is a Windows desktop client for prompt-driven image generation and reference-based editing. It runs locally as a UI layer over remote inference and writes renders to a local project cache.

### What It Does

Converts text prompts into raster images at up to 4K long edge, applies style presets and reference-image conditioning, and edits existing pictures through inpaint, background replace, and color grade operators. Export formats include PNG, JPG, and WebP.

### Who It Is For

Designers, marketers, and social media teams producing posters, logos, and ad creatives without a recurring subscription. Power users drive the bundled `ideogram-cli.exe` for batch rendering from CSV prompt sheets.

### What Ships in the Build

The installer bundles the main UI executable, the CLI helper, a prompt library, 24 built-in style presets, and the local render cache manager. OCR-assisted text rendering is enabled by default for logo work.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | 4 cores, SSE4.2 | 8 cores or better |
| RAM | 8 GB | 16 GB |
| GPU or display | DirectX 11 GPU, 1080p | DirectX 12 GPU, 1440p or 4K |
| Storage | 3 GB free | 25 GB SSD (render cache) |
| Network | 20 Mbps uplink | 100 Mbps symmetric for 4K batches |

## Key Features

* **Prompt-to-Image Rendering** , converts natural-language prompts into 1024, 2048, or 4096 px outputs with aspect-ratio locking.
* **Text-Accurate Logo Mode** , renders legible typography inside logos and posters using the OCR-guided text engine.
* **Reference Editing** , applies style transfer and background replace against a user-supplied reference image.
* **Inpaint and Mask Tools** , lets you mask regions and regenerate only the selected area while preserving context.
* **Style Presets** , ships 24 presets spanning flat vector, photoreal, isometric, and retro print styles.
* **Batch Queue** , processes prompt CSVs up to 500 rows with per-row seeds and output folders.
* **Version History** , keeps the last 50 renders per project in a browsable timeline with side-by-side compare.
* **Export Profiles** , saves resolution, format, color profile, and metadata presets for repeated campaigns.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\Ideogram3Pro\config.json` | Primary user settings, UI layout, and default export profile |
| `%LOCALAPPDATA%\Ideogram3Pro\cache\` | Render cache, thumbnails, and preview tiles |
| `%APPDATA%\Ideogram3Pro\presets\` | User-defined style presets and prompt libraries |
| `%APPDATA%\Ideogram3Pro\logs\` | Rotating logs, `app.log` and `render.log` |
| `%PROGRAMDATA%\Ideogram3Pro\styles\` | Machine-wide style packs installed by admins |
| `%LOCALAPPDATA%\Ideogram3Pro\queue\` | Pending and failed batch jobs from the CLI |

| Setting | Default | Notes |
|---------|---------|-------|
| `update.channel` | `stable` | Values: `stable`, `beta`, `pinned` |
| `render.defaultAspect` | `1:1` | Accepts `1:1`, `4:5`, `16:9`, `9:16`, `3:2` |
| `render.cacheLimitGB` | `20` | Trim cache automatically above this size |
| `cli.maxParallelJobs` | `3` | Raise to 6 on 16 GB RAM or more |
| `ui.telemetry` | `off` | Toggle anonymous usage stats |
| `log.level` | `info` | Values: `error`, `warn`, `info`, `debug` |
| `startup.launchOnLogin` | `false` | Registers a per-user startup entry |

## Mode Comparison

| Mode | Max Resolution | Prompt Guidance | Relative VRAM | Best For |
|------|----------------|-----------------|---------------|----------|
| Fast Draft | 1024 px | 3.5 | 1.2 GB | Rapid concept thumbnails |
| Standard | 2048 px | 7.0 | 2.8 GB | Social graphics and banners |
| Pro Detail | 4096 px | 10.0 | 5.6 GB | Print posters and hero art |
| Logo + Text | 2048 px | 8.5 | 3.4 GB | Logos and typographic layouts |
| Reference Edit | 4096 px | 9.0 | 4.8 GB | Style transfer on existing photos |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| New prompt window | `Ctrl+N` |
| Generate with current settings | `Ctrl+Enter` |
| Open render history timeline | `Ctrl+H` |
| Toggle mask overlay in editor | `M` |
| Cycle brush size | `[` and `]` |
| Copy last prompt | `Ctrl+Shift+C` |
| Paste prompt from clipboard | `Ctrl+Shift+V` |
| Export current render | `Ctrl+E` |
| Minimize to system tray | `Ctrl+Shift+M` |
| Open Command-Line Options help | `F1` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--prompt` | `"text"` or `@file.txt` | Supply a single prompt or prompt file |
| `--mode` | `draft\|standard\|pro\|logo\|edit` | Select render mode |
| `--aspect` | `1:1`, `4:5`, `16:9`, etc. | Set output aspect ratio |
| `--ref` | `path\to\image.png` | Reference image for edit mode |
| `--batch` | `path\to\prompts.csv` | Queue a CSV of prompt rows |
| `--out` | `path\to\folder` | Output directory for renders |
| `--seed` | integer | Fix seed for reproducible output |
| `--json` | none | Emit machine-readable progress to stdout |

```
ideogram-cli.exe --batch prompts.csv --mode pro --aspect 4:5 --out .\renders --json
```

| Exit Code | Meaning |
|-----------|---------|
| `0` | Render completed without errors |
| `2` | Invalid argument or missing prompt file |
| `3` | Reference image failed to decode |
| `5` | Render queue aborted, see `render.log` |
| `7` | Network or session error during inference |

## Troubleshooting

### Renders Stuck at "Queued" in Pro Mode

A Pro Detail render never leaves the queued state and the progress bar does not advance.
1. Open `%LOCALAPPDATA%\Ideogram3Pro\logs\render.log` and check for `E_QUEUE_TIMEOUT`.
2. Reduce `cli.maxParallelJobs` to `1` inside `config.json` and restart the client.
3. Confirm the network uplink exceeds 20 Mbps with a speed test on the same adapter.
4. Clear `%LOCALAPPDATA%\Ideogram3Pro\queue\` and re-submit from the Batch panel.

### Text in Logo Mode Appears Garbled

Letters render as blobs or merge when using Logo + Text mode at 2048 px.
1. Enable OCR-guided text in the prompt panel (toggle "Text Lock").
2. Put the exact word in double quotes inside the prompt, for example `a badge reading "ACME"`.
3. Switch aspect to `1:1` or `4:5`, which the text engine handles best.
4. Regenerate with a fixed seed to compare variants without losing settings.

### Reference Edit Rejects PNG Files

Edit mode fails to load a reference image with exit code 3 from the CLI.
1. Re-save the image as 8-bit sRGB PNG with no embedded ICC profile.
2. Confirm the file path has no non-ASCII characters or trailing spaces.
3. Reduce reference resolution below 4096 px on the long edge.
4. Retry from the GUI first to isolate CLI-vs-UI transfer issues.

### Cache Fills the System Drive

Repeated renders exhaust disk space and exports fail with a write error.
1. Open Settings, Render Cache, and set the cache limit lower than `20` GB.
2. Move the cache with the "Relocate Cache" button to a secondary SSD.
3. Purge old renders with History, then "Delete All Before".
4. Verify free space in Explorer before starting a new Pro Detail batch.

## FAQ

### Can multiple users share one machine and keep separate presets?

Yes. Presets in `%APPDATA%\Ideogram3Pro\presets\` are per Windows user, while `%PROGRAMDATA%\Ideogram3Pro\styles\` is machine-wide and admin-managed, so shared style packs survive profile switches.

### Does the CLI support resuming an interrupted batch?

Yes. Failed rows are written to `%LOCALAPPDATA%\Ideogram3Pro\queue\` with their original prompts, and rerunning the same `--batch` command resumes from the last incomplete row rather than restarting from the top.

### How do I lock a specific style for a whole campaign?

Save a user preset under `%APPDATA%\Ideogram3Pro\presets\`, set it as the default in `config.json` via `render.defaultPreset`, then pass its name to the CLI with `--preset` in each batch invocation.

## Notes

Ideogram 3 Pro is a Windows desktop client. Ideogram is a trademark of its respective owner; this page documents the Windows build, its CLI helper, configuration paths, and support procedures for administrators and power users. Behavior can differ between stable and beta channels.