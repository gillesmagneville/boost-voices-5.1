<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Boost voices 5.1 — Architecture

🇫🇷 [Version française](ARCHITECTURE.fr.md)

This document is the technical contract of the project: what each program
does, what they say to each other, and what must change together. The
reasons behind it are in [PROJECT_CONTEXT.md](PROJECT_CONTEXT.md).

## The repository

```
linux/                the Linux program: one Rust executable with a GTK 4 window
  src/                  main.rs, ui.rs, tracks_ui.rs, thumbs.rs + the shared audio modules
  src/locales/          fr.rs, de.rs, es.rs (English is the key)
  docs/                 the manual of the Linux version (fr, en, de, es)
  packaging/ debian/ metainfo/ screenshots/
  build-deb.sh, build-appimage.sh
windows/              the Windows program: Rust engine + C# WinUI 3 window
  engine/src/           main.rs, events.rs + the shared audio modules
  engine/src/locales/   fr.rs, de.rs, es.rs, used by the window too
  app/                  BoostVoices (window), BoostVoices.Core (+ .Tests)
  installer/            installer.nsi (NSIS)
  docs/                 the manual of the Windows version (fr, en, de, es)
  tools/                fetch-runtime.sh, check-install.ps1, check-advanced-settings.ps1, check-analysis.ps1, check-layout.ps1, check-lock.ps1, check-logs.ps1
  build-installer.sh
assets/icons/         the icon (SVG + PNG 16…512), shared
tools/                set-version.sh, release-notes.sh, is-release-merge.sh,
                      needs-full-build.sh, publish-release.sh,
                      check-shared-code.sh, model/ (conversion of the model)
.github/workflows/    build.yml: both systems, then one release (release PRs)
VERSION               the version of both systems
```

## The shared audio processing

The audio processing is the same Rust code on both systems:

| File | Role |
|---|---|
| `pipeline.rs` | The whole processing (`Job`): extraction, separation call, Centre graph (`centre_graph`, `eq_filter`), loudness (cached in `sonie.txt`), ducking, pseudo 5.1 for stereo/mono (`upmix_graph`), final levels, number of channels of the output (`Mixer`), export, excerpt, early check of the file format (`check_format`) |
| `separate.rs` | ONNX Runtime: CUDA (Linux) or DirectML (Windows), opening the model on the graphics card or the processor (`Device` with the reason), block timing, the separation loop (model on its own thread, next block prepared meanwhile) |
| `stft.rs` | STFT / iSTFT (n_fft 2048, hop 512, Hann, normalised, centred), identical to `torch.stft` / `torch.istft` |
| `work.rs` | What the work folder keeps of each file: the settings its processing began with (`run.json`, on which the window locks its own), how far it got, the clean-up offered when closing or at any time, except for a file being processed (`in-use.lock`) |
| `report.rs` | What the log says at the start of each task: the file, the track, every setting used and the original value of those changed. A new setting does not compile until it is dealt with there |
| `analysis.rs` | Settings suggested for a file: what is measured on separated samples (`Measures`, kept in `analyse.json`), the choice of the settings (`suggest`) and its explanation (`explain`). `pipeline::analyse` reads and separates the samples |
| `balance.rs` | Voice levelling: finds the lines of dialogue in the separated voice (`lines`), their level (BS.1770), the usual level of the file (`usual_level`) and the gain that brings them closer (`curve`) |
| `dsp.rs` | Auto Duck and the look-ahead peak limiter |
| `ffmpeg.rs` | Finding ffmpeg / ffprobe / ffplay (bundled first, then `PATH`), probing the file, finding where an excerpt can be cut without re-encoding (`cut_before`), running ffmpeg with progress |
| `format.rs` | The formats of the output file (`FileFormat`): what the window offers, what each one can hold (tracks, subtitles, codecs) and what to tell the user it does not keep; codec and channels of the new track (`encoding`, `out_channels`) |
| `tracks.rs` | The names and languages of the tracks of the output file: what the window shows (`rows`, `languages`), what the user changed (`Edit`, in `Job::tracks`), the ffmpeg options of each format (`metadata`) and what the format keeps of them (`format_note`) |

These files are **identical** in `linux/src/` and `windows/engine/src/`;
`tools/check-shared-code.sh` (run by the CI) fails as soon as they differ.
`settings.rs` and `i18n.rs` are almost identical (Windows adds
`settings_file()` and `table()`; Linux saves the settings itself).

## Linux (`linux/`)

One executable, `boost-voices`: the GTK 4 window (default) or the command
line (`--cli`), both calling the same pipeline.

| File | Role |
|---|---|
| `main.rs` | Entry point: language, `--cli`, `--version`, file given as argument; `resource_dirs()` (next to the program, `$APPDIR/share/boost-voices`, `/usr/lib/boost-voices`, `/usr/share/boost-voices`) and `ort_library()` |
| `ui.rs` | The window: *Processing*, *Help*, *About* tabs, ☰ menu → *Preferences* (language), advanced settings, excerpt player, log, CPU-fallback dialog. The settings are in three columns; `fit_width` moves the third one below the others when the window is too narrow for the language and the font |
| `logs.rs` | The logs the user chose to save, one text file each in `~/.local/state/boost-voices/logs` (outside the work folder) |
| `tracks_ui.rs` | The *Names of the tracks* window |
| `thumbs.rs` | Missing thumbnails of the file chooser, made with ffmpeg (and the GTK 4.22 workaround) |

The window never processes audio: it builds a `Job` and runs the pipeline
on a thread, reading a shared `Progress` (fraction, message, log lines,
question for a dialog). The `.deb` installs to `/usr/lib/boost-voices/`
(program, ONNX Runtime with CUDA, model) and `/usr/share/boost-voices/`
(manual); the AppImage carries the same plus ffmpeg.

## Windows (`windows/`)

### Overview

```
 File Explorer / Start menu
      │  BoostVoices.exe ["C:\Videos\Video.mkv"]
      ▼
 BoostVoices.exe                       the window (C#, WinUI 3)
      │  starts, as often as needed:
      │    engine\boost-voices-engine.exe info | strings | probe FILE
      │    engine\boost-voices-engine.exe preview | export-excerpt | export FILE --track N --settings FILE
      │    engine\boost-voices-engine.exe clean FILE
      │  reads its standard output (one JSON object per line),
      │  answers its questions on its standard input ("yes" / "no" / "cancel")
      ▼
 boost-voices-engine.exe               the engine (Rust)
      │  runs ffmpeg / ffprobe (next to it, in engine\)
      │  runs the model bandit.onnx with onnxruntime.dll + DirectML.dll
      ▼
 Video [voix+].mkv (or .mp4, .mp3…)     next to the file
```

Two separate programs, on purpose, as in Planche-Contact for Windows:

* **The window never processes audio.** The separation (tens of minutes)
  and the export run in the engine's own process: the window stays
  responsive, and stopping a task is stopping that process.
* **The engine is the code of the Linux version.** Its audio modules are
  the same files as in `linux/src/` (see above): both versions produce the
  same sound with the same settings.
* **Translations live in one place**: the engine's tables, which the window
  reads with the `strings` command.

### The engine (`windows/engine/`)

| File | Role | Linux counterpart (`linux/`) |
|---|---|---|
| `main.rs` | Commands, options, `resource_dirs()` (the engine's folder, then `lib\`), `ort_library()`, JSON replies | `src/main.rs` (window and CLI replaced by commands) |
| `events.rs` | JSON events on stdout, answers on stdin | — (GTK dialogs on Linux) |
| `pipeline.rs` | The whole processing (`Job`): extraction, separation, Centre graph, loudness, ducking, final levels, export, excerpt | `src/pipeline.rs` (identical) |
| `separate.rs` | ONNX Runtime: DirectML (Windows) or CUDA (Linux), block timing, separation loop | `src/separate.rs` (identical) |
| `analysis.rs` | Settings suggested for a file: what is measured on separated samples (`Measures`, kept in `analyse.json`), the choice of the settings (`suggest`) and its explanation (`explain`). `pipeline::analyse` reads and separates the samples | identical |
| `balance.rs` | Voice levelling: finds the lines of dialogue in the separated voice (`lines`), their level (BS.1770), the usual level of the file (`usual_level`) and the gain that brings them closer (`curve`) | identical |
| `stft.rs`, `dsp.rs` | STFT / iSTFT, Auto Duck, look-ahead limiter | identical |
| `work.rs` | What the work folder keeps of each file: the settings its processing began with (`run.json`, on which the window locks its own), how far it got, the clean-up offered when closing or at any time, except for a file being processed (`in-use.lock`) | identical |
| `report.rs` | What the log says at the start of each task: the file, the track, every setting used and the original value of those changed. A new setting does not compile until it is dealt with there | identical |
| `ffmpeg.rs` | Finding and running ffmpeg / ffprobe, cutting excerpts (`cut_before`) | identical |
| `format.rs` | The formats of the output file and what each one keeps | identical |
| `tracks.rs` | The names and languages of the tracks of the output file | identical |
| `settings.rs` | `Settings` (every adjustable value), `%APPDATA%\boost-voices\config\settings.json` | identical, plus `settings_file()` |
| `i18n.rs`, `locales/` | Translations: English text is the key; `fr.rs`, `de.rs`, `es.rs` | identical, plus `table()` and the system language given by the window; the tests also scan `app\*.cs` |
| `i18n_scan.rs` | Tests only: finds the texts of the sources, translated or not | identical |

The engine is cross-compiled on Linux for `x86_64-pc-windows-gnu`, linked
statically (`.cargo/config.toml`): it needs no MinGW DLL (checked by the CI
and by `build-installer.sh`).

#### Commands

| Command | Writes |
|---|---|
| `--version` | `boost-voices-engine X.Y.Z` |
| `info` | `{"event":"info", "version", "settings_file", "logs_folder", "settings", "defaults", "channels", "codecs", "channel_choices", "video_formats", "sound_formats", "channels_note", "default_track_titles", "model", "model_found", "onnxruntime_found", "language"}` |
| `strings [--language L]` | `{"event":"strings", "language", "strings": {english: translation}}` |
| `probe FILE` | `{"event":"probe", "tracks":[{"index","description","usable","channels","locked_settings","track_edits"}], "first_usable", "duration", "duration_text", "has_video", "prepared", "default_output", "format_notes"}` |
| `tracks FILE --track N [--out FILE] [--track-edits FILE]` | `{"event":"tracks","editable","note","languages":[{"code","label"}],"tracks":[{"kind","index","label","name","language","original_name","original_language","kept"}]}` |
| `analyse FILE --track N` | events, then `{"event":"analysis","text","settings"}`: the explanation, already translated, and the suggested settings (null when there is nothing to change). No setting is changed |
| `preview FILE --track N --start S` | events, then `{"event":"preview","original","processed"}` (two WAV files); the length is the setting `excerpt_seconds` |
| `export-excerpt FILE --track N --start S [--out FILE]` | events, then `{"event":"done","output"}`: `<name>-voice-test-<length>` in the folder of `--out` |
| `export FILE --track N [--out FILE]` | events, then `{"event":"done","output"}` |
| `clean FILE` | `{"event":"done"}` |
| `work-files` | `{"event":"work_files","total","films":[{"dir","description","finished","in_use"}]}`: the files that still have work files |
| `clean-work-files --dir FOLDER…` | `{"event":"done"}`; only folders listed by `work-files` are deleted, except those of a file being processed |

Once `export` has begun on a file, the engine uses the settings
it began with (`run.json`, given as `locked_settings` by `probe`), whatever
`--settings` says, until its work files are cleaned up.

The names and languages of tracks changed by the user are not locked. The
window gives them to `preview`, `export` and `export-excerpt` with
`--track-edits FILE` (a JSON list of `{"kind","index","name","language"}`);
without it, those of the last processing of the file are used (`run.json`,
given as `track_edits` by `probe`).

Every task command also takes `--settings FILE` (the window saves its
settings there first) and `--language L`. While a task runs:

```
{"event":"log","text":"2026-12-25 21:04:12  ▶ Voice separation…"}
{"event":"progress","fraction":0.42,"message":"Voice separation: 42 %"}
{"event":"question","text":"No usable graphics card… Continue on the processor?"}
{"event":"error","message":"…"}          (then exit code 1)
```

A `question` waits for one line on stdin: `yes` or `no`. `cancel` stops the
task at the next block. If stdin is closed, the answer is `no`.

### The window (`windows/app/`)

| Project | Role |
|---|---|
| `BoostVoices.Core` | No WinUI: `LogStore` (the logs the user chose to save, in the `logs_folder` given by `info`; same files as `linux/src/logs.rs`), `EngineRunner` (starts the engine, reads its events, answers), `EngineEvent` (typed events), `Translator` (loads the `strings` table, `T("english", ("name", value))`), `Settings` (the engine's JSON settings, edited by field name), `FileFormats` (extension of the output file, what a format greys out) |
| `BoostVoices.Core.Tests` | Console tests of the core, also run against the real engine (`BOOST_VOICES_ENGINE`) |
| `BoostVoices` | The WinUI 3 window, built in code (no XAML pages): `MainWindow.cs` (tabs, settings, buttons, log, excerpt player through `engine\ffplay.exe`; `Arrange` and `LimitFormHeight` adapt the three columns of settings to the size of the window), `MainWindow.Dialogs.cs` (messages, file pickers, names of the tracks, advanced settings, Preferences, Help, About), `LogsWindow.cs` (the saved logs), `App.xaml.cs` (start, crash log `%TEMP%\boost-voices-app.log`) |

The window is *unpackaged* and *self-contained*: `dotnet publish` gives a
folder with the .NET and Windows App SDK runtimes, and
`PublishWinUIResources.targets` copies the resource index `BoostVoices.pri`
without which the window does not start.

### The installed folder

```
%LOCALAPPDATA%\Programs\BoostVoices51\
  BoostVoices.exe, BoostVoices.pri, .NET and Windows App SDK files
  engine\  boost-voices-engine.exe, bandit.onnx,
           onnxruntime.dll, onnxruntime_providers_shared.dll, DirectML.dll,
           ffmpeg.exe, ffprobe.exe, ffplay.exe, av*.dll, sw*.dll, licenses\
  docs\    boost-voices-manual.html (fr), .en, .de, .es
  Uninstall.exe
```

`tools/fetch-runtime.sh` fetches the runtime of `engine\` (ONNX Runtime
DirectML wheel from PyPI, BtbN ffmpeg "lgpl-shared" build, the model of the
model release), checking every SHA-256. `installer/installer.nsi` installs
the folder per user, registers *Open with* for video files, the Start menu
shortcut and the *Settings › Apps* entry.

## What must change together

| When you change… | …also change |
|---|---|
| `pipeline.rs`, `separate.rs`, `analysis.rs`, `balance.rs`, `dsp.rs`, `stft.rs`, `ffmpeg.rs`, `format.rs`, `tracks.rs`, `work.rs`, `report.rs` | the same file of the other system, in the same pull request (`tools/check-shared-code.sh`) |
| `settings.rs`, `i18n.rs` | the other system's file, keeping its own additions |
| a setting (`Settings`) | the Linux window (`ui.rs`), the Windows window (`MainWindow.cs`, advanced settings), the manuals of both systems |
| a file format (`format.rs`) | `FileFormats.cs`, the table of formats in the manuals and the README, the formats tried by the workflow |
| an event or a command of the Windows engine | `EngineEvent.cs`, `EngineRunner.cs`, the tests, this document |
| a text shown to the user | the three locale tables of the system concerned (the test `every_text_is_translated` fails otherwise) |
| the Windows runtime files | `windows/build-installer.sh` (checked files), `windows/tools/check-install.ps1` |
| the model (`tools/model/`) | `MODEL_RELEASE` in the workflow, `linux/packaging/common.sh`, `windows/tools/fetch-runtime.sh` (a new release name) |
| `VERSION` | only through `tools/set-version.sh`, with both CHANGELOGs (the release job reads their section) |
