# Changelog

🇫🇷 [Version française](CHANGELOG.fr.md)

All notable changes to **Boost voices 5.1 for Windows** will be documented in this file.

The project follows the recommendations of **Keep a Changelog** and **Semantic Versioning (SemVer)** as closely as possible. The version numbers follow those of the Linux version, [boost-voices-5.1-linux](https://github.com/gillesmagneville/boost-voices-5.1-linux): the same number means the same audio processing.

## [0.2.1] - 2026-12-19

### Fixed

- **After *Prepare*, the log now says that no file has been written yet** and that *Start the export* creates the film (it reuses the separation already done). Before, *Prepare* ended silently after "✔ Voice separation", which looked like a failed export.
- **At the end of an export, the log gives the path of the file really written** ("✔ File written: …"), and the *Show the result* button opens its folder.
- **If the chosen folder cannot be written to, the file is written to the Videos folder** (else the home folder, else the work folder) under a name every system accepts, and the log says so: hours of separation always end in a file. The check is made before the long steps.
- An internal error of the program is now written in the log with its message, instead of stopping without a word.

## [0.2.0] - 2026-12-19

First release for Windows. It does the same processing as version 0.2.0 for Linux, with a native Windows window and installer.

### Added

- **Windows window in WinUI 3**, in the style of Planche-Contact for Windows: a *Processing* tab with every setting, a *Help* tab that opens the full manual, an *About* tab, and a ☰ menu with **Preferences** (interface language).
- **Rust engine** (`engine\boost-voices-engine.exe`) shared in code with the Linux version: voice separation by the Bandit Plus model, clarity EQ on the voice (adjustable strength, 50 % by default), loudness normalisation, compressor, limiter, ducking, per-channel limiter and **final level of every channel adjustable, applied after all the effects**.
- **Graphics card through DirectML** (ONNX Runtime 1.24.4): any DirectX 12 card (NVIDIA including GTX 10xx, AMD, Intel), with nothing to install but the graphics driver.
- **Warning when the separation would run on the processor**: the reason and an estimate of the duration are shown, with *Continue on the processor* or *Cancel*.
- **30-second excerpts** to compare *Original* and *Processed* before exporting.
- **Readable log**: it scrolls by itself, shows the time of each line and the duration of each step, and the *Copy the log* button copies it.
- **Four languages**: English, French, German and Spanish, following Windows, with English as the fallback (and a warning); the language can be forced in *☰ → Preferences*.
- **Full manual** in the four languages (`docs\boost-voices-manual*.html`).
- **NSIS installer** in four languages, per user (no administrator rights), with ffmpeg 8.1, ONNX Runtime with DirectML and the separation model included; Start menu shortcut, *Open with* entry for video files, entry in *Settings › Apps*, clean uninstall.
- GitHub Actions workflow: engine tests, window build, a real run of the engine on Windows, installer, install/uninstall check, and publication of the release of each new version.
- Bilingual project documentation: README, CHANGELOG, CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, PROJECT_CONTEXT and ARCHITECTURE, in English and in French.
- Application icon (the same as the Linux version).
