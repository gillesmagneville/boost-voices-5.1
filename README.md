<p align="center">
  <img src="assets/icons/hicolor/256x256/apps/boost-voices.png" alt="Boost voices 5.1" width="160">
</p>

<h1 align="center">Boost voices 5.1</h1>

<p align="center">
🇫🇷 <a href="README.fr.md">Version française</a>
</p>

<p align="center">
<strong>Clearer dialogue in 5.1 soundtracks — for Linux and Windows</strong>
</p>

<p align="center">

![GitHub release](https://img.shields.io/github/v/release/gillesmagneville/boost-voices-5.1)
![GitHub issues](https://img.shields.io/github/issues/gillesmagneville/boost-voices-5.1)
![License](https://img.shields.io/badge/License-GPLv3-blue.svg)
![Linux](https://img.shields.io/badge/Linux-Debian%20%7C%20Ubuntu%20%7C%20AppImage-orange)
![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6)
![Rust](https://img.shields.io/badge/Rust-2024-B7410E)

</p>

Voices drowned in music and effects, a TV volume that goes up for every line and down for every explosion: Boost voices 5.1 adds to your file a **new 5.1 soundtrack where dialogue is easy to follow**, without touching the picture or the original tracks. No home cinema? The new track can also be in **stereo**.

No 5.1 track? From a **stereo or mono** track (old videos), it builds a **pseudo 5.1** track: the separated voice in the Centre, the rest of the sound in front, a little ambiance at the rear.

**Made with accessibility in mind.** Boost voices 5.1 is developed to make works easier to access for people with a hearing impairment (hard of hearing). It adds a new soundtrack and changes nothing else in the work: your original file is never modified and, in the new file, the picture and the original soundtracks are carried over as they are.

<p align="center">
  <img src="linux/screenshots/main-window.png" alt="Main window" width="760">
</p>

## Contents

- [Download](#download)
- [Why use it?](#why-use-it)
- [What it does](#what-it-does)
- [What makes it different?](#what-makes-it-different)
- [Features](#features)
- [Using it](#using-it)
- [Local processing and privacy](#local-processing-and-privacy)
- [Legal use and redistribution](#legal-use-and-redistribution)
- [Repository layout](#repository-layout)
- [Documentation](#documentation)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [License](#license)

---

## Download

**Latest release: [v2.3.1](https://github.com/gillesmagneville/boost-voices-5.1/releases/tag/v2.3.1)** — one release for Linux and Windows.

**Debian / Ubuntu — 64-bit**

[Download `boost-voices_2.3.1_amd64.deb`](https://github.com/gillesmagneville/boost-voices-5.1/releases/download/v2.3.1/boost-voices_2.3.1_amd64.deb)

```bash
sudo apt install ./boost-voices_2.3.1_amd64.deb
```

**Any Linux distribution — AppImage**

[Download `Boost-voices-2.3.1-x86_64.AppImage`](https://github.com/gillesmagneville/boost-voices-5.1/releases/download/v2.3.1/Boost-voices-2.3.1-x86_64.AppImage) (ffmpeg included), then `chmod +x` it and run it.

**Windows 10 (version 1809 or later) and Windows 11 — 64-bit**

[Download `boost-voices-2.3.1-setup.exe`](https://github.com/gillesmagneville/boost-voices-5.1/releases/download/v2.3.1/boost-voices-2.3.1-setup.exe) and run it: no administrator rights are needed, and everything is included (ffmpeg, ONNX Runtime with DirectML, the separation model). Prefer not to install anything? Take the **portable version**, `boost-voices-X.Y.Z-windows-portable.zip`: unzip it anywhere and run `BoostVoices.exe`.

The program then appears in the applications menu (Start menu on Windows) as *Boost voices 5.1*, and in the *Open with* menu of video files. Each file has its `.sha256` fingerprint on the release page. Details for each system: [Linux](linux/README.md) · [Windows](windows/README.md).

---

## Why use it?

Most cinema works are mixed for theatres: the dialogue sits alone in the **Centre** channel, while music and effects fill the five others, loud and wide. At home, on a TV, a soundbar or modest speakers, at a reasonable volume, the result is well known: **you turn the sound up to understand a line, then down again at the next explosion**, and subtitles end up switched on even in your own language.

The usual remedies do not really solve it:

- the **"night mode" or "dialogue enhancement"** of a TV or an amplifier compresses or equalises the whole sound: the voice comes out a little, but so do the music and the effects that cover it;
- **raising the Centre channel** in a player also raises everything mixed into it with the voice — music, effects, crowd;
- doing it **by hand in Audacity**, channel by channel, works but takes an evening per file.

Boost voices 5.1 does what a sound engineer would: it **separates the voice from everything else** with an AI model trained on cinema soundtracks, makes it clear and steady, lowers the other channels **only while someone speaks**, and writes the result as a new track of the file. The original sound is kept: you choose the track in your player, file by file.

A typical workflow:

```text
Video.mkv (7.1, 5.1, stereo or mono soundtrack)
        │
        ▼
  Boost voices 5.1
        │
        ├──► Listen to an excerpt: Original / Processed, adjust, listen again
        │
        └──► Start the export: the AI separates the voice, then Video [voices+].mkv is written
                   │
                   ├── new track, clear dialogue (first, default): 5.1, stereo or 7.1
                   └── video, original tracks, subtitles, chapters: untouched
```

## What it does

1. **The Centre channel is cleaned by AI.** The [Bandit Plus](https://github.com/ZFTurbo/Music-Source-Separation-Training) model separates speech from music and effects; the ambiance is put back at a lower level (−12 dB by default).
2. **The voice is processed**: clarity EQ (low cut, 2–6 kHz presence, adjustable strength), levelling of the quiet and loud lines (optional), loudness normalisation, compressor, limiter.
3. **Front and rear channels are lowered while someone speaks** (ducking, −12 dB by default, same algorithm as Audacity's *Auto Duck*).
4. **Every channel gets a peak limiter and an adjustable final level**, applied after all the effects (by default −3 dB on fronts and rears, 0 dB on Centre and LFE).

The video, subtitles, chapters and original audio tracks are copied untouched into a new file, `Video [voix+].mkv`, next to the original (or in [another format](#formats-and-channels)). The new track comes first, so players choose it by default. If the file has forced subtitles in your language, they are shown by default too, and you choose whether to keep the others.

The audio processing is the same code on Linux and Windows: the same settings give the same sound.

## What makes it different?

- **The voice is separated, not just boosted**: music and effects are taken out of the Centre before the voice is processed, so raising the voice does not raise what covers it.
- **Ducking only while someone speaks**: the other channels are lowered during dialogue and come back between lines; action scenes keep their power.
- **Every level is yours**: the final level of each of the six channels is applied after all the effects, and an excerpt, of the length you choose, lets you compare before exporting the whole file.
- **Nothing is lost**: a new track is added; the picture, the original tracks, subtitles and chapters are copied untouched.
- **Old videos too**: stereo or mono tracks become a pseudo 5.1 with the voice in the Centre, or stay in stereo.
- **Runs on your computer**: no account, no upload, no subscription; the graphics card is used when there is one.
- **Free software** (GPL v3), for **Linux and Windows**, in four languages.

| | Boost voices 5.1 | TV / amplifier "dialogue" mode | Centre channel raised in a player | Manual Audacity chain |
|:--|:--:|:--:|:--:|:--:|
| Voice separated from music and effects | ✅ | ❌ | ❌ | ✅ |
| Other channels lowered only during dialogue | ✅ | ❌ | ❌ | ✅ |
| Level of every channel adjustable | ✅ | ❌ | ⚠️ | ✅ |
| Result saved in the file, plays on any device | ✅ | ❌ | ❌ | ✅ |
| Original tracks kept | ✅ | ✅ | ✅ | ⚠️ |
| Stereo / mono files | ✅ | ✅ | ❌ | ⚠️ |
| Time per file | depends on the graphics card, unattended | none | none | an evening |

## Features

- **No need to be an expert**: *Analyse and adjust* measures the voices and the ambiance of your file (mono, stereo, 5.1 or 7.1) and suggests the settings to start from.
- **Everything is adjustable** in the window, and an **excerpt of the length you choose** can be compared (*Original* / *Processed*), or exported to try it on your television, before processing the whole file.
- **AC3** (plays everywhere), **E-AC3** or **FLAC** output, at the bit rate of the original track by default, or at 640 or 448 kb/s.
- **File format of your choice**: MKV, MP4 or MOV for a video; MKA, FLAC, WAV, M4A, OGG or MP3 for sound without picture.
- **Names and languages of the tracks** can be changed in the output file: picture, sound, subtitles, with a warning when the chosen format does not keep them well.
- **Stereo, 5.1 or 7.1**: for a television or headphones as for a home cinema. See [Formats and channels](#formats-and-channels).
- **Graphics card**: on Linux, NVIDIA cards with CUDA 12 (GTX 10xx and later; not the GTX 900 or earlier); on Windows, any DirectX 12 card (NVIDIA, AMD, Intel) through DirectML, with nothing to install but the driver. Without one, the program warns, gives an estimate of the duration and offers to continue on the processor. See [Which graphics card?](#which-graphics-card)
- **The separation is done once per file** and resumes where it stopped if interrupted; one file keeps one set of settings, judged beforehand on an excerpt and locked until *Clean up*.
- **Clear log**: date and time of each line, duration of each step, every setting used, copy button. After each processing, the program offers to save it; the saved logs can be read again and deleted.
- **Four languages**: English, French, German and Spanish (*☰ → Preferences*).
- **Full manual** in the four languages (*Help* tab).
- **Command line** on Linux, for scripts: `boost-voices --cli FILE`.
- No Python, no Audacity: Rust for the processing, a native window on each system (GTK 4 on Linux, WinUI 3 on Windows).

## Formats and channels

| File | What is kept |
|:--|:--|
| **MKV** (default for a video) | everything: picture, audio tracks, subtitles, chapters, attachments |
| **MP4**, **MOV** | the picture, chapters, text subtitles and the most common audio tracks; not the subtitles made of pictures (Blu-ray, DVD), nor TrueHD tracks, nor attachments |
| **MKA** (default for sound) | every audio track |
| **FLAC**, **WAV**, **M4A**, **OGG**, **MP3** | the new track alone (MP3: stereo at most) |

The window says what the chosen format does not keep of your file. MKV and MKA keep every track name; in MP4 and MOV, some players do not show them; the formats of the last line have none.

| Channels | |
|:--|:--|
| **5.1** (default) | for a home cinema; from a stereo or mono track, it is a pseudo 5.1 |
| **Stereo** | for a television, a computer, headphones, music; the voices stay as loud as in 5.1 |
| **7.1** | for a file already in 7.1. **From a track with fewer channels, it is made up**: the sides and the back share the rear of the 5.1, and nothing more is heard |
| **As in the original** | as many as the processed track |

## Which graphics card?

A graphics card is not required, but voice separation is much faster with one. **At the minimum: an NVIDIA GTX 10xx on Linux, a DirectX 12 card on Windows.** 4 GB of graphics memory is enough; nothing has been tried with less.

| Graphics card | Linux | Windows | Expected gain over the processor |
|:--|:--|:--|:--|
| **NVIDIA GTX 900, GTX Titan X (Maxwell, 2015) and older** | ❌ runs on the processor | expected, from the GTX 600 on | on Windows: uncertain, modest at best |
| **NVIDIA GTX 10xx, Titan X Pascal** | ✅ tried (GTX 1050 Ti, 4 GB) | ✅ tried (Titan X Pascal, 12 GB) | already clear, but it varies a lot with the model: a Titan X Pascal is much faster than a GTX 1050 Ti |
| **NVIDIA GTX 16xx** | expected | expected | a little better than GTX 10xx cards of the same class: these cards compute fast in fp16 |
| **NVIDIA RTX 20xx** | expected | expected | clearly better than the GTX 10xx: fast fp16 and computing units made for AI |
| **NVIDIA RTX 30xx and 40xx** | expected | expected | large, growing with each generation |
| **NVIDIA RTX 50xx** | expected; slower first start | expected | the largest, within the same class |
| **AMD Radeon and Intel Arc** | ❌ runs on the processor | expected | on Windows: depends on the model; the most recent ones are best placed |
| **Graphics built into the processor** | ❌ runs on the processor | possible | on Windows: small, sometimes none |

**Tried**: the program has run on this card. **Expected**: the components used (ONNX Runtime, CUDA, DirectML) accept these cards according to their documentation or contents, but the program has not been tried on them yet; the gain given is deduced from their architecture, not measured. It depends on the model as much as on the generation: an older high-end card can beat a recent entry-level one. Is your card not "tried"? [Tell us how it behaves](CONTRIBUTING.md), with the log: it shows the computation time per block.

The model comes in two precisions, fp32 and fp16, which sound the same. Recent cards are often much faster in fp16, GTX 10xx cards are not: a speed test picks the best one for your card at the first separation.

## Using it

1. **Choose the file to process** (video or sound recording), then the soundtrack to process (7.1, 5.1, stereo or mono), the format of the new file and its number of channels.
2. **Analyse and adjust** (optional): the program finds the dialogue in samples of the file and suggests the settings that suit it, with an explanation. You accept them or keep yours, and can change them afterwards.
3. **Listen to the excerpt** at the chosen place, compare *Original* and *Processed*, adjust, listen again. **Export the excerpt** writes it to a file, `<name>-voice-test-<length>`.
4. **Start the export**: the AI first separates the voices, the longest step; how long depends mostly on the [graphics card](#which-graphics-card). The new file is then created next to the original. The settings are locked from the start, so that the whole file gets the same ones. A stopped export resumes the separation where it was.

The working files (about 5 GB for a 2-hour video) stay until you click *Clean up*, which also unlocks the settings, or accept the clean-up offered when closing. ☰ › *Work files…* deletes all of them at any time, old ones included. Everything is explained in the manual ([Linux](linux/docs/boost-voices-manual.en.html), [Windows](windows/docs/boost-voices-manual.en.html)).

## Local processing and privacy

All the processing happens on your computer, including the voice separation by the AI: the model comes with the program. **No audio data is sent to a server**, and neither are the picture or the names of your files. There is no account and no subscription and, once the program is installed, the processing works without an Internet connection. The working files stay on your disk until you click *Clean up*.

## Legal use and redistribution

- **Your rights to the files.** You must hold the necessary rights to the files you process, and comply with the law of your country. You are responsible for how you use the program.
- **No circumvention of protection.** Boost voices 5.1 provides no means of obtaining works, or of circumventing protection or access-control measures (DRM, encryption of discs or of video services). It only processes files that you can already play.
- **No right to distribute.** Exporting a new track gives you no right to distribute, share or make available the transformed file. The rights to the work remain with their holders, and the accessibility purpose of the program does not replace their permission where it is required.

These points are about the files you process. They add no restriction to the license of the program itself (see [License](#license)).

## Repository layout

| Folder | Content |
|---|---|
| [`linux/`](linux/README.md) | The Linux program (Rust + GTK 4), its `.deb` and AppImage packaging, its manual |
| [`windows/`](windows/README.md) | The Windows program: Rust engine, C# WinUI 3 window, NSIS installer, its manual |
| `assets/` | The icon, shared by both |
| `tools/` | Version and release scripts, model conversion (`tools/model/`), check of the shared audio code |
| `.github/workflows/` | One workflow: tests and packages for both systems, then one release when a release pull request is merged |

How to build each version is explained in [linux/README.md](linux/README.md) and [windows/README.md](windows/README.md); how the parts fit together, in [ARCHITECTURE.md](ARCHITECTURE.md).

## Documentation

- User manual — Linux: [English](linux/docs/boost-voices-manual.en.html), [French](linux/docs/boost-voices-manual.html), [German](linux/docs/boost-voices-manual.de.html), [Spanish](linux/docs/boost-voices-manual.es.html) · Windows: [English](windows/docs/boost-voices-manual.en.html), [French](windows/docs/boost-voices-manual.html), [German](windows/docs/boost-voices-manual.de.html), [Spanish](windows/docs/boost-voices-manual.es.html)
- [Changelog](CHANGELOG.md)
- [Architecture](ARCHITECTURE.md) · [Project context](PROJECT_CONTEXT.md)
- [Contributing](CONTRIBUTING.md) · [Code of conduct](CODE_OF_CONDUCT.md) · [Security policy](SECURITY.md)

## Roadmap

- Measure and tune the speed on graphics cards with real videos (CUDA on Linux, DirectML on Windows).
- Screenshots of the Windows window.
- Choice of the graphics card when there are several.

The [CHANGELOG](CHANGELOG.md) lists what each version brought.

## Contributing

Contributions are welcome: bug reports, listening reports on real videos, translations, documentation and code. Please read **[CONTRIBUTING.md](CONTRIBUTING.md)** before opening an Issue or a Pull Request. By taking part in this project, you agree to follow its [Code of Conduct](CODE_OF_CONDUCT.md). To report a security problem, please do not open a public Issue: follow the [Security Policy](SECURITY.md).

## License

Boost voices 5.1 is free software, distributed under the **GNU General Public License version 3** (GPL-3.0-only): see [LICENSE](LICENSE).

The code of conduct is the Contributor Covenant 3.0 (CC BY-SA 4.0). The separation model and ONNX Runtime are under the MIT license; the ffmpeg builds shipped (BtbN) are under the LGPL version 3.

## Credits

- Author: **Gilles MAGNEVILLE**. Designed with the help of Claude.ai (Anthropic).
- Bandit model: K. N. Watcharasupat et al., *A Generalized Bandsplit Neural Network for Cinematic Audio Source Separation* (2023); Bandit Plus checkpoint and code from [ZFTurbo/Music-Source-Separation-Training](https://github.com/ZFTurbo/Music-Source-Separation-Training) (MIT).
- [ffmpeg](https://ffmpeg.org/) ([BtbN builds](https://github.com/BtbN/FFmpeg-Builds)), [ONNX Runtime](https://onnxruntime.ai/), [ort](https://github.com/pykeio/ort), [gtk4-rs](https://gtk-rs.org/), [Windows App SDK / WinUI 3](https://learn.microsoft.com/windows/apps/windows-app-sdk/), [NSIS](https://nsis.sourceforge.io/).
