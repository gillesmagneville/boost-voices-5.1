<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Boost voices 5.1 for Windows — Architecture

🇫🇷 [Version française](ARCHITECTURE.fr.md)

This document is the technical contract of the project: what each program
does, what they say to each other, and what must change together. The
reasons behind it are in [PROJECT_CONTEXT.md](PROJECT_CONTEXT.md).

## Overview

```
 File Explorer / Start menu
      │  BoostVoices.exe ["C:\Films\Film.mkv"]
      ▼
 BoostVoices.exe                       the window (C#, WinUI 3)
      │  starts, as often as needed:
      │    engine\boost-voices-engine.exe info | strings | probe FILM
      │    engine\boost-voices-engine.exe prepare | preview | export FILM --track N --settings FILE
      │    engine\boost-voices-engine.exe clean FILM
      │  reads its standard output (one JSON object per line),
      │  answers its questions on its standard input ("yes" / "no" / "cancel")
      ▼
 boost-voices-engine.exe               the engine (Rust)
      │  runs ffmpeg / ffprobe (next to it, in engine\)
      │  runs the model bandit.onnx with onnxruntime.dll + DirectML.dll
      ▼
 Film [voix+].mkv                      next to the film
```

Two separate programs, on purpose, as in Planche-Contact for Windows:

* **The window never processes audio.** The separation (tens of minutes)
  and the export run in the engine's own process: the window stays
  responsive, and stopping a task is stopping that process.
* **The engine is the code of the Linux version.** Its audio modules are
  the same files as in
  [boost-voices-5.1-linux](https://github.com/gillesmagneville/boost-voices-5.1-linux):
  both versions produce the same sound with the same settings.
* **Translations live in one place**: the engine's tables, which the window
  reads with the `strings` command.

## The engine (`engine/`)

| File | Role | Linux counterpart |
|---|---|---|
| `main.rs` | Commands, options, `resource_dirs()` (the engine's folder, then `lib\`), `ort_library()`, JSON replies | `src/main.rs` (window and CLI replaced by commands) |
| `events.rs` | JSON events on stdout, answers on stdin | — (GTK dialogs on Linux) |
| `pipeline.rs` | The whole processing (`Job`): extraction, separation, Centre graph, loudness, ducking, final levels, export, excerpt | `src/pipeline.rs` (identical) |
| `separate.rs` | ONNX Runtime: DirectML (Windows) or CUDA (Linux), block timing, separation loop | `src/separate.rs` (identical) |
| `stft.rs`, `dsp.rs` | STFT / iSTFT, Auto Duck, look-ahead limiter | identical |
| `ffmpeg.rs` | Finding and running ffmpeg / ffprobe | identical |
| `settings.rs` | `Settings` (every adjustable value), `%APPDATA%\boost-voices\config\settings.json` | identical, plus `settings_file()` |
| `i18n.rs`, `locales/` | Translations: English text is the key; `fr.rs`, `de.rs`, `es.rs` | identical, plus `table()`; the test also scans `app\*.cs` |

The engine is cross-compiled on Linux for `x86_64-pc-windows-gnu`, linked
statically (`.cargo/config.toml`): it needs no MinGW DLL (checked by the CI
and by `build-installer.sh`).

### Commands

| Command | Writes |
|---|---|
| `--version` | `boost-voices-engine X.Y.Z` |
| `info` | `{"event":"info", "version", "settings_file", "settings", "defaults", "channels", "codecs", "default_track_title", "model_found", "onnxruntime_found", "language"}` |
| `strings [--language L]` | `{"event":"strings", "language", "strings": {english: translation}}` |
| `probe FILM` | `{"event":"probe", "tracks":[{"index","description","usable"}], "first_usable", "duration", "duration_text", "has_video", "prepared", "default_output"}` |
| `prepare FILM --track N` | events, then `{"event":"done"}` |
| `preview FILM --track N --start S` | events, then `{"event":"preview","original","processed"}` (two WAV files) |
| `export FILM --track N [--out FILE]` | events, then `{"event":"done","output"}` |
| `clean FILM` | `{"event":"done"}` |

Every task command also takes `--settings FILE` (the window saves its
settings there first) and `--language L`. While a task runs:

```
{"event":"log","text":"21:04:12  ▶ Voice separation…"}
{"event":"progress","fraction":0.42,"message":"Voice separation: 42 %"}
{"event":"question","text":"No usable graphics card… Continue on the processor?"}
{"event":"error","message":"…"}          (then exit code 1)
```

A `question` waits for one line on stdin: `yes` or `no`. `cancel` stops the
task at the next block. If stdin is closed, the answer is `no`.

## The window (`app/`)

| Project | Role |
|---|---|
| `BoostVoices.Core` | No WinUI: `EngineRunner` (starts the engine, reads its events, answers), `EngineEvent` (typed events), `Translator` (loads the `strings` table, `T("english", ("name", value))`), `Settings` (the engine's JSON settings, edited by field name) |
| `BoostVoices.Core.Tests` | Console tests of the core, also run against the real engine (`BOOST_VOICES_ENGINE`) |
| `BoostVoices` | The WinUI 3 window, built in code (no XAML pages): `MainWindow.cs` (tabs, settings, buttons, log, excerpt player through `engine\ffplay.exe`), `MainWindow.Dialogs.cs` (messages, file pickers, advanced settings, Preferences, Help, About), `App.xaml.cs` (start, crash log `%TEMP%\boost-voices-app.log`) |

The window is *unpackaged* and *self-contained*: `dotnet publish` gives a
folder with the .NET and Windows App SDK runtimes, and
`PublishWinUIResources.targets` copies the resource index `BoostVoices.pri`
without which the window does not start.

## The installed folder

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
DirectML wheel from PyPI, BtbN ffmpeg "gpl-shared" build, the model of the
Linux release), checking every SHA-256. `installer/installer.nsi` installs
the folder per user, registers *Open with* for video files, the Start menu
shortcut and the *Settings › Apps* entry.

## What must change together

| When you change… | …also change |
|---|---|
| `pipeline.rs`, `separate.rs`, `dsp.rs`, `stft.rs`, `ffmpeg.rs`, `settings.rs` | the same file in boost-voices-5.1-linux |
| a setting (`Settings`) | the window's controls (`MainWindow.cs`, advanced settings), both manuals' tables |
| an event or a command of the engine | `EngineEvent.cs`, `EngineRunner.cs`, the tests, this document |
| a text shown to the user | the three locale tables (the test `every_text_is_translated` fails otherwise) |
| the runtime files | `build-installer.sh` (checked files), `tools/check-install.ps1` |
| `VERSION` | both CHANGELOGs (the release job reads their section) |
