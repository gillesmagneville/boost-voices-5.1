<p align="center">
  <img src="assets/icons/hicolor/256x256/apps/boost-voices.png" alt="Boost voices 5.1" width="160">
</p>

<h1 align="center">Boost voices 5.1 for Windows</h1>

<p align="center">
🇫🇷 <a href="README.fr.md">Version française</a>
</p>

<p align="center">
<strong>Clearer dialogue in the 5.1 soundtracks of films</strong>
</p>

<p align="center">

![GitHub release](https://img.shields.io/github/v/release/gillesmagneville/boost-voices-5.1-windows)
![GitHub issues](https://img.shields.io/github/issues/gillesmagneville/boost-voices-5.1-windows)
![License](https://img.shields.io/badge/License-GPLv3-blue.svg)
![Platform](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6)
[![Linux](https://img.shields.io/badge/Linux-boost--voices--5.1--linux-orange)](https://github.com/gillesmagneville/boost-voices-5.1-linux)
![WinUI](https://img.shields.io/badge/WinUI-3-5C2D91)
![Rust](https://img.shields.io/badge/Rust-2024-B7410E)

</p>

Voices drowned in music and effects, a TV volume that goes up for every line and down for every explosion: Boost voices 5.1 adds to your film a **new 5.1 soundtrack where dialogue is easy to follow**, without touching the picture or the original tracks.

No 5.1 track? From a **stereo or mono** track (old films), it builds a **pseudo 5.1** track: the separated voice in the Centre, the rest of the sound in front, a little ambiance at the rear.

---

## Download

**Latest release: [v1.2.0](https://github.com/gillesmagneville/boost-voices-5.1-windows/releases/tag/v1.2.0)** — the Linux version is a separate project, [boost-voices-5.1-linux](https://github.com/gillesmagneville/boost-voices-5.1-linux).

**Windows 10 (version 1809 or later) and Windows 11 — 64-bit**

[Download `boost-voices-1.2.0-setup.exe`](https://github.com/gillesmagneville/boost-voices-5.1-windows/releases/download/v1.2.0/boost-voices-1.2.0-setup.exe)

Run it: no administrator rights are needed, and everything is included (ffmpeg, ONNX Runtime with DirectML, the separation model). The program then appears in the Start menu (*Boost voices 5.1*) and in the *Open with* menu of video files.

The installer is not signed: if SmartScreen shows "Windows protected your PC", click *More info*, then *Run anyway*. Its `.sha256` fingerprint is on the release page (`Get-FileHash boost-voices-1.2.0-setup.exe` in PowerShell).

To uninstall: *Settings › Apps › Installed apps › Boost voices 5.1 › Uninstall*.

---

## What it does

1. **The Centre channel is cleaned by AI.** The [Bandit Plus](https://github.com/ZFTurbo/Music-Source-Separation-Training) model separates speech from music and effects; the ambiance is put back at a lower level (−12 dB by default).
2. **The voice is processed**: clarity EQ (low cut, 2–6 kHz presence, adjustable strength), loudness normalisation, compressor, limiter.
3. **Front and rear channels are lowered while someone speaks** (ducking, −12 dB by default, same algorithm as Audacity's *Auto Duck*).
4. **Every channel gets a peak limiter and an adjustable final level**, applied after all the effects (by default −3 dB on fronts and rears, 0 dB on Centre and LFE).

The video, subtitles, chapters and original audio tracks are copied untouched into a new file, `Film [voix+].mkv`, next to the original. The new track comes first, so players choose it by default.

## Features

- **Everything is adjustable** in the window, and a **30-second excerpt** can be compared (*Original* / *Processed*) before exporting the whole film.
- **AC3 640 kb/s** (plays everywhere), **E-AC3** or **FLAC** output.
- **Any graphics card**: the separation runs through DirectML on any DirectX 12 card (NVIDIA, AMD, Intel), with nothing to install but the graphics driver; without one, the program warns, gives an estimate of the duration and offers to continue on the processor.
- **The separation is done once per film** and resumes where it stopped if interrupted; the settings can then be changed and the film exported again in a few minutes.
- **Clear log**: time of each line, duration of each step, copy button.
- **Four languages**: English, French, German and Spanish (*☰ → Preferences*).
- **Full manual** in the four languages (*Help* tab).
- No Python, no Audacity: a Rust engine and a native Windows window.

## Using it

1. **Choose the film**, then the soundtrack to process (5.1, stereo or mono).
2. **Prepare**: voice separation by the AI, the longest step (a few tens of minutes for a 2-hour film with a graphics card).
3. **Listen to 30 s** at the chosen place, compare *Original* and *Processed*, adjust, listen again.
4. **Export**: the new file is created next to the original.

The working files (about 5 GB for a 2-hour film) stay until you click *Clean up*. Everything is explained in the [manual](docs/boost-voices-manual.en.html).

## Building from source

The engine is cross-compiled on Linux; the window is built on Windows (the WinUI build tools only run there). The GitHub Actions workflow does both and builds the installer: see [CONTRIBUTING.md](CONTRIBUTING.md#building) for the commands, and [ARCHITECTURE.md](ARCHITECTURE.md) for how the parts fit together.

## Documentation

- [User manual](docs/boost-voices-manual.en.html) (also in [French](docs/boost-voices-manual.html), [German](docs/boost-voices-manual.de.html) and [Spanish](docs/boost-voices-manual.es.html))
- [Changelog](CHANGELOG.md)
- [Architecture](ARCHITECTURE.md) · [Project context](PROJECT_CONTEXT.md)
- [Contributing](CONTRIBUTING.md) · [Code of conduct](CODE_OF_CONDUCT.md) · [Security policy](SECURITY.md)

## License

Boost voices 5.1 is free software, distributed under the **GNU General Public License version 3** (GPL-3.0-only): see [LICENSE](LICENSE).

The code of conduct is the Contributor Covenant 3.0 (CC BY-SA 4.0). The separation model and ONNX Runtime are under the MIT license; the bundled ffmpeg build (BtbN) is under the GPL.

## Credits

- Author: **Gilles MAGNEVILLE**. Designed with the help of Claude.ai (Anthropic).
- Bandit model: K. N. Watcharasupat et al., *A Generalized Bandsplit Neural Network for Cinematic Audio Source Separation* (2023); Bandit Plus checkpoint and code from [ZFTurbo/Music-Source-Separation-Training](https://github.com/ZFTurbo/Music-Source-Separation-Training) (MIT).
- [ffmpeg](https://ffmpeg.org/) ([BtbN builds](https://github.com/BtbN/FFmpeg-Builds)), [ONNX Runtime](https://onnxruntime.ai/) with DirectML, [ort](https://github.com/pykeio/ort), [Windows App SDK / WinUI 3](https://learn.microsoft.com/windows/apps/windows-app-sdk/), [NSIS](https://nsis.sourceforge.io/).
