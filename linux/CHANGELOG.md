# Changelog — Linux version, up to 1.2.3

🇫🇷 [Version française](CHANGELOG.fr.md)

History of the Linux version while it was a separate project (boost-voices-5.1-linux). **Since 1.3.0, the changes of both systems are in the [CHANGELOG](../CHANGELOG.md) at the root of the repository.**

## [1.2.3] - 2026-12-21

### Fixed

- **Empty cells in the film chooser on Ubuntu 26.04.** GTK 4.22 reads every thumbnail of its file chooser as an SVG image, so a film that has a thumbnail (PNG) showed an empty cell, without even an icon; 1.2.2, which made the missing thumbnails, made it worse. Reproduced with GTK 4.22.2 of Ubuntu 26.04, also in a plain GTK program. Until GTK is fixed, the program replaces the picture of each thumbnail shown by the PNG file read properly (only with GTK 4.21 or later). The Space fix of 1.2.1 still works with GTK 4.22.

## [1.2.2] - 2026-12-21

### Fixed

- **Thumbnails in the film chooser.** The program's own file chooser (version 1.2.1) shows the thumbnails it finds in the desktop's thumbnail cache but, unlike the system one, never made any: the films of a folder never opened in Files appeared without thumbnails. The missing thumbnails of the films of the folder shown are now made in the background with ffmpeg (a frame a minute in), in the same cache as Files, and the folder is reloaded to show them. The Space fix of 1.2.1 is kept.

## [1.2.1] - 2026-12-21

### Fixed

- **Space in the film chooser.** In the system's file chooser, typing a Space in the search opened the first file found, so a name of several words ("la gloire de mon père") could not be searched for. The program now shows its own file chooser, where Space goes to the search. It also opens in the folder of the current film.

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

First stable version: the whole chain (separation, voice processing, ducking, final levels, export) has been used on real films, with the fixes of versions 0.2.1 to 0.2.5.

### Fixed

- *Help* tab: the line giving the path of the manual, under the button, is no longer shown all selected (highlighted). It can still be selected with the mouse to copy it, and the path is shown without `../`.

## [0.2.5] - 2026-12-20

### Fixed

- **Echo on the voices.** The clarity EQ (ffmpeg `firequalizer`) delayed the processed voice by 0.1 s: the voice of the new Centre came 100 ms after the ambiance kept in the Centre, after the voice left in the other channels, and after the picture. In a stereo downmix especially, the voices sounded doubled. The delay is now removed right after the EQ; measured on a test film, the Centre is again aligned with the other channels (before: 105 ms late, now: same timing as the other channels). Films processed with 0.2.0 to 0.2.4 should be exported again (the separation is reused, so it takes only a few minutes).

## [0.2.4] - 2026-12-20

### Added

- *☰ → Preferences*: **interface theme**, System theme (default, follows the light or dark style of the desktop, also when it changes), Dark or Light, applied at once.
- **Closing the window during a processing asks first**: *Continue the processing* or *Quit* (an interrupted separation resumes where it stopped).

### Fixed

- **The *Open the full manual in the browser* button did nothing** on some systems: the error of the opening was ignored (the desktop portal refuses `file://` links, and a browser installed as a Snap cannot read `/usr/share` nor the inside of the AppImage). The manual is now handed to the browser through the portal, which works with sandboxed browsers, then opened directly or with `xdg-open` if needed; the path of the manual is shown under the button, with the reason if it still cannot be opened. *Show the result* opens the folder the same way, and says so in the log if it fails.

## [0.2.3] - 2026-12-20

### Added

- **The calculation precision adapts to the computer.** The separation model is now shipped in three variants: fp32, fp16, and fp16 with the GRU layers in fp32. In automatic mode (the default), the first separation on a graphics card starts with a speed test of each variant (about a minute); the fastest one is kept and remembered for this card and this version, and the log shows the measured times. fp16 gives the same sound as fp32 (difference below −60 dB). On the processor the computation stays in fp32 (fp16 is slower there). Until 0.2.2, the program always computed in fp32, whereas the `voix-tout.sh` script computes in fp16.
- *☰ → Preferences*: **Calculation precision** (Automatic, fp32, fp16 with GRU layers in fp32, fp16), the result of the last speed test, and a *Test again* button.
- Command line: `--precision auto|fp32|fp16|fp16-gru32`.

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

First public release. Boost voices 5.1 replaces the Audacity chain (macros `Voix-1`, `Voix-2`, `Voix-3` and the `voix-tout.sh` script) by a single program with a window, which does the whole job on a film without Audacity and without Python.

### Added

- **Graphical interface in GTK 4**, in the style of Planche-Contact: a *Processing* tab with every setting, a *Help* tab that opens the full manual, an *About* tab, and a ☰ menu with **Preferences** (interface language).
- **Four languages**: English, French, German and Spanish. The program follows the system language and falls back to English, with a warning, when the system language is not available. The language can be forced in *☰ → Preferences* (applied at the next start) or with `--language`.
- **Full manual** in the four languages (`docs/boost-voices-manual*.html`), opened by the *Help* tab.
- **Final level of every channel adjustable** (Front left/right, Centre, LFE, Rear left/right), applied **after** all the effects (ducking, limiter...), plus the ceiling of the per-channel limiter.
- **Clarity EQ strength** slider (0 to 100 %, 50 % by default).
- **Readable log**: it scrolls by itself, can be selected and copied (*Copy the log* button), shows the time of each line and the duration of each step.
- **Warning when the separation would run on the processor** (no usable graphics card): the reason and an estimate of the duration are shown, with *Continue on the processor* or *Cancel*.
- **Debian package** (`build-deb.sh`) and **AppImage** (`build-appimage.sh`, with ffmpeg included), built by the GitHub Actions workflow and attached to each release with their `.sha256` fingerprints.
- The program can be opened on a film from the file manager (*Open with*), or with `boost-voices FILM`.
- `--version` option.
- Bilingual project documentation: README, CHANGELOG, CONTRIBUTING, CODE_OF_CONDUCT, SECURITY and PROJECT_CONTEXT, in English and in French.
- Application icon (the same for the Linux and Windows versions).

### Changed

- **The clarity EQ is now applied to the separated voice only**, no longer to the whole Centre channel. With the curve of the Audacity macros applied to everything, the ambiance kept in the Centre lost its bass and gained presence, and since ducking also lowers the bass-rich front and rear channels while someone speaks, the processed soundtrack sounded **brighter** than the original. There is no change of pitch (checked with test tones on the six channels): only the tone balance was affected. The ambiance now keeps its own tone, and the EQ strength is adjustable (50 % by default, 100 % = the curve of the macros).
- **Much faster separation on NVIDIA graphics cards**: the model is now exported with fixed sizes and simplified (3,350 operations instead of 11,715), and the next block is prepared while the graphics card computes the current one. The log shows the computation time of the model for each 6-second block.
- The ONNX Runtime shipped for Linux is version 1.23.2 for **CUDA 12**: newer versions need CUDA 13, which no longer supports GTX 10xx (Pascal) cards.
- The settings file is now `settings.json` (the former `reglages.json` is still read).

### Fixed

- Compatibility with **ffmpeg 8**: the EQ filter had more points than recent ffmpeg versions accept.

## [0.1.0] - 2026-12-18

Test version, not published.

### Added

- First version of the program in Rust: AI separation of the voices of the Centre channel (Bandit Plus model converted to ONNX, STFT computed in Rust), voice processing (EQ, loudness, compressor, limiter), ducking of the other channels identical to Audacity's *Auto Duck*, per-channel limiter, AC3 / E-AC3 / FLAC export in an MKV file with the original tracks, and a command-line mode (`--cli`).
