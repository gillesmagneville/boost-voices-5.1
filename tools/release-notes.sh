#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
#
# release-notes.sh - prints the notes of a release (Markdown): how to
# install it, then its section of CHANGELOG.md and of CHANGELOG.fr.md.
# Fails if either section is missing or empty.
#
# Usage: tools/release-notes.sh 0.2.0
set -euo pipefail
[ $# -eq 1 ] || { echo "usage: $0 VERSION" >&2; exit 2; }
v="$1"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

section() {
    awk -v v="$v" '
        /^## \[/ { if (found) exit; if (index($0, "## [" v "]") == 1) { found = 1; next } }
        found { print }
    ' "$1"
}

english="$(section "$root/CHANGELOG.md")"
french="$(section "$root/CHANGELOG.fr.md")"
[ -n "${english//[[:space:]]/}" ] || { echo "error: CHANGELOG.md has no section [$v], or it is empty" >&2; exit 1; }
[ -n "${french//[[:space:]]/}" ] || { echo "error: CHANGELOG.fr.md has no section [$v], or it is empty" >&2; exit 1; }

cat << EOF2
## Installation

**Linux**

- **Ubuntu / Debian**: download \`boost-voices_${v}_amd64.deb\`, then \`sudo apt install ./boost-voices_${v}_amd64.deb\`.
- **Any Linux distribution**: download \`Boost-voices-${v}-x86_64.AppImage\`, make it executable (\`chmod +x\`) and run it. ffmpeg is included.

An NVIDIA graphics card is used when the CUDA 12 and cuDNN 9 libraries are installed (see [linux/README.md](https://github.com/gillesmagneville/boost-voices-5.1/blob/main/linux/README.md)); otherwise the program warns and offers to continue on the processor, which is much slower.

**Windows 10 (1809 or later) and 11, 64-bit**

Download \`boost-voices-${v}-setup.exe\` and run it: no administrator rights are needed; ffmpeg, ONNX Runtime with DirectML (any DirectX 12 graphics card) and the separation model are included. SmartScreen may warn that the installer is not signed: click *More info*, then *Run anyway*.

No installation wanted? Download \`boost-voices-${v}-windows-portable.zip\`, unzip it anywhere and run \`BoostVoices.exe\`.

Each file has its \`.sha256\` fingerprint.

## English

${english}

---

## Français

*Installation : sous Linux, \`sudo apt install ./boost-voices_${v}_amd64.deb\` (Ubuntu, Debian) ou l'AppImage pour toute distribution ; sous Windows, lancez \`boost-voices-${v}-setup.exe\` (sans droits administrateur ; si SmartScreen avertit : *Informations complémentaires*, puis *Exécuter quand même*) ou décompressez la version portable \`boost-voices-${v}-windows-portable.zip\` et lancez \`BoostVoices.exe\`.*

${french}
EOF2
