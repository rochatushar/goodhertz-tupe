<h1 align="center">Goodhertz Tupe - Analog Tape and Tube Character Processor for Windows 10/11</h1>

<p align="center"><i>Goodhertz Tupe is an analog-modeled saturation and tone shaping plugin for mixing, mastering, and sound design work. This page documents the Windows build for audio engineers, producers, and post-production editors who need protocol-level detail on configuration, shortcuts, and the headless render tool.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-ea580c?style=flat" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Goodhertz Tupe on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rochatushar.github.io/goodhertz-tupe/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Tupe runs as a VST3, AAX, and standalone application on Windows, combining two tape engines, a tube stage, and a passive tone stack in a single signal path. Below is a breakdown of what the build contains and who typically reaches for it.

### What It Does

Tupe applies harmonic saturation and frequency-dependent compression modeled after tape machines and vacuum tube circuits. The tape section offers two distinct machine voicings with independent wow/flutter and bias controls, while the tube stage adds even-order harmonics with a drive compensation trim.

### Who It Is For

Mix engineers use Tupe on bus groups to glue drums and add upper-mid density. Mastering engineers run it at low drive settings for subtle coloration. Sound designers push the tube stage into self-oscillation territory for texture layers. The standalone build exists for offline processing without a DAW.

### What Ships in the Build

The Windows installer registers VST3 and AAX plugins, deploys the standalone application, and installs the `tupe-cli` headless renderer used for batch processing. Presets for both tape engines ship in the factory bank, alongside a reference guide in PDF form.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (21H2, 64-bit) | Windows 11 (23H2, 64-bit) |
| CPU | 2-core x86-64, SSE4.2 | 4-core x86-64, AVX2 |
| RAM | 4 GB | 8 GB |
| Display | 1280x720, 100% scaling | 1920x1080, 125% scaling |
| Storage | 250 MB free | 500 MB free (preset + cache) |
| Host | VST3 or AAX host | AAX host with DSP buffer ≥ 256 samples |

## Key Features

* **Dual Tape Engine** , switches between two machine voicings that differ in harmonic profile and high-frequency rolloff.
* **Independent Wow and Flutter** , modulates pitch and amplitude separately for each tape engine.
* **Tube Drive Stage** , adds even-order harmonics with a linked output trim to preserve level.
* **Passive Tone Stack** , shapes low and high shelves without adding resonance at the corner frequencies.
* **Mix and Delta Monitoring** , blends dry and wet signal and auditions the removed portion via delta monitoring.
* **Oversampling Toggle** , runs the saturation stage at 2x or 4x to reduce aliasing on aggressive settings.
* **Headless Renderer** , processes WAV files offline through `tupe-cli` without loading a DAW.
* **Preset A/B Slots** , stores two independent parameter states for quick comparison during mixing.

## Configuration

| Path | Purpose |
|------|---------|
| `%APPDATA%\Goodhertz\Tupe\settings.json` | Global UI state, oversampling default, and engine preference |
| `%APPDATA%\Goodhertz\Tupe\presets\` | User preset bank written by the plugin and standalone app |
| `%LOCALAPPDATA%\Goodhertz\Tupe\cache\` | Oversampling impulse caches and waveform thumbnails |
| `%PROGRAMDATA%\Goodhertz\Tupe\factory\` | Factory preset bank, read-only, replaced on update |
| `%LOCALAPPDATA%\Goodhertz\Tupe\logs\` | Rotating debug logs for plugin and CLI sessions |
| `%PROGRAMDATA%\Goodhertz\Tupe\license.dat` | Machine-bound license blob, written by activation |

| Setting | Default | Notes |
|---------|---------|-------|
| Oversampling | 2x | Applies to tape and tube stages; 4x raises CPU roughly 60% |
| Default engine | Tape A | Standalone and new plugin instances open with this engine |
| Delta monitor behavior | Hold | Toggles momentary (hold) or latching (click) |
| Auto-gain compensation | On | Matches output level to input across drive changes |
| Preset browser columns | Name, Date | Reorderable in settings.json |
| Log level | Info | Set to Debug for CLI troubleshooting |
| Update channel | Stable | Switch to Beta to receive pre-release engine builds |

## Engine Comparison

| Engine | Harmonic profile | Aliasing at 1x | CPU (single core, 48 kHz) | Best for |
|--------|------------------|----------------|---------------------------|----------|
| Tape A | Odd-dominant, tighter lows | -84 dBFS | 3.1% | Drum bus, kick and snare density |
| Tape B | Even-dominant, softer top | -80 dBFS | 3.4% | Vocal chains, acoustic instruments |
| Tube | Even-order, rich upper mids | -78 dBFS | 2.7% | Bass DI, synth saturation |
| Tape A + Tube | Mixed odd and even | -81 dBFS | 5.9% | Mastering chains, mix bus |
| Bypassed tape, tube only | Even-order only | -86 dBFS | 1.9% | Subtle color on clean sources |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Toggle bypass | `Ctrl+B` |
| Toggle delta monitor | `Ctrl+D` |
| Switch A/B preset slots | `Ctrl+Shift+A` |
| Copy A to B slot | `Ctrl+Shift+C` |
| Reset current parameter to default | `Alt+Click` on control |
| Fine-adjust any knob | `Ctrl+Drag` |
| Cycle engine (A → B → Tube) | `Ctrl+E` |
| Save preset | `Ctrl+S` |
| Open preset browser | `Ctrl+P` |
| Toggle oversampling | `Ctrl+O` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--input` | Path to WAV | Source file for offline processing |
| `--output` | Path to WAV | Destination file; overwrites unless `--no-clobber` |
| `--engine` | `tape-a`, `tape-b`, `tube`, `mixed` | Selects which stage the renderer engages |
| `--oversample` | `1`, `2`, `4` | Sets oversampling factor for the render pass |
| `--preset` | Name or path | Loads a factory or user preset before render |
| `--drive` | 0.0 to 10.0 | Overrides the drive parameter after preset load |
| `--no-clobber` | none | Fails instead of overwriting an existing output file |
| `--log-level` | `info`, `debug`, `trace` | Controls CLI log verbosity |

```bash
tupe-cli --input "C:\audio\stem.wav" --output "C:\audio\stem_tupe.wav" --engine mixed --oversample 4 --preset "Mix Bus Glue"
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Render completed successfully |
| 2 | Invalid argument or unknown flag |
| 3 | Input file unreadable or unsupported format |
| 4 | Output path exists and `--no-clobber` was set |
| 5 | License validation failed |

## Troubleshooting

### Plugin does not appear in host after install

The VST3 bundle is registered but the host has not rescanned its plugin folders.

1. Confirm `C:\Program Files\Common Files\VST3\Tupe.vst3` exists.
2. Open the host's plugin manager and force a full rescan rather than a fast scan.
3. Check that the host is running as a 64-bit process; Tupe has no 32-bit build.
4. Verify `%PROGRAMDATA%\Goodhertz\Tupe\factory\` is readable by the current user.
5. Restart the host after the rescan completes.

### Clicks or dropouts during playback

CPU spikes occur when oversampling is raised alongside a small host buffer.

1. Lower the oversampling factor to 2x in the plugin settings panel.
2. Raise the host DSP buffer to 256 or 512 samples.
3. Close the standalone app if it is running concurrently with the plugin.
4. Check `%LOCALAPPDATA%\Goodhertz\Tupe\logs\` for repeated render-time warnings.
5. Disable the tube stage if dropouts persist on a low-core machine.

### tupe-cli reports exit code 5

The license blob is missing or does not match the current machine.

1. Launch the standalone application and complete activation.
2. Confirm `%PROGRAMDATA%\Goodhertz\Tupe\license.dat` exists and is readable.
3. Re-run the CLI with `--log-level debug` to capture the exact failure.
4. If hardware changed, re-activate through the account portal.
5. Rerun the render after activation succeeds in the GUI.

### Presets missing after update

The factory bank is replaced on update, but user presets live elsewhere and should persist.

1. Check `%APPDATA%\Goodhertz\Tupe\presets\` for user-saved presets.
2. Confirm `%PROGRAMDATA%\Goodhertz\Tupe\factory\` contains the new bank files.
3. Open the preset browser and hit refresh (`Ctrl+P` then the refresh control).
4. Restore from backup if the user preset folder was removed by a cleanup tool.
5. Contact support with the log file if the factory bank remains empty.

## FAQ

### Does the standalone app share settings with the plugin?

Yes. Both read `%APPDATA%\Goodhertz\Tupe\settings.json` for global defaults such as oversampling and preferred engine, so a change made in one is applied the next time the other opens.

### Can I run tupe-cli without a GUI session?

Yes, `tupe-cli` is a console binary and works over SSH or in scheduled tasks, but activation must have been completed at least once in an interactive session on that machine to write the license blob.

### Does oversampling change the sound at low drive settings?

Marginally. At drive values below 2.0 the difference between 1x and 2x is typically inaudible on most sources; 4x matters mainly on hard transients and when the tube stage is pushed.

## Notes

Goodhertz Tupe is a product of Goodhertz, Inc. Windows, VST, AAX, and related marks belong to their respective owners. Parameter defaults and paths reflect the current Windows build and may change between releases.