# Boost voices 5.1 — Linux version

🇫🇷 [Version française](README.fr.md) · [Back to the project](../README.md)

What is specific to Linux: installing, the NVIDIA graphics card, the command line and building the packages. What the program does, the download links and the documents shared with Windows are in the [main README](../README.md).

## Installing

From the [Releases page](https://github.com/gillesmagneville/boost-voices-5.1/releases):

- **Debian / Ubuntu, 64-bit**: `boost-voices_X.Y.Z_amd64.deb`, then `sudo apt install ./boost-voices_X.Y.Z_amd64.deb`. The program appears in the applications menu (*Boost voices 5.1*) and in the *Open with* menu of video files.
- **Any distribution**: `Boost-voices-X.Y.Z-x86_64.AppImage` (ffmpeg included), then `chmod +x` it and run it.

Each file has its `.sha256` fingerprint (`sha256sum -c file.sha256`).

## Graphics card (NVIDIA)

A **GTX 10xx (Pascal) or later card** is needed. GTX 900 and older cards, AMD and Intel cards are not used: the computation then runs on the processor. Expected gain by generation: [Which graphics card?](../README.md#which-graphics-card)

The program needs the NVIDIA driver and the **CUDA 12** and **cuDNN 9** libraries. It finds them in `/usr/local/cuda`, in the system libraries, in a Python environment where PyTorch for CUDA 12 is installed, or in the folders listed in `BOOST_VOICES_CUDA_DIRS`. The simplest way to install them, without administrator rights (about 3 GB, once):

```bash
python3 -m venv ~/.local/share/boost-voices/cuda
~/.local/share/boost-voices/cuda/bin/pip install nvidia-cuda-runtime-cu12 nvidia-cublas-cu12 \
    nvidia-cufft-cu12 nvidia-curand-cu12 "nvidia-cudnn-cu12==9.10.*"
```

Do keep cuDNN **9.10**: from version 9.11 on, cuDNN no longer accepts GTX 10xx cards. Likewise, the NVIDIA driver **580** is the last one to support them.

Without these libraries, the log says which library is missing, and the program offers to continue on the processor (about 10 times slower).

The model is shipped in fp32 and in fp16. In automatic mode (the default, *☰ → Preferences*), the first separation on a graphics card starts with a speed test of about a minute, and the fastest precision for that card is kept and remembered.

## Command line

```
boost-voices --cli FILE [--out OUTPUT] [--track N] [--auto] [--ambiance -12] [--raise-quiet 50] [--overlap 4]
             [--format mkv|mp4|mov|mka|flac|wav|m4a|ogg|mp3] [--channels source|stereo|5.1|7.1]
             [--codec ac3|eac3|flac] [--bitrate source|640|448] [--subtitles forced|forced-only|unchanged]
             [--track-name TRACK=NAME] [--track-language TRACK=CODE]
             [--cpu] [--precision auto|fp32|fp16|fp16-gru32] [--preview SECONDS]
             [--export-excerpt SECONDS] [--excerpt-length SECONDS] [--language en|fr|de|es]
boost-voices [FILE]          # opens the window, on that file
boost-voices --version
```

The extension given to `--out` decides the format of the file; without `--out`, `--format` does.

`--track-name` and `--track-language` change the name and the language of a track of the output file: `new` (the new track), `video:1`, `audio:2`, `subtitle:1`… Example: `--track-name "audio:1=Original" --track-language audio:1=eng`.

## Building from source

On Debian / Ubuntu, in this folder (`linux/`):

```bash
sudo apt install cargo libgtk-4-dev ffmpeg
cargo test --release --locked
cargo build --release --locked
```

To build the packages:

```bash
gem install --user-install fpm      # once
./build-deb.sh --no-version-change  # the version is the VERSION file at the root (tools/set-version.sh)
./build-appimage.sh --test
```

Both scripts download the separation model (release `model-bandit-plus-v3`) and ONNX Runtime 1.23.2 for CUDA 12 (from PyPI), and check their fingerprints. A local model can be put in `linux/model/` or given with `BANDIT_ONNX=/path/to/bandit.onnx`; it can also be converted with `../tools/model/convert_model.sh` (needs PyTorch), and `../tools/model/verify_onnx.py` compares the ONNX model with the original.

## In this folder

| Path | Content |
|---|---|
| `src/` | The program: `main.rs`, `ui.rs` (GTK 4 window), `thumbs.rs`, and the audio modules shared with Windows (see [ARCHITECTURE.md](../ARCHITECTURE.md)) |
| `src/locales/` | Translations: `fr.rs`, `de.rs`, `es.rs` (English is the key) |
| `docs/` | The user manual: [French](docs/boost-voices-manual.html), [English](docs/boost-voices-manual.en.html), [German](docs/boost-voices-manual.de.html), [Spanish](docs/boost-voices-manual.es.html) |
| `packaging/` | `common.sh` (model, ONNX Runtime, cargo build), the `.desktop` file |
| `debian/`, `metainfo/` | Package scripts and copyright, AppStream metadata |
| `screenshots/` | Screenshots of the README |
| `build-deb.sh`, `build-appimage.sh` | The packages |
| [`CHANGELOG.md`](CHANGELOG.md) | History of the Linux version up to 1.2.3 (since 1.3.0: [`../CHANGELOG.md`](../CHANGELOG.md)) |
