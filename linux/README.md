# Boost voices 5.1

Makes dialogue easier to understand in 5.1 movie soundtracks. *Voix plus claires dans les films en 5.1.*

The program takes a film (MKV, MP4…) with a 5.1 track and writes a new file with an extra 5.1 track where:

1. **The Centre channel is cleaned by AI**: the [Bandit Plus](https://github.com/ZFTurbo/Music-Source-Separation-Training) model separates speech from music and effects, and the ambiance is put back at a lower level (−12 dB by default).
2. **The voice is processed**: clarity EQ (low cut, 2–6 kHz presence), loudness normalisation, compressor, limiter.
3. **Front and rear channels are ducked** while someone speaks (−12 dB by default, same algorithm as Audacity's Auto Duck).
4. **Every channel gets a peak limiter** (−1 dBFS) and **an adjustable final level** (default −3 dB on fronts and rears, 0 dB on Centre and LFE).

The video, subtitles, chapters and the original audio tracks are copied untouched. Every setting is adjustable in the window, and you can listen to a 30-second excerpt (original / processed) before exporting.

It is a single Rust program with a graphical interface. The AI model runs with [ONNX Runtime](https://onnxruntime.ai/): on Windows on any DirectX 12 graphics card (DirectML), on Linux on NVIDIA cards (CUDA 12 + cuDNN 9), otherwise on the processor (much slower). No Python is needed.

## Installation

Download the archive for your system from the [Releases](../../releases) page (or from the latest successful *build* run in the Actions tab) and unpack it.

- **Windows**: everything is included (ffmpeg, ONNX Runtime, model). Run `boost-voices.exe`.
- **Linux**: install ffmpeg (`sudo apt install ffmpeg`), then run `./boost-voices`. For an NVIDIA card the program needs the CUDA 12 and cuDNN 9 libraries. It finds them in `/usr/local/cuda`, in the system libraries, in a Python environment where PyTorch for CUDA 12 is installed (`~/.audacity-data/voix-centre/venv`, `~/.local`), or in the folders listed in `BOOST_VOICES_CUDA_DIRS`. Without them it uses the processor and says why in the log.

## Utilisation (français)

1. **Choisir le film**, puis la piste son 5.1 à traiter.
2. **Préparer** : la séparation des voix par l'IA, l'étape la plus longue (plusieurs dizaines de minutes pour un film de 2 h avec une carte graphique ; elle reprend là où elle s'est arrêtée si on l'interrompt).
3. **Écouter 30 s avec ces réglages** à l'endroit choisi, comparer *Original* et *Traité*, ajuster (ambiance gardée dans le Centre, ducking, niveau final de chaque piste…), réécouter.
4. **Exporter le film** : un nouveau fichier `… [voix+].mkv` est créé à côté de l'original, avec la piste traitée en premier (par défaut) et les pistes d'origine ensuite.

Les fichiers de travail (environ 5 Go pour un film de 2 h) restent jusqu'à ce que tu cliques sur *Supprimer les fichiers de travail de ce film*.

## Command line

```
boost-voices --cli FILM [--out OUTPUT] [--track N] [--ambiance -12] [--overlap 4] [--codec ac3|eac3|flac] [--cpu] [--preview SECONDS]
```

## Building

```
cargo build --release
```

At run time the program needs, next to the executable (or in the `PATH` for ffmpeg): `ffmpeg`, `ffprobe` (and `ffplay` for listening), the ONNX Runtime library (`onnxruntime.dll` / `libonnxruntime.so*`, or the `ORT_DYLIB_PATH` variable) and `bandit.onnx`.

`bandit.onnx` is produced by `tools/convert_model.sh` from the Bandit Plus (DnR) checkpoint published by Music-Source-Separation-Training. The conversion replaces complex-number operations by real ones; STFT and inverse STFT are done in Rust (`src/stft.rs`) and match `torch.stft` / `torch.istft`. `tools/verify_onnx.py` compares the ONNX model with the original PyTorch model.

## License

GNU General Public License v3.0 or later (see `LICENSE`).

## Credits

- Bandit model: K. N. Watcharasupat et al., *A Generalized Bandsplit Neural Network for Cinematic Audio Source Separation* (2023); Bandit Plus checkpoint and code from [ZFTurbo/Music-Source-Separation-Training](https://github.com/ZFTurbo/Music-Source-Separation-Training) (MIT).
- [ffmpeg](https://ffmpeg.org/), [ONNX Runtime](https://onnxruntime.ai/), [egui](https://github.com/emilk/egui), [ort](https://github.com/pykeio/ort).
