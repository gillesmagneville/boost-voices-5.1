#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
#
# release-notes.sh - prints the notes of a release (Markdown): how to
# install it, then its section of CHANGELOG.md and of CHANGELOG.fr.md.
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

cat << NOTES
## Installation

Download \`boost-voices-${v}-setup.exe\` and run it (Windows 10 version 1809 or later, or Windows 11, 64-bit). No administrator rights are needed; ffmpeg, ONNX Runtime with DirectML and the separation model are included. Then start **Boost voices 5.1** from the Start menu, or right-click a film > *Open with* > *Boost voices 5.1*.

Windows SmartScreen may warn that the installer is not signed: click *More info*, then *Run anyway*.

Linux version: [boost-voices-5.1-linux](https://github.com/gillesmagneville/boost-voices-5.1-linux/releases).

## English

${english}

---

## Français

${french}
NOTES
