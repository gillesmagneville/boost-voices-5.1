# Boost voices 5.1 — Windows version

🇫🇷 [Version française](README.fr.md) · [Back to the project](../README.md)

What is specific to Windows: installing, the graphics card and building the program and its installer. What the program does, the download links and the documents shared with Linux are in the [main README](../README.md); how the window and the engine talk to each other is in [ARCHITECTURE.md](../ARCHITECTURE.md#windows-windows).

## Installing

From the [Releases page](https://github.com/gillesmagneville/boost-voices-5.1/releases), download `boost-voices-X.Y.Z-setup.exe` (Windows 10 version 1809 or later, or Windows 11, 64-bit) and run it: no administrator rights are needed, and everything is included (ffmpeg, ONNX Runtime with DirectML, the separation model). The program then appears in the Start menu (*Boost voices 5.1*) and in the *Open with* menu of video files.

The installer is not signed: if SmartScreen shows "Windows protected your PC", click *More info*, then *Run anyway*. Its `.sha256` fingerprint is on the release page (`Get-FileHash boost-voices-X.Y.Z-setup.exe` in PowerShell).

To uninstall: *Settings › Apps › Installed apps › Boost voices 5.1 › Uninstall*.

### Portable version

To use it without installing, download `boost-voices-X.Y.Z-windows-portable.zip` from the same page, unzip it anywhere (a USB stick too) and run `BoostVoices.exe` in the folder you get. It is the same program, without a Start menu or *Open with* entry; to remove it, delete the folder. The settings (`%APPDATA%\boost-voices`) and the work files and saved logs (`%LOCALAPPDATA%\boost-voices`) are in the same places as for the installed version.

## Graphics card

The separation runs through **DirectML** on any DirectX 12 graphics card (NVIDIA, AMD, Intel), with nothing to install but the graphics driver. Without a usable card, the program warns, gives an estimate of the duration and offers to continue on the processor. Expected gain by generation: [Which graphics card?](../README.md#which-graphics-card)

## Building from source

The engine is built on Linux (or WSL), the window on Windows: the WinUI build tools only run on Windows. The GitHub Actions workflow does everything on each pull request; its *boost-voices-folder* artifact is the complete program, and its *windows-installer* artifact the installer and the portable zip.

**The engine** (Ubuntu / Debian, in this folder `windows/`):

```bash
sudo apt install gcc-mingw-w64-x86-64-posix g++-mingw-w64-x86-64-posix nsis
rustup target add x86_64-pc-windows-gnu
cargo test --locked                                   # tests, on Linux
cargo build --release --locked --target x86_64-pc-windows-gnu
```

**The window** (Windows, .NET SDK 10, in `windows\`):

```powershell
dotnet run -c Release --project app/BoostVoices.Core.Tests
dotnet publish app/BoostVoices -c Release -r win-x64 -p:Platform=x64 -o publish
```

**The installer** (back on Linux, with the `publish` folder):

```bash
./build-installer.sh --app publish        # builds the engine, fetches the runtime, builds dist/boost-voices-X.Y.Z-setup.exe and the portable zip
```

`tools/fetch-runtime.sh` downloads ONNX Runtime with DirectML, ffmpeg and the model, and checks their SHA-256 (cache: `~/.cache/boost-voices-build`; `BANDIT_ONNX=/path/to/bandit.onnx` uses a local model). The model can also be converted with `../tools/model/convert_model.sh` (needs PyTorch). The version is the `VERSION` file at the root of the repository.

## In this folder

| Path | Content |
|---|---|
| `engine/` | The engine (Rust): commands, JSON events, and the audio modules shared with Linux |
| `engine/src/locales/` | Translations: `fr.rs`, `de.rs`, `es.rs` (English is the key), used by the window too |
| `app/` | The window (C#, WinUI 3): `BoostVoices`, `BoostVoices.Core`, `BoostVoices.Core.Tests` |
| `installer/` | `installer.nsi` (NSIS, four languages) |
| `docs/` | The user manual: [French](docs/boost-voices-manual.html), [English](docs/boost-voices-manual.en.html), [German](docs/boost-voices-manual.de.html), [Spanish](docs/boost-voices-manual.es.html) |
| `tools/` | `fetch-runtime.sh` (ONNX Runtime, ffmpeg, model), `check-install.ps1` (install test), `check-advanced-settings.ps1` (tooltips and size of the advanced settings), `check-layout.ps1` (every setting of the main window visible without scrolling), `check-lock.ps1` (locked settings, clean-up when closing) |
| `build-installer.sh` | The installer |
| [`CHANGELOG.md`](CHANGELOG.md) | History of the Windows version up to 1.2.1 (since 1.3.0: [`../CHANGELOG.md`](../CHANGELOG.md)) |
