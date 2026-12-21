# Boost voices 5.1 for Windows — Project Context

🇫🇷 [Version française](PROJECT_CONTEXT.fr.md)

This document is the technical reference for anyone (human or AI) taking
over this project: what the program does, how it is built and packaged,
and the decisions already made, with their reasons. How the parts talk to
each other is described in [ARCHITECTURE.md](ARCHITECTURE.md). The Linux
version is a separate project,
[boost-voices-5.1-linux](https://github.com/gillesmagneville/boost-voices-5.1-linux),
whose [project context](https://github.com/gillesmagneville/boost-voices-5.1-linux/blob/main/PROJECT_CONTEXT.md)
details the audio processing.

---

## 1. Purpose of the software

**Boost voices 5.1** makes dialogue easier to understand in the 5.1
soundtracks of films. It takes a film (MKV, MP4…) and writes a new MKV file
next to it, `Film [voix+].mkv`, with an extra 5.1 track (first, default)
and the original video, audio tracks, subtitles and chapters untouched.

The processing reproduces, in a single program, a chain first built by hand
in Audacity (macros `Voix-1`, `Voix-2`, `Voix-3` and the `voix-tout.sh`
script):

1. the **Centre** channel is extracted and resampled to 44.1 kHz;
2. the **Bandit Plus** model separates the voice from music + effects (the
   "ambiance");
3. the **voice** goes through the clarity EQ (adjustable strength), loudness
   normalisation, a compressor and a limiter; the ambiance is mixed back at
   −12 dB (adjustable);
4. the other channels are lowered while someone speaks (**ducking**, the
   algorithm of Audacity's *Auto Duck*);
5. **every channel** goes through a peak limiter and then gets its **final
   level**, applied *after* every other effect (an explicit requirement);
6. the six channels are encoded (AC3 640 kb/s, E-AC3 or FLAC) and muxed with
   the original streams.

The separation (the slow step) is done once per film and cached; a
30-second excerpt can be rendered and compared before exporting.

---

## 2. Directory layout

```
engine/               the engine (Rust): audio modules shared with Linux, commands, JSON events
engine/src/locales/   fr.rs, de.rs, es.rs (English is the key), used by the window too
app/BoostVoices/      the window (C#, WinUI 3, built in code)
app/BoostVoices.Core/ engine runner, events, translations, settings (no WinUI)
app/BoostVoices.Core.Tests/  console tests of the core, with the real engine
installer/            installer.nsi (NSIS, four languages)
docs/                 boost-voices-manual.html (fr), .en/.de/.es.html
assets/icons/         the icon (SVG + PNG), the same as on Linux
tools/                fetch-runtime.sh, check-install.ps1, set-version.sh, release-notes.sh, draft-release.sh, model/ (conversion)
build-installer.sh    gathers the program and builds the installer (on Linux)
.github/workflows/    build.yml: model, engine, window, installer, install check, draft release
VERSION               the version (engine, window, installer, release)
```

---

## 3. Dependencies

### 3.1 Build

- Rust (pinned in `rust-toolchain.toml`) with the `x86_64-pc-windows-gnu`
  target and the MinGW-w64 *posix* compilers; static linking.
- .NET SDK 10 (`global.json`) and the Windows App SDK 2.5.1, on Windows.
- NSIS (`makensis`), on Linux.

### 3.2 Shipped with the program (`engine\`)

| Component | Source | Licence |
|---|---|---|
| ONNX Runtime 1.24.4 + DirectML | `onnxruntime-directml` wheel from PyPI (SHA-256 of PyPI) | MIT |
| ffmpeg, ffprobe, ffplay 8.1 + DLLs | BtbN `ffmpeg-n8.1-latest-win64-gpl-shared-8.1.zip` (their `checksums.sha256`) | GPL |
| `bandit.onnx`, `bandit-fp16*.onnx` | release `model-bandit-plus-v3` of boost-voices-5.1-linux, else converted by the CI (`tools/model/`) | MIT |

---

## 4. Coding conventions

- `cargo fmt`, no warnings; `cargo test` must pass (STFT round trip,
  limiter, translations of the engine *and* of the window, EQ filter
  length…). The core tests (`dotnet run --project app/BoostVoices.Core.Tests`)
  must pass with the real engine.
- The window does no audio processing and holds no translation table: it
  asks the engine.
- Translations: the English text is the key (`t("…")`, `tf("… {n}", …)` in
  Rust, `_t.T("…", ("n", value))` in C#). French says "tu" (like
  Planche-Contact), German "Sie", Spanish "usted".
- Documentation: `.md` files in English (`X.md`) and French (`X.fr.md`); the
  manual in four languages. Any user-visible change goes into both
  CHANGELOGs and, when relevant, the four manuals.

---

## 5. Technical decisions made

| Decision | Why |
|---|---|
| Rust engine + C# WinUI 3 window + NSIS installer, built by GitHub Actions | The structure of planche-contact-windows, requested by the user for all the author's Windows programs |
| The engine reuses the Linux audio modules unchanged | Same sound on both systems; one place to fix the processing |
| One process per task, JSON lines on stdout, answers on stdin | The window stays responsive; stopping = stopping the process; the CPU-fallback question (requested by the user) goes through stdin |
| Translations come from the engine (`strings` command) | One table for the engine and the window; the test checks the C# texts too |
| The language is chosen in **☰ → Preferences**, never in *About* | The user insisted: "it is not its place at all" |
| **DirectML** on Windows, not CUDA | Works on any DirectX 12 card (NVIDIA, AMD, Intel) with only the graphics driver: no 3 GB CUDA/cuDNN download, no NVIDIA licence issue. The user's GTX 1050 Ti supports DirectX 12 |
| ONNX Runtime **1.24.4** on Windows (1.23.2 on Linux) | The CUDA 13 limit that pins Linux to 1.23 does not concern DirectML |
| ffmpeg "gpl-shared" build | About 200 MB for ffmpeg + ffprobe + ffplay, against about 400 MB for three static executables |
| Per-user installation (`%LOCALAPPDATA%\Programs\BoostVoices51`), no administrator rights | Like Planche-Contact for Windows; updates and uninstalling stay simple |
| *Open with* for video files instead of a context-menu handler | A film is processed one at a time; *Open with* needs no COM server |
| The CI prepares a **draft** release from `VERSION` on main (or from a pushed tag); the maintainer publishes it | Publishing creates the tag on the commit that was built and fully tested; nothing is public before the maintainer has tried it |
| **Working method as for Planche-Contact**: one branch and one pull request per change (Conventional Commits title, merged by the maintainer), a `release/X.Y.Z` pull request for each version, `tools/set-version.sh` sets the version everywhere, the CI prepares a **draft** release that the maintainer publishes (see `CONTRIBUTING.md`) | Requested by the user (2026-12-21), to work the same way on all the author's projects; every change is reviewed before `main`, and nothing is published before the maintainer has tried it. Claude never pushes to `main`, never merges and never publishes |
| The model is downloaded from the Linux release, else converted by the CI | The same model file on both systems; the CI still works while the Linux repository is private |
| GPL-3.0-only | Choice of the user, as for the other projects of the author |

---

## 6. Known limitations

- The window has only been built and started by the CI (Windows Server 2025,
  no graphics card): not yet tried on a real PC with a film.
- DirectML speed on the user's GTX 1050 Ti not yet measured.
- The installer is not signed: SmartScreen warns on first run.
- Only 5.1 tracks are processed (not 7.1, not stereo).

## 7. Roadmap

- Try the release on a real Windows PC; measure DirectML speed.
- Screenshots of the window in the README.
- Choice of the graphics card when there are several.
- 7.1 tracks.
