# Changelog

🇫🇷 [Version française](CHANGELOG.fr.md)

All notable changes to **Boost voices 5.1 for Windows** will be documented in this file.

The project follows the recommendations of **Keep a Changelog** and **Semantic Versioning (SemVer)** as closely as possible. The version numbers follow those of the Linux version, [boost-voices-5.1-linux](https://github.com/gillesmagneville/boost-voices-5.1-linux): the same number means the same audio processing.

## [Unreleased]

## [1.2.1] - 2026-12-21

### Added

- **Tooltips on every setting and button** (except the obvious ones such as Choose…, Quit and Copy the log), in the main window, the advanced settings and the Preferences, in the 4 languages.

## [1.2.0] - 2026-12-21

New minor version grouping the new features of 1.1.0 and 1.1.1, with no other change:

- **Pseudo 5.1 from a stereo or mono track** (old films), see 1.1.0.
- **“Listen to 30 s” works before “Prepare”**: only the excerpt is separated, see 1.1.1.

## [1.1.1] - 2026-12-21

### Changed

- **“Listen to 30 s” works before “Prepare”.** The button used to stay greyed out (with “▶ Original” and “▶ Processed”) until the whole film had been separated, which takes hours. It is now available as soon as a film is loaded: if the whole film is not separated yet, only the chosen 30 seconds are (with 3 seconds around them), about a minute on a graphics card; the voice level is then measured on the excerpt. The separated excerpt is kept, so listening again at the same place with other settings is immediate.
- A voice too quiet to be measured (below −60 LUFS, no speech) no longer gets a +40 dB gain.

## [1.1.0] - 2026-12-21

### Added

- **Pseudo 5.1 from a stereo or mono track** (old films). When a film has no 5.1 track, a stereo or mono track can be processed: the voices are separated from it and become the Centre, the front channels get the original sound without the voice, the rear channels the difference between left and right (reverberation, width) and a little ambiance, slightly delayed (15 to 30 ms) and softened above 7 kHz, and the LFE the bass below 120 Hz. Then ducking, limiter and final levels work as for a 5.1 film. The track chosen by default is the first 5.1 track, else the first stereo track, else the first mono track; the window and the log say when a pseudo 5.1 track is built.

## [1.0.0] - 2026-12-21

First stable version: the whole chain (separation, voice processing, ducking, final levels, export) has been used on real films, with the fixes of versions 0.2.1 to 0.2.5. Same engine as Boost voices 5.1 for Linux 1.0.0.

## [0.2.5] - 2026-12-20

### Fixed

- **Echo on the voices.** The clarity EQ (ffmpeg `firequalizer`) delayed the processed voice by 0.1 s: the voice of the new Centre came 100 ms after the ambiance kept in the Centre, after the voice left in the other channels, and after the picture. In a stereo downmix especially, the voices sounded doubled. The delay is now removed right after the EQ; measured on a test film, the Centre is again aligned with the other channels (before: 105 ms late, now: same timing as the other channels). Films processed with 0.2.0 to 0.2.4 should be exported again (the separation is reused, so it takes only a few minutes).

## [0.2.4] - 2026-12-20

### Added

- *☰ → Preferences*: **interface theme**, System theme (default, follows Windows), Dark or Light, applied at once to the window, its title bar and its dialogs.

### Changed

- Closing the window during a processing now asks *Continue the processing* or *Quit*, in the same words as the Linux version.
- The *Help* tab shows the path of the manual under the button, and the reason if it cannot be opened.

## [0.2.3] - 2026-12-20

### Added

- **The calculation precision adapts to the computer.** The separation model is now shipped in three variants: fp32, fp16, and fp16 with the GRU layers in fp32. In automatic mode (the default), the first separation on a graphics card (DirectML) starts with a speed test of each variant (about a minute); the fastest one is kept and remembered for this card and this version, and the log shows the measured times. fp16 gives the same sound as fp32 (difference below −60 dB). On the processor the computation stays in fp32 (fp16 is slower there). Until 0.2.2, the program always computed in fp32, whereas the `voix-tout.sh` script computes in fp16.
- *☰ → Preferences*: **Calculation precision** (Automatic, fp32, fp16 with GRU layers in fp32, fp16), the result of the last speed test, and a *Test again* button.

## [0.2.2] - 2026-12-19

### Fixed

- **The ducking now follows the real dialogues.** The spoken passages were looked for in the processed Centre, which also holds the ambiance put back at −12 dB; once the Centre was brought to its loudness target, that ambiance stayed above the detection threshold, so the program found only a few "passages" covering 100 % of the film, and the front and rear channels stayed lowered all the time. The passages are now found on the processed voice alone (as the Audacity *Auto Duck* on the voice track did): on a test film with five lines of dialogue, 0.2.1 found 1 passage covering 100 % of the film, 0.2.2 finds the 5 lines (62 % of the film), and the ambiance comes back up between them. On a whole film, expect hundreds of passages.
- The separation already done for a film is reused: there is no need to separate it again, just start the export.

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
