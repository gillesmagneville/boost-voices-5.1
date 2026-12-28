# Boost voices 5.1 — Project Context

🇫🇷 [Version française](PROJECT_CONTEXT.fr.md)

This document is the technical reference for anyone (human or AI) taking
over this project: what the program does, how it is built and packaged on
Linux and Windows, and the decisions already made, with their reasons. How
the parts fit together, file by file, is in [ARCHITECTURE.md](ARCHITECTURE.md);
building each version is explained in [linux/README.md](linux/README.md)
and [windows/README.md](windows/README.md).

---

## 1. Purpose of the software

**Boost voices 5.1** makes dialogue easier to understand in the 5.1
soundtracks of videos and sound recordings. It takes a file (MKV, MP4…) and writes a new file
next to it, `Video [voix+].mkv`, with an extra track (first, default; 5.1
unless the user asks for stereo or 7.1) and the original video, audio tracks,
subtitles and chapters untouched. The user can choose another file format
(MP4, MOV; FLAC, WAV, M4A, OGG, MP3 for sound), which may keep less: the
program then says what is lost.
Forced subtitles in the language of the interface become the first subtitle
track (default + forced); the user chooses whether to keep the others.
The user can save the current settings as defaults (`defaults.json`, next to
`settings.json`): the program then starts with them, whatever was used last.

The processing reproduces, in a single program, a chain first built by hand
in Audacity (macros `Voix-1-export-centre`, `Voix-2-import-et-traitement`,
`Voix-3-niveaux` and the `voix-tout.sh` script):

1. the **Centre** channel is extracted and resampled to 44.1 kHz;
2. the **Bandit Plus** model (cinematic source separation: speech / music /
   effects) separates the voice; music + effects form the "ambiance";
3. the **voice** goes through the clarity EQ (strength adjustable), the
   levelling of its quiet and loud lines (`balance.rs`, off by default), a first
   loudness normalisation, a compressor, a second normalisation and a
   limiter; the ambiance is mixed back at −12 dB (adjustable);
4. the **spoken passages** are detected on the processed voice and the
   other channels (FL, FR, BL, BR) are lowered while someone speaks —
   **ducking**, same algorithm and defaults as Audacity's *Auto Duck*;
5. **every channel** goes through a peak limiter (−1 dBFS) and then gets
   its **final level** (default: −3 dB on FL/FR/BL/BR, 0 dB on Centre and
   LFE). The final levels are applied *after* every other effect — an
   explicit requirement of the user;
6. the channels are brought to the number asked for (`Mixer`) and encoded (AC3 by default, E-AC3, FLAC; bit rate of the
   processed track by default, or 640 or 448 kb/s) and
   muxed with the original streams.

Stereo and mono tracks get a **pseudo 5.1** (see §6). An excerpt
(5 to 600 s, `excerpt_seconds`) can be rendered with the current settings
and played (*Original* / *Processed*), or exported as the whole file would
be, to `<name>-voice-test-<length>` (translated: `-test-voix-` in French).
Listening to or exporting an excerpt never locks the settings: it is how
they are judged before the full processing. The separation (the slow step) is done once
per file and cached; everything after it is fast.

The program exists for **Linux** (one Rust executable with a GTK 4 window
and a command line, `.deb` and AppImage) and **Windows** (a Rust engine
driven by a C# WinUI 3 window, NSIS installer). Both run the **same audio
code** and share **one version number and one release**.

---

## 2. Repository and release

Until 1.2.x, Linux and Windows were two repositories,
boost-voices-5.1-linux and boost-voices-5.1-windows. They were merged into
this one for 1.3.0 (2026-12-21), with their git history (each under its
folder, `linux/` and `windows/`). The layout is described in
[ARCHITECTURE.md](ARCHITECTURE.md#the-repository).

- `VERSION` at the root is the version of both systems; `tools/set-version.sh`
  writes it everywhere (both Cargo packages and locks, the READMEs, the
  AppStream metadata, the CHANGELOGs) and `--check` verifies it.
- One workflow (`.github/workflows/build.yml`) builds and tests both systems
  on every pull request; the merge of a `release: X.Y.Z` pull request then
  publishes **one release** with the `.deb`, the AppImage, the Windows
  installer and the portable zip. An ordinary merge publishes nothing
  and builds nothing again (`tools/needs-full-build.sh`): it only keeps the
  caches that the next pull requests use.
- `tools/check-shared-code.sh` makes sure the audio modules are identical in
  `linux/src/` and `windows/engine/src/`.

---

## 3. The model

`tools/model/convert_model.sh` downloads the **Bandit Plus (DnR)** checkpoint
of [Music-Source-Separation-Training](https://github.com/ZFTurbo/Music-Source-Separation-Training)
(release v.1.0.3, code at commit 629c103b) and `tools/model/export_onnx.py`
exports it to ONNX:

- complex-number operations are rewritten with real tensors; STFT and iSTFT
  are moved out of the model (done in Rust);
- input `spec` (1, 1, 1025, 517, 2), output `stems` (1, 3, 1, 1025, 517, 2)
  — **fixed sizes**, then simplified with `onnxsim` (11,715 → 3,350 nodes);
- `tools/model/make_fp16.py` makes the fp16 variants (`bandit-fp16.onnx`,
  `bandit-fp16-gru32.onnx`);
- `tools/model/verify_onnx.py` compares with PyTorch (about −60 dB
  difference; −104 dB between the dynamic and static exports).

The model is published once in the `model-bandit-plus-v3` release by the CI
and downloaded by the build scripts of both systems (fingerprint checked;
while that release cannot be reached, from the same release of the former
boost-voices-5.1-linux repository).

---

## 4. Dependencies

| | Linux | Windows |
|---|---|---|
| Build | Rust 2024, `libgtk-4-dev` (GTK ≥ 4.12), `fpm`, `patchelf`/`binutils`/`curl` | Rust (pinned in `windows/rust-toolchain.toml`) for `x86_64-pc-windows-gnu` with MinGW-w64 *posix*; .NET SDK 10 and Windows App SDK on Windows; NSIS on Linux |
| ONNX Runtime | 1.23.2 with CUDA 12 (`onnxruntime-gpu` wheel), shipped | 1.24.4 with DirectML (`onnxruntime-directml` wheel), shipped |
| ffmpeg | dependency of the `.deb`; static BtbN n8.1 "lgpl" in the AppImage | BtbN 8.1 "lgpl-shared", shipped |
| Graphics card | NVIDIA, CUDA 12 + cuDNN 9 *not* shipped (≈3 GB): looked for in `BOOST_VOICES_CUDA_DIRS`, next to the program, `~/.local/share/boost-voices/cuda`, `~/.audacity-data/voix-centre/venv`, `~/.local/lib/python3.*`, `/usr/local/cuda/lib64`, `/usr/lib/x86_64-linux-gnu` | any DirectX 12 card, nothing to install but the driver |

Crates: `ort` (2.0.0-rc.15, `load-dynamic`), `realfft`, `serde`, `chrono`,
`directories`, `anyhow`; `gtk4` on Linux.

---

## 5. Coding conventions

- `cargo fmt`, no warnings; `cargo test` must pass on both systems (STFT
  round trip, limiter, translations, EQ filter length…), and the Windows
  core tests (`dotnet run --project app/BoostVoices.Core.Tests`) with the
  real engine.
- Comments explain the *why*, especially for audio choices.
- The window never does audio processing itself. On Linux it builds a `Job`
  and runs the pipeline on a thread, reading a shared `Progress`; on Windows
  it starts the engine and reads its JSON events.
- Steps are logged with `begin_step` / `end_step` ("▶ label…",
  "✔ label: h:mm:ss"); log lines carry the local date and time.
- **Translations**: the English text in the source is the key (`t("Quit")`,
  `tf("{n} spoken passages", &[("n", &n)])`, `_t.T("…")` in C#); tables in
  `locales/{fr,de,es}.rs`. Language: `--language`, else *☰ → Preferences*,
  else the system language; English when unavailable, with a warning at
  startup. The test `every_text_is_translated` checks completeness,
  placeholders and unused entries; `no_text_escapes_the_translation`
  finds texts written without `t(…)`. Formal address in every
  language (decided by the user, 2026-12-25): "vous", "Sie", "usted".
- **Documentation**: `.md` files in English (`X.md`) and French (`X.fr.md`);
  shared documents at the root, what concerns one system in its folder; the
  manual of each system in four languages. Any user-visible change goes into
  both CHANGELOGs and, when relevant, the manuals.

---

## 6. Technical decisions made

### 6.1 Both systems

| Decision | Why |
|---|---|
| Rust, no Python | Explicit request of the user: a single program, portable to Windows, without installing Python or PyTorch |
| **One repository, one version, one release** for Linux and Windows (1.3.0) | Requested by the user (2026-12-21): the audio code is shared, the two repositories had to be kept in step by hand and their version numbers had drifted apart (Linux 1.2.3, Windows 1.2.1) |
| The audio modules are the same files on both systems, checked by the CI | Same sound on both systems; a fix is made once, in one pull request |
| Interface in the style of Planche-Contact (tabs *Processing* / *Help* / *About*, ☰ menu) | Requested by the user, to match the other programs of the author. The egui interface of 0.1.0 was judged too austere |
| The language is chosen in **☰ → Preferences**, never in *About* | The user insisted: "it is not its place at all" |
| The model is exported with **fixed sizes** and simplified with `onnxsim` | With dynamic sizes, CUDA spent most of its time in thousands of small shape operations: a file took more than 3 hours on a GTX 1050 Ti, about 3× slower than the PyTorch script. Fixed sizes: 3,350 nodes instead of 11,715 |
| The model runs on its own thread, with channels of capacity 1 | The next block (STFT) is prepared while the graphics card computes; both channels are dropped on early exit to avoid a deadlock |
| **Model precision chosen by a speed test** on each graphics card (fp32, fp16, fp16 with GRU in fp32), remembered in `speed-test.txt` | fp16 is much faster on recent cards but its arithmetic is very slow on Pascal cards (GTX 10xx); only a measurement on the machine tells. Same sound (difference below −60 dB). DirectML may refuse a variant (fp16 with the GRU in fp32 on the Titan X Pascal: `0x80070057`): it is set aside. `separate.rs` asks Windows again for the text of these errors, because `ort` loses the accents ("\<decode error>") |
| **The model supplied with the program is always used**; its path is not saved in the settings | Up to 1.6, a saved path could keep pointing to an old copy without the fp16 variants, and the speed test was skipped without a word. Only the command line (`--model`) and `BOOST_VOICES_MODEL` choose another one |
| If the separation would run on the processor, ask first (dialog with reason and estimate) | Requested by the user: the CPU is about 10× slower; the CLI answers yes |
| **The clarity EQ applies to the separated voice only**, with a strength slider (50 % by default) | Applied to the whole Centre (as in the macros), it removed the bass of the ambiance as well; with the ducking of the bass-rich other channels, the result sounded "higher-pitched". Tone tests showed no pitch change |
| Every reading of the film's sound starts with `ON_TIME` (`aresample=async=1:min_comp=0.005:max_soft_comp=0.06:comp_duration=1:min_hard_comp=0.06:first_pts=0`), at the rate of the track; `extraction.ok` holds `v2` | Raw samples carry no time: a late start (1 s on a real film, 2026-12-28) or a hole was lost, and the new track came out ahead of the picture. The Centre and the other channels are read separately: they need the same filter to stay together. Work files without `v2` are checked, and separated again if they were out of step. The small corrections by speed are for tracks stretched in mkvtoolnix: inserting silence alone kept them in step, but with cuts several times a second |
| EQ = `firequalizer` with points every 1/6 octave, flat stretches reduced to their ends | `scale=loglog` did not give the intended curve; ffmpeg 8 refuses expressions of more than about a hundred entries |
| **Each block is raised to +6 dBFS (RMS) before the model** and divided by the same gain afterwards (`model_gain`, 2.3.0) | Found with synthetic voices: below about −33 dBFS the model returned no voice at all, the same sound 18 dB louder gave it whole. Probably the constant added in its normalisation layers, which outweighs a weak spectrum. Loud blocks give the same result; not higher, or fp16 would overflow |
| **Voice levelling line by line** (`balance.rs`, 2.3.0), before the compressor and on the separated voice only; share of the difference in %, at most ±10 dB; **0 % by default** | Asked by the user (2026-12-25): understand whispers and soften shouts, but keep some dynamics. A compressor follows syllables, not lines. On the voice only, or the ambiance of the Centre would rise and fall with it. Off by default, so that the sound of the files does not change without the user having judged it on an excerpt |
| Two shares, `raise_quiet` and `lower_loud`, instead of one | Feedback of the user (2026-12-27, on 2.2.1): loud voices should stay a little louder, quiet ones be higher. The compressor already takes most of the shouts away (11 dB above ordinary dialogue in the test file, 4 after it) |
| “Pumping” comes mostly from the compressor: at 3:1 and 250 ms its gain moves by about 8 dB inside a line; at 2:1 and 500 ms, 6 dB and 40 % more slowly. The release alone changes little | Measured on synthetic voices (2026-12-27) |
| The usual level of the voices is the **median** over the speech, not a mean | A mean would follow the shouts, and every ordinary line would then be raised |
| Before the whole file is separated, an excerpt takes its voice level from **24 samples of 6 s spread over the file** (`sample_film_level`, `niveau-film.json`, once per file) | Measured on itself alone, a whispered scene was brought to the level of ordinary dialogue: neither the levelling nor the real level of the scene could be judged on an excerpt |
| **Analyse and adjust** (`analysis.rs`, 2.4.0): optional, on up to 60 samples of 6 s; it suggests, the user accepts or not | Asked by the user (2026-12-27) for people who are experts neither in computers nor in acoustics. Optional because it takes time. What depends on the equipment (channels, formats) is left alone |
| Its targets are differences of level inside the file, not the user's own settings: ambiance 14 LU below the voices for three quarters of the dialogue; whole file at most 5 LU above its dialogue; quiet lines at most 6 dB below the usual level | Asked by the user: a precise “average” for neutral listening. 10 LU at least over music, plus 4 LU preferred by listeners who are not sound engineers: Torcoli et al., JAES 67-12 (2019). 5 LU: EBU R 128 s4. The 6 dB are our own choice |
| Suggested compressor 2:1 and 500 ms, ducking pause 2.5 s and rise 1 s, while the original values stay 3:1, 250 ms, 1.5 s and 0.5 s | Less pumping in the measurements above. To be reviewed with the user's listening of 2.3.0 on a real film |
| The levels after the processing are foreseen by calculation (`Forecast`), not rendered | Rendering each candidate would take minutes. Checked on real exports of synthetic files (see the pull request) |
| `aformat` on both branches before `amerge` | Without it, ffmpeg failed with "Error reinitializing filters" once the EQ was on one branch only |
| Loudness gains measured once on the whole file and cached (`sonie.txt`, key = settings) | Two full ebur128 passes; the excerpt then uses the same gains as the export |
| Final levels applied after ducking and limiter | Explicit requirement: "the level of every track at the end of the processing (after all effects, ducking, limiter, etc.) must be adjustable" |
| **One file, one set of settings**: from *Start the export* on, every setting is locked until the work files are cleaned up, and restored when the file is opened again (`work.rs`, `run.json`) | Requested by the user (2026-12-25): a file processed in several sessions must sound the same from beginning to end. Changing one level therefore means starting again, separation included: the settings are judged on an excerpt, which locks nothing. The program is not a sound editor |
| No *Prepare* button: the export separates the voices itself, and resumes a separation already begun | Decided by the user (2026-12-25) for 2.1.0: with the settings locked, separating without exporting served almost no purpose and was confusing. Work files left by an earlier *Prepare* are used by the export |
| **Clean-up offered when closing**, file by file; exported files ticked in advance, unfinished ones not | Requested by the user (2026-12-25): several GB per file were easily forgotten. Only folders made by the program are deleted |
| **☰ › *Work files…***: the same list at any time, with *Clean up all* after a confirmation; a file being processed is locked by the system (`in-use.lock`) and refused | Requested by the user (2026-12-25), old work files included. The lock also protects a file processed by another window, and disappears by itself if the program crashes. The original work folder is listed next to the chosen one |
| Work folder chosen in a dialog, never typed; path of the model shown read-only | Requested by the user (2026-12-25) |
| **Stereo and mono files: pseudo 5.1** (`upmix_graph`): fronts = original minus separated voice, rears = side + some ambiance delayed 15–30 ms, LFE = bass < 120 Hz; Centre = voice only | Asked by the user (1.1.0) for files without 5.1. Subtracting the voice keeps it from being heard twice |
| **The extension of the output file decides its format**; the settings `video_format` / `sound_format` only give the default name and remember the last choice | One truth whether the format is chosen in the list, typed or given to `--out` |
| **The file format is not locked** with the other settings; the number of channels and the audio format are | The user wants one file = one set of settings, for a consistent sound. The file format does not touch the sound processing, and the output file could already be changed |
| **Names and languages of the tracks are not locked** and are not settings: they belong to the file (`Job::tracks`, kept in `run.json`) | Asked by the user (2.2.0). They do not touch the sound: a wrong name must not cost a new separation. A separate window keeps the main one free of scrolling |
| In MP4 and MOV, the name is written twice: `title` and `handler_name` (255 bytes at most) | ffmpeg writes the first in a field that it does not read back itself, nor do the players built on it; the second is the one they show (checked with ffmpeg 6.1 and 8.1) |
| No track name in FLAC, WAV, M4A, OGG and MP3 | There, ffmpeg gives the name to the file, or drops it |
| **Channels**: 5.1 by default, as before; as in the original, stereo, 7.1 (`Channels`) | Asked by the user (2.0.0): most sound files are stereo, and many people have no home cinema |
| Our own downmix (`Mixer`), after the ducking and the final levels: Centre and rears at −3 dB on each side, no LFE, then a limiter. From a pseudo 5.1, the rears are left out | ffmpeg's automatic downmix lowers everything to avoid clipping. The simulated rears are delayed copies: summed with the fronts, they would colour the sound |
| 7.1 made from 5.1: sides and back get the rears at −3 dB each; the manual and the tooltip say it brings nothing more | Same power as in 5.1; not presented as real 7.1 |
| 7.1 written in FLAC, in AAC in a MOV file | ffmpeg's AC3 and E-AC3 encoders stop at 5.1. In a MOV file, FLAC is not allowed and 7.1 PCM is read back with the sides and the back swapped (checked) |
| The format is tried on one second of the file before the separation (`check_format`) | A picture that MP4 cannot hold (VP8…) must not be found out after hours of computing |
| **Working method as for Planche-Contact**: one branch and one pull request per change (Conventional Commits title, merged by the maintainer), a `release/X.Y.Z` pull request for each version, whose merge makes the CI **publish** the release (see `CONTRIBUTING.md`) | Requested by the user (2026-12-21); every change is reviewed before `main`. Claude never pushes to `main`, never merges and never publishes |
| **Releases published automatically** after the merge of the `release: X.Y.Z` pull request, without trying a draft first | Requested by the user (2026-12-25), instead of the draft published by hand. If a release is defective, the maintainer deletes it and reports the problem; the fix gets a new version number |
| GPL-3.0-only | Choice of the user, as for the other projects of the author |
| The log is never saved by itself: a window asks after each processing (finished, failed or stopped); after excerpts, only when their log is about to be lost | Decided by the user (2026-12-25). An excerpt is listened to many times in a row: a question each time would get in the way |
| Saved logs outside the work folder, and every setting written at the start of each task | They must outlive the clean-up; they serve to find good settings again and to look for problems |

### 6.2 Linux

| Decision | Why |
|---|---|
| GTK 4 window + command line in one executable | The window for everyday use, `--cli` for scripts; both call the same pipeline |
| Main window in three columns, wider than high; the third one moves below when it is narrow | Requested by the user (2026-12-25): every main setting visible without scrolling when the screen allows it. A new setting goes in the column it belongs to, and `windows/tools/check-layout.ps1` checks that nothing scrolls at 1920 × 1080 |
| ONNX Runtime **1.23.2** | Built for CUDA 12, with code for cards from Pascal on (compute capability 6.0, GTX 10xx): not for the GTX 900. The user's card is a GTX 1050 Ti; CUDA 13 drops Pascal. Before changing version, check the architectures held in `libonnxruntime_providers_cuda.so` |
| cuDNN **9.10** in the `pip` command of the documents | cuDNN 9.11 and later no longer hold the code for cards older than Turing: with `==9.*`, a GTX 10xx would no longer work |
| Graphics cards described by generation, without figures, keeping "tried" and "expected" apart | Only the GTX 1050 Ti (Linux, CUDA) and the Titan X Pascal (Windows, DirectML) have been measured; fp32 is kept on both; update the table of the README and the manuals when another card is tried |
| CUDA libraries looked for in Python environments; CUDA and cuDNN not shipped | Users of the former Audacity chain already have them (PyTorch venv); about 3 GB and NVIDIA licence terms; the README gives a one-time `pip` command |
| Packages: `.deb` (fpm) and AppImage (quick-sharun), scripts copied from Planche-Contact | Same build system as the user's other projects; `build-deb.sh --no-version-change --yes` in the CI |
| The version is compiled in (`BOOST_VOICES_VERSION`, else `VERSION`) | The package can carry the version being built |
| File chooser = in-process `GtkFileChooserDialog`, thumbnails made with ffmpeg (`thumbs.rs`), GTK 4.22 thumbnail workaround | The portal dialog opened the first file on Space in search; the GTK chooser never makes thumbnails; GTK 4.22 reads PNG thumbnails as SVG |

### 6.3 Windows

| Decision | Why |
|---|---|
| Rust engine + C# WinUI 3 window + NSIS installer | The structure of planche-contact-windows, requested by the user for all the author's Windows programs |
| One engine process per task, JSON lines on stdout, answers on stdin | The window stays responsive; stopping = stopping the process; the CPU-fallback question goes through stdin |
| Translations come from the engine (`strings` command) | One table for the engine and the window; the test checks the C# texts too. `EngineRunner` adds `--system-language` to every command: without it, the engine cannot know the language of Windows and answered `info` in English (fixed in 2.2.1) |
| **DirectML**, not CUDA; ONNX Runtime **1.24.4** | Works on any DirectX 12 card (NVIDIA, AMD, Intel) with only the graphics driver; the CUDA 13 limit of Linux does not concern DirectML |
| ffmpeg "lgpl" builds, on both systems | The "gpl" ones contain libdvdcss (DVD decryption), which the program must not ship; `tools/check-no-dvdcss.sh` stops the build if it comes back. Same decoders and filters for our use; when BtbN's files are missing, our copy in the release `ffmpeg-n8.1-lgpl` |
| ffmpeg "shared" build on Windows | About 200 MB for ffmpeg + ffprobe + ffplay, against about 400 MB for three static executables |
| Per-user installation (`%LOCALAPPDATA%\Programs\BoostVoices51`), no administrator rights; *Open with* for video files | Like Planche-Contact for Windows; updates and uninstalling stay simple; *Open with* needs no COM server |

---

## 7. Known limitations

- Linux: the AppImage runs ONNX Runtime with its own bundled glibc; CUDA
  libraries of the system or of a venv are loaded into it.
- Windows: tried with a file on a single card, a Titan X Pascal dedicated to
  a virtual machine; no AMD or Intel card has been tried; the installer is not signed
  (SmartScreen warns on first run).
- The separation model was trained on English cinematic audio (DnR); it
  works on other languages but has not been evaluated systematically.
- 7.1 tracks are processed when their layout is the usual one (sides + back);
  the other 7-channel or 8-channel layouts are not offered.
- MP4 and MOV do not hold subtitles made of pictures, TrueHD tracks or
  attachments; MOV does not mark forced subtitles and does not know every
  language. Some players do not show the names of the tracks of MP4 and MOV.

## 8. Roadmap

- Measure and tune the GPU speed on real videos (CUDA and DirectML).
- Try the Windows version on a real PC; screenshots of the Windows window.
- Possibly one shared Rust crate for the audio modules, used by both
  `linux/` and `windows/engine/`, instead of two identical copies.
- Choice of the graphics card when there are several.
