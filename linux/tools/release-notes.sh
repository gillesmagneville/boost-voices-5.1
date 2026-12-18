#!/bin/bash
# Prints the release notes of a version (Markdown): its section of
# CHANGELOG.md, then of CHANGELOG.fr.md, and how to install it.
# Usage: tools/release-notes.sh 0.2.0
set -euo pipefail
v="$1"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

section() {
    awk -v v="$v" '
        /^## \[/ { if (found) exit; if (index($0, "## [" v "]") == 1) { found = 1; next } }
        found { print }
    ' "$1"
}

cat << EOF2
## Installation

- **Ubuntu / Debian**: download \`boost-voices_${v}_amd64.deb\`, then \`sudo apt install ./boost-voices_${v}_amd64.deb\`.
- **Any Linux distribution**: download \`Boost-voices-${v}-x86_64.AppImage\`, make it executable (\`chmod +x\`) and run it. ffmpeg is included.
- **Windows**: see [boost-voices-5.1-windows](https://github.com/gillesmagneville/boost-voices-5.1-windows/releases).

An NVIDIA graphics card is used when the CUDA 12 and cuDNN 9 libraries are installed (see the README); otherwise the program warns and offers to continue on the processor, which is much slower.

## English

$(section "$root/CHANGELOG.md")

## Français

*Installation : \`sudo apt install ./boost-voices_${v}_amd64.deb\` (Ubuntu, Debian) ou l'AppImage pour toute distribution.*

$(section "$root/CHANGELOG.fr.md")
EOF2
