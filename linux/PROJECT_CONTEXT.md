# Boost voices 5.1 — Project Context

🇫🇷 [Version française](PROJECT_CONTEXT.fr.md)

This document is the technical reference for anyone (human or AI) taking
over this project: what the program does, how it is built, how it is
packaged, and the decisions already made, with their reasons. The Windows
version is a separate project,
[boost-voices-5.1-windows](https://github.com/gillesmagneville/boost-voices-5.1-windows)
(see §4.3).

---

## 1. Purpose of the software

**Boost voices 5.1** makes dialogue easier to understand in the 5.1
soundtracks of films. It takes a film (MKV, MP4…) and writes a new MKV file
next to it, `Film [voix+].mkv`, with an extra 5.1 track (first, default)
and the original video, audio tracks, subtitles and chapters untouched.

The processing reproduces, in a single program, a chain first built by hand
in Audacity (macros `Voix-1-export-centre`, `Voix-2-import-et-traitement`,
`Voix-3-niveaux` and the `voix-tout.sh` script):

1. the **Centre** channel is extracted and resampled to 44.1 kHz;
2. the **Bandit Plus** model (cinematic source separation: speech / music /
   effects) separates the voice; music + effects form the "ambiance";
3. the **voice** goes through the clarity EQ (strength adjustable), a first
   loudness normalisation, a compressor, a second normalisation and a
   limiter; the ambiance is mixed back at −12 dB (adjustable);
4. the **spoken passages** are detected on the processed voice and the
   other channels (FL, FR, BL, BR) are lowered while someone speaks —
   **ducking**, same algorithm and defaults as Audacity's *Auto Duck*;
5. **every channel** goes through a peak limiter (−1 dBFS) and then gets
   its **final level** (default: −3 dB on FL/FR/BL/BR, 0 dB on Centre and
   LFE). The final levels are applied *after* every other effect — an
   explicit requirement of the user;
6. the six channels are encoded (AC3 640 kb/s by default, E-AC3, FLAC) and
   muxed with the original streams.

Two ways to use it: the **GTK 4 window** (default) and the **command line**
(`boost-voices --cli FILM`). Both call the same pipeline.

A 30-second excerpt can be rendered with the current settings and played
(*Original* / *Processed*) before exporting. The separation (the slow step)
is done once per film and cached; everything after it is fast.

---

## 2. Architecture

### 2.1 General principle

A single Rust executable. Heavy audio work is shared between:

- **ffmpeg** (external program): demuxing, resampling, EQ (`firequalizer`),
  loudness (`ebur128`), compressor (`acompressor`), limiter (`alimiter`),
  encoding and muxing;
- **ONNX Runtime** (dynamic library loaded at run time, crate `ort` with
  `load-dynamic`): the separation model;
- **Rust code**: STFT / inverse STFT (identical to `torch.stft` /
  `torch.istft`), chunking with overlap, ducking, per-channel limiter, final
  gains and the streaming mix of the six channels.

### 2.2 Source files (`src/`)

| File | Role |
|---|---|
| `main.rs` | Entry point: language, `--cli`, `--version`, film given as argument; `resource_dirs()` (where bundled files are looked for: next to the program, `$APPDIR/share/boost-voices`, `/usr/lib/boost-voices`, `/usr/share/boost-voices`) and `ort_library()` |
| `ui.rs` | The GTK 4 window: *Processing*, *Help*, *About* tabs, ☰ menu → *Preferences* (language), advanced settings, excerpt player, log, CPU-fallback dialog |
| `pipeline.rs` | The whole processing: `Job`, extraction, separation call, Centre graph (`centre_graph`, `eq_filter`), loudness measurement (cached in `sonie.txt`), ducking, final mix, export, excerpt |
| `separate.rs` | ONNX Runtime: CUDA libraries preloading, opening the model on GPU or CPU (`Device` with the reason), timing of one block, the separation loop (model on its own thread, next block prepared meanwhile) |
| `stft.rs` | STFT / iSTFT (n_fft 2048, hop 512, Hann, normalised, centred) |
| `dsp.rs` | Auto Duck and the look-ahead peak limiter |
| `ffmpeg.rs` | Finding ffmpeg/ffprobe/ffplay (bundled first, then `PATH`), probing the film, running ffmpeg with progress |
| `settings.rs` | `Settings` (every adjustable value), saved as JSON in `~/.config/boost-voices/settings.json` |
| `i18n.rs`, `locales/` | Translations (see §5.2) |

### 2.3 The model

`tools/convert_model.sh` downloads the **Bandit Plus (DnR)** checkpoint of
[Music-Source-Separation-Training](https://github.com/ZFTurbo/Music-Source-Separation-Training)
(release v.1.0.3, code at commit 629c103b) and `tools/export_onnx.py`
exports it to ONNX:

- complex-number operations are rewritten with real tensors; STFT and iSTFT
  are moved out of the model (done in Rust);
- input `spec` (1, 1, 1025, 517, 2), output `stems` (1, 3, 1, 1025, 517, 2)
  — **fixed sizes**, then simplified with `onnxsim` (11,715 → 3,350 nodes);
- `tools/verify_onnx.py` compares with PyTorch (about −60 dB difference;
  −104 dB between the dynamic and static exports).

The model is published once in the `model-bandit-plus-v3` release by the CI
and downloaded by the build scripts (fingerprint checked).

---

## 3. Directory layout

```
src/                  the program (see §2.2)
src/locales/          fr.rs, de.rs, es.rs (English is the key)
docs/                 boost-voices-manual.html (fr), .en/.de/.es.html
assets/icons/hicolor/ the icon (SVG + PNG 16…512), shared with Windows
packaging/            common.sh (model, ONNX Runtime, cargo build), boost-voices.desktop
debian/               postinst, postrm, copyright
metainfo/             AppStream metadata
screenshots/          screenshots of the README
tools/                model conversion and checks, set-version.sh, release-notes.sh, draft-release.sh
build-deb.sh          Debian package (fpm)
build-appimage.sh     AppImage (quick-sharun, ffmpeg included), --test
.github/workflows/    build.yml: model, tests, .deb, AppImage, draft release of each new VERSION
VERSION               the version (read at compile time, see build.rs)
```

---

## 4. Dependencies

### 4.1 Build

Rust (edition 2024), `libgtk-4-dev` (GTK ≥ 4.12), `fpm` for the `.deb`,
`patchelf`/`binutils`/`curl` for the AppImage. Crates: `gtk4`, `ort`
(2.0.0-rc.15, `load-dynamic`), `realfft`, `serde`, `chrono`, `directories`,
`anyhow`.

### 4.2 Run time (Linux)

- **ffmpeg / ffprobe / ffplay**: a dependency of the `.deb`; bundled in the
  AppImage (static build n8.1 of BtbN).
- **ONNX Runtime 1.23.2** with the CUDA provider (official `onnxruntime-gpu`
  wheel from PyPI), shipped in both packages, in `/usr/lib/boost-voices/`
  or `$APPDIR/share/boost-voices/lib/`.
- **CUDA 12 + cuDNN 9** for the graphics card — *not* shipped (≈3 GB, NVIDIA
  licence): looked for in `BOOST_VOICES_CUDA_DIRS`, next to the program,
  `~/.local/share/boost-voices/cuda` (the venv suggested by the README),
  `~/.audacity-data/voix-centre/venv`, `~/.local/lib/python3.*`,
  `/usr/local/cuda/lib64`, `/usr/lib/x86_64-linux-gnu`.

### 4.3 The Windows version (separate project)

[boost-voices-5.1-windows](https://github.com/gillesmagneville/boost-voices-5.1-windows):
the same pipeline as an engine in Rust (JSON events on stdout), a C# WinUI 3
window, ONNX Runtime with **DirectML** (any DirectX 12 graphics card), ffmpeg
bundled, an NSIS installer — the same structure as planche-contact-windows.
The audio processing must stay identical in both projects: a change to
`pipeline.rs`, `dsp.rs`, `stft.rs` or `separate.rs` must be carried over.

---

## 5. Coding conventions

### 5.1 General

- `cargo fmt`, no warnings; `cargo test` must pass (STFT round trip, limiter,
  translations, EQ filter length…).
- Comments explain the *why*, especially for audio choices.
- The window never does audio processing itself: it builds a `Job` and runs
  the pipeline on a thread, reading a shared `Progress` (fraction, message,
  log lines, question for a dialog).
- Steps are logged with `begin_step` / `end_step` ("▶ label…",
  "✔ label: h:mm:ss"); log lines carry the local time.

### 5.2 Translations

- The **English text in the source is the key**: `t("Prepare")`,
  `tf("{n} spoken passages", &[("n", &n)])` with named placeholders.
- `src/locales/{fr,de,es}.rs`: `pub const STRINGS: &[(&str, &str)]`.
- Language: `--language`, else *☰ → Preferences* (saved in the settings),
  else the system language (`LANGUAGE`, `LC_ALL`, `LC_MESSAGES`, `LANG`);
  English when unavailable, with a warning dialog at startup.
- The test `every_text_is_translated` scans the sources for `t(`/`tf(`
  literals and checks every language (completeness, placeholders, unused
  entries).
- French says "tu" (like Planche-Contact), German "Sie", Spanish "usted".

### 5.3 Documentation

The `.md` files exist in English (`X.md`) and French (`X.fr.md`); the manual
in four languages. Any user-visible change goes into both CHANGELOGs and,
when relevant, into the four manuals.

---

## 6. Technical decisions made

| Decision | Why |
|---|---|
| Rust, no Python | Explicit request of the user: a single program, portable to Windows, without installing Python or PyTorch |
| GTK 4 interface in the style of Planche-Contact (tabs *Processing* / *Help* / *About*, ☰ menu) | Requested by the user, to match the other programs of the author. The egui interface of 0.1.0 was judged too austere |
| The language is chosen in **☰ → Preferences**, never in *About* | The user insisted: "it is not its place at all" |
| The model is exported with **fixed sizes** and simplified with `onnxsim` | With dynamic sizes, CUDA spent most of its time in thousands of small shape operations: a film took more than 3 hours on a GTX 1050 Ti, about 3× slower than the PyTorch script. Fixed sizes: 3,350 nodes instead of 11,715 |
| The model runs on its own thread, with channels of capacity 1 | The next block (STFT) is prepared while the graphics card computes; both channels are dropped on early exit to avoid a deadlock |
| ONNX Runtime **1.23.2** on Linux | 1.24 and later need CUDA 13, which drops Pascal cards (GTX 10xx) — the user's card is a GTX 1050 Ti |
| CUDA libraries looked for in Python environments | Users of the former Audacity chain already have them (PyTorch venv); avoids a system-wide CUDA install |
| If the separation would run on the processor, ask first (dialog with reason and estimate) | Requested by the user: the CPU is about 10× slower; the CLI answers yes |
| **The clarity EQ applies to the separated voice only**, with a strength slider (50 % by default) | Applied to the whole Centre (as in the macros), it removed the bass of the ambiance as well; with the ducking of the bass-rich other channels, the result sounded "higher-pitched". Tone tests showed no pitch change |
| EQ = `firequalizer` with points every 1/6 octave, flat stretches reduced to their ends | `scale=loglog` did not give the intended curve; ffmpeg 8 refuses expressions of more than about a hundred entries (1/12 octave failed with "Cannot allocate memory") |
| `aformat` on both branches before `amerge` | Without it, ffmpeg failed with "Error reinitializing filters" once the EQ was on one branch only |
| Loudness gains measured once on the whole film and cached (`sonie.txt`, key = settings) | Two full ebur128 passes; the excerpt then uses the same gains as the export |
| Final levels applied after ducking and limiter | Explicit requirement: "the level of every track at the end of the processing (after all effects, ducking, limiter, etc.) must be adjustable" |
| **Model precision chosen by a speed test** on each graphics card (fp32, fp16, fp16 with GRU in fp32), remembered in `speed-test.txt` | fp16 is much faster on recent cards but its arithmetic is very slow on Pascal cards (GTX 10xx); only a measurement on the machine tells. Same sound (difference below −60 dB) |
| **Stereo and mono films: pseudo 5.1** built in the decoder of the mixer (`upmix_graph`): fronts = original minus separated voice, rears = side + some ambiance delayed 15–30 ms, LFE = bass < 120 Hz; Centre = voice only | Asked by Gilles (1.1.0) for films without 5.1. Subtracting the voice keeps it from being heard twice; the ambiance is not added to the Centre since the fronts already carry it |
| Packages: `.deb` (fpm) and AppImage (quick-sharun), scripts copied from Planche-Contact | Same build system as the user's other projects; `build-deb.sh` asks major/minor/patch/no-version-change and writes `VERSION` only after a successful build (`--yes` for the CI) |
| The version is compiled in (`BOOST_VOICES_VERSION`, else `VERSION`) | The package can carry the new version before `VERSION` is updated |
| CUDA and cuDNN are not shipped | About 3 GB and NVIDIA licence terms; the README gives a one-time `pip` command |
| **Working method as for Planche-Contact**: one branch and one pull request per change (Conventional Commits title, merged by the maintainer), a `release/X.Y.Z` pull request for each version, `tools/set-version.sh` sets the version everywhere, the CI prepares a **draft** release that the maintainer publishes (see `CONTRIBUTING.md`) | Requested by the user (2026-12-21), to work the same way on all the author's projects; every change is reviewed before `main`, and nothing is published before the maintainer has tried it. Claude never pushes to `main`, never merges and never publishes |
| GPL-3.0-only | Choice of the user, as for the other projects of the author |

---

## 7. Known limitations

- Speed on the user's GTX 1050 Ti not yet measured after the fixed-size
  export (expected well under the former 3 hours).
- The AppImage runs ONNX Runtime with its own bundled glibc; CUDA libraries
  of the system or of a venv are loaded into it. Tested on Ubuntu 24.04
  only.
- The separation model was trained on English cinematic audio (DnR); it
  works on other languages but has not been evaluated systematically.
- Only 5.1 tracks are processed (not 7.1, not stereo).

## 8. Roadmap

- Measure and tune the GPU speed on real films.
- 7.1 tracks.
- A dialogue-only stereo downmix option.
