<p align="center">
  <img src="assets/icons/hicolor/256x256/apps/boost-voices.png" alt="Boost voices 5.1" width="160">
</p>

<h1 align="center">Boost voices 5.1</h1>

<p align="center">
🇫🇷 <a href="README.fr.md">Version française</a>
</p>

<p align="center">
<strong>Clearer dialogue in the 5.1 soundtracks of films</strong>
</p>

<p align="center">

![GitHub release](https://img.shields.io/github/v/release/gillesmagneville/boost-voices-5.1-linux)
![GitHub issues](https://img.shields.io/github/issues/gillesmagneville/boost-voices-5.1-linux)
![License](https://img.shields.io/badge/License-GPLv3-blue.svg)
![Platform](https://img.shields.io/badge/Linux-Debian%20%7C%20Ubuntu%20%7C%20AppImage-orange)
[![Windows](https://img.shields.io/badge/Windows-boost--voices--5.1--windows-0078D6)](https://github.com/gillesmagneville/boost-voices-5.1-windows)
![GTK](https://img.shields.io/badge/GTK-4-3584E4)
![Rust](https://img.shields.io/badge/Rust-2024-B7410E)

</p>

Voices drowned in music and effects, a TV volume that goes up for every line and down for every explosion: Boost voices 5.1 adds to your film a **new 5.1 soundtrack where dialogue is easy to follow**, without touching the picture or the original tracks.

No 5.1 track? From a **stereo or mono** track (old films), it builds a **pseudo 5.1** track: the separated voice in the Centre, the rest of the sound in front, a little ambiance at the rear.

<p align="center">
  <img src="screenshots/main-window.png" alt="Main window" width="760">
</p>

---

## Download

**Latest release: [v1.1.0](https://github.com/gillesmagneville/boost-voices-5.1-linux/releases/tag/v1.1.0)** — the Windows version is a separate project, [boost-voices-5.1-windows](https://github.com/gillesmagneville/boost-voices-5.1-windows).

**Debian / Ubuntu — 64-bit**

[Download `boost-voices_1.1.0_amd64.deb`](https://github.com/gillesmagneville/boost-voices-5.1-linux/releases/download/v1.1.0/boost-voices_1.1.0_amd64.deb)

```bash
sudo apt install ./boost-voices_1.1.0_amd64.deb
```

The program then appears in the applications menu (*Boost voices 5.1*), and in the *Open with* menu of video files.

**Any Linux distribution — AppImage**

[Download `Boost-voices-1.1.0-x86_64.AppImage`](https://github.com/gillesmagneville/boost-voices-5.1-linux/releases/download/v1.1.0/Boost-voices-1.1.0-x86_64.AppImage) (ffmpeg included)

```bash
chmod +x Boost-voices-1.1.0-x86_64.AppImage
./Boost-voices-1.1.0-x86_64.AppImage
```

Each file has its `.sha256` fingerprint on the release page (`sha256sum -c file.sha256`).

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
- **Graphics card**: the separation runs on NVIDIA cards with CUDA 12 (GTX 10xx and later); without one, the program warns, gives an estimate of the duration and offers to continue on the processor.
- **The separation is done once per film** and resumes where it stopped if interrupted; the settings can then be changed and the film exported again in a few minutes.
- **Clear log**: time of each line, duration of each step, copy button.
- **Four languages**: English, French, German and Spanish (*☰ → Preferences*).
- **Full manual** in the four languages (*Help* tab).
- **Command line** for scripts: `boost-voices --cli FILM`.
- No Python, no Audacity: a single program written in Rust.

## Using it

1. **Choose the film**, then the soundtrack to process (5.1, stereo or mono).
2. **Prepare**: voice separation by the AI, the longest step (a few tens of minutes for a 2-hour film with a graphics card).
3. **Listen to 30 s** at the chosen place, compare *Original* and *Processed*, adjust, listen again.
4. **Export**: the new file is created next to the original.

The working files (about 5 GB for a 2-hour film) stay until you click *Clean up*. Everything is explained in the [manual](docs/boost-voices-manual.en.html).

## Graphics card (NVIDIA)

The program needs the NVIDIA driver and the **CUDA 12** and **cuDNN 9** libraries. It finds them in `/usr/local/cuda`, in the system libraries, in a Python environment where PyTorch for CUDA 12 is installed, or in the folders listed in `BOOST_VOICES_CUDA_DIRS`. The simplest way to install them, without administrator rights (about 3 GB, once):

```bash
python3 -m venv ~/.local/share/boost-voices/cuda
~/.local/share/boost-voices/cuda/bin/pip install nvidia-cuda-runtime-cu12 nvidia-cublas-cu12 \
    nvidia-cufft-cu12 nvidia-curand-cu12 "nvidia-cudnn-cu12==9.*"
```

Without them, the log says which library is missing, and the program offers to continue on the processor (about 10 times slower).

The model is shipped in fp32 and in fp16. In automatic mode (the default, *☰ → Preferences*), the first separation on a graphics card starts with a speed test of about a minute, and the fastest precision for that card is kept and remembered.

## Command line

```
boost-voices --cli FILM [--out OUTPUT] [--track N] [--ambiance -12] [--overlap 4]
             [--codec ac3|eac3|flac] [--cpu] [--precision auto|fp32|fp16|fp16-gru32] [--preview SECONDS] [--language en|fr|de|es]
boost-voices [FILM]          # opens the window, on that film
boost-voices --version
```

## Building from source

On Debian / Ubuntu:

```bash
sudo apt install cargo libgtk-4-dev ffmpeg
cargo build --release
```

To build the packages:

```bash
gem install --user-install fpm      # once
./build-deb.sh                      # asks major / minor / patch / no-version-change
./build-appimage.sh --test
```

Both scripts download the separation model (from the [`model-bandit-plus-v3`](https://github.com/gillesmagneville/boost-voices-5.1-linux/releases/tag/model-bandit-plus-v3) release) and ONNX Runtime 1.23.2 for CUDA 12 (from PyPI), and check their fingerprints. The model can also be converted yourself with `tools/convert_model.sh` (needs PyTorch); `tools/verify_onnx.py` compares the ONNX model with the original. The [project context](PROJECT_CONTEXT.md) describes how the program is built.

## Documentation

- [User manual](docs/boost-voices-manual.en.html) (also in [French](docs/boost-voices-manual.html), [German](docs/boost-voices-manual.de.html) and [Spanish](docs/boost-voices-manual.es.html))
- [Changelog](CHANGELOG.md)
- [Project context](PROJECT_CONTEXT.md)
- [Contributing](CONTRIBUTING.md) · [Code of conduct](CODE_OF_CONDUCT.md) · [Security policy](SECURITY.md)

## License

Boost voices 5.1 is free software, distributed under the **GNU General Public License version 3** (GPL-3.0-only): see [LICENSE](LICENSE).

The code of conduct is the Contributor Covenant 3.0 (CC BY-SA 4.0). The separation model and ONNX Runtime are under the MIT license.

## Credits

- Author: **Gilles MAGNEVILLE**. Designed with the help of Claude.ai (Anthropic).
- Bandit model: K. N. Watcharasupat et al., *A Generalized Bandsplit Neural Network for Cinematic Audio Source Separation* (2023); Bandit Plus checkpoint and code from [ZFTurbo/Music-Source-Separation-Training](https://github.com/ZFTurbo/Music-Source-Separation-Training) (MIT).
- [ffmpeg](https://ffmpeg.org/), [ONNX Runtime](https://onnxruntime.ai/), [ort](https://github.com/pykeio/ort), [gtk4-rs](https://gtk-rs.org/).
