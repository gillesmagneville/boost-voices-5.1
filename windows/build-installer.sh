#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
#
# build-installer.sh - builds the Windows installer and the portable zip of
# Boost voices 5.1, on Linux (NSIS runs there too).
#
# The program is made of:
#   * BoostVoices.exe                    the window (C#, WinUI 3)
#   * engine\boost-voices-engine.exe     the engine (Rust)
#   * engine\ ffmpeg, ffprobe, ffplay, ONNX Runtime with DirectML and the
#     separation model bandit.onnx (fetched by tools/fetch-runtime.sh)
#   * docs\ the manual in four languages
# The engine is cross-compiled here. The window can only be built on
# Windows: this script takes it already built, as a folder (see
# CONTRIBUTING.md).
#
# Usage:
#   ./build-installer.sh --app DIR [--no-rust-build]
#       DIR: the published window, i.e. the output of "dotnet publish" on a
#       Windows machine. Builds the engine (unless --no-rust-build: it is
#       then taken as already built in target/), fetches the runtime,
#       gathers everything in dist/boost-voices/, then builds the installer.
#   ./build-installer.sh --dist DIR
#       DIR: a folder that already holds everything, such as the
#       "boost-voices-folder" artifact of the GitHub Actions workflow. Only
#       builds the installer (this is what the CI does).
#   --fast, with either: the same installer and zip, hardly compressed. Several
#       minutes faster, much bigger: to try them, never to publish them.
#
# Result, in dist/:
#   boost-voices-VERSION-setup.exe
#   boost-voices-VERSION-setup.exe.sha256
#   boost-voices-VERSION-windows-portable.zip      the same program, to unzip
#   boost-voices-VERSION-windows-portable.zip.sha256  and run without installing
#
# Requirements (Ubuntu/Debian):
#   sudo apt-get install nsis curl python3 gcc-mingw-w64-x86-64-posix g++-mingw-w64-x86-64-posix
#   rustup target add x86_64-pc-windows-gnu

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
TARGET="x86_64-pc-windows-gnu"
APP_EXE="BoostVoices.exe"
# The resource index of the window: it does not start without it (see
# app/BoostVoices/PublishWinUIResources.targets).
APP_PRI="BoostVoices.pri"
ENGINE_EXE="engine/boost-voices-engine.exe"

die() { echo "error: $*" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1 || die "'$1' not found — $2"; }
usage() { sed -n '3,38p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; }

APP_DIR=""
DIST_DIR=""
BUILD_RUST=1
FAST=0
while [ $# -gt 0 ]; do
    case "$1" in
        --app) [ $# -ge 2 ] || die "--app needs a folder"; APP_DIR="$2"; shift 2 ;;
        --dist) [ $# -ge 2 ] || die "--dist needs a folder"; DIST_DIR="$2"; shift 2 ;;
        --no-rust-build) BUILD_RUST=0; shift ;;
        --fast) FAST=1; shift ;;
        -h|--help) usage; exit 0 ;;
        *) die "unknown argument: $1 (see --help)" ;;
    esac
done
if [ -n "$APP_DIR" ] && [ -n "$DIST_DIR" ]; then die "--app and --dist are exclusive"; fi
if [ -z "$APP_DIR" ] && [ -z "$DIST_DIR" ]; then usage; exit 2; fi

VERSION="$(tr -d '[:space:]' < "$ROOT/../VERSION")"
[[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || die "VERSION must look like 1.2.3 (found: '$VERSION')"

need makensis "sudo apt-get install nsis"
need sha256sum "it is part of coreutils"

if [ -n "$APP_DIR" ]; then
    [ -f "$APP_DIR/$APP_EXE" ] || die "$APP_DIR does not hold $APP_EXE: not a published window"
    [ -f "$APP_DIR/$APP_PRI" ] || die "$APP_DIR does not hold $APP_PRI: the window would not start (publish it again with the current sources)"

    if [ "$BUILD_RUST" = 1 ]; then
        need cargo "install Rust (https://rustup.rs)"
        need x86_64-w64-mingw32-g++-posix "sudo apt-get install gcc-mingw-w64-x86-64-posix g++-mingw-w64-x86-64-posix"
        echo "==> Building the engine for Windows"
        (cd "$ROOT" && cargo build --release --locked --target "$TARGET")
    fi
    RUST_OUT="$ROOT/target/$TARGET/release"
    [ -f "$RUST_OUT/boost-voices-engine.exe" ] || die "$RUST_OUT/boost-voices-engine.exe not found: build the engine first"

    DIST_DIR="$ROOT/dist/boost-voices"
    echo "==> Gathering the programs in $DIST_DIR"
    rm -rf "$DIST_DIR"
    mkdir -p "$DIST_DIR/engine" "$DIST_DIR/docs"
    cp -a "$APP_DIR/." "$DIST_DIR/"
    cp "$RUST_OUT/boost-voices-engine.exe" "$DIST_DIR/engine/"
    "$ROOT/tools/fetch-runtime.sh" "$DIST_DIR/engine"
    cp "$ROOT"/docs/boost-voices-manual*.html "$DIST_DIR/docs/"
fi

for file in "$APP_EXE" "$APP_PRI" "$ENGINE_EXE" engine/onnxruntime.dll engine/DirectML.dll \
            engine/bandit.onnx engine/bandit-fp16.onnx engine/bandit-fp16-gru32.onnx engine/ffmpeg.exe engine/ffprobe.exe engine/ffplay.exe \
            docs/boost-voices-manual.html; do
    [ -f "$DIST_DIR/$file" ] || die "$DIST_DIR does not hold $file"
done

# The engine must run on a Windows that has no MinGW installed: fail here
# rather than on the user's machine if it needs a MinGW DLL.
if command -v x86_64-w64-mingw32-objdump >/dev/null 2>&1; then
    if x86_64-w64-mingw32-objdump -p "$DIST_DIR/$ENGINE_EXE" | grep -i 'DLL Name' \
        | grep -i -E 'libstdc\+\+|libgcc|libwinpthread'; then
        die "$ENGINE_EXE depends on a MinGW DLL (see above): it must be linked statically"
    fi
fi

OUT_DIR="$ROOT/dist"
mkdir -p "$OUT_DIR"
INSTALLER="boost-voices-$VERSION-setup.exe"

echo "==> Building $INSTALLER"
# -V2: only warnings and errors. Absolute paths: makensis resolves relative
# ones from the folder of the script.
NSIS_OPTIONS=()
ZIP_LEVEL=9
if [ "$FAST" = 1 ]; then NSIS_OPTIONS=(-DFAST); ZIP_LEVEL=1; fi
makensis -V2 "${NSIS_OPTIONS[@]}" \
    "-DVERSION=$VERSION" \
    "-DDIST=$(cd "$DIST_DIR" && pwd)" \
    "-DOUTFILE=$OUT_DIR/$INSTALLER" \
    "-DICON=$ROOT/app/BoostVoices/Assets/AppIcon.ico" \
    "$ROOT/installer/installer.nsi"

# The portable version: the same folder in a zip, under one top folder, to
# unzip anywhere (a USB stick too) and run BoostVoices.exe without
# installing. Made with Python's zipfile, so that no zip tool is needed.
PORTABLE="boost-voices-$VERSION-windows-portable.zip"
echo "==> Building $PORTABLE"
rm -f "$OUT_DIR/$PORTABLE"
python3 -I - "$DIST_DIR" "$OUT_DIR/$PORTABLE" "BoostVoices51-$VERSION" "$ZIP_LEVEL" << 'PY'
import os, sys, zipfile
src, out, top, level = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED, compresslevel=level) as z:
    for d, dirs, files in os.walk(src):
        dirs.sort()
        for f in sorted(files):
            p = os.path.join(d, f)
            z.write(p, os.path.join(top, os.path.relpath(p, src)))
PY

# One .sha256 file per package, in the format "sha256sum -c" reads.
(cd "$OUT_DIR" && sha256sum "$INSTALLER" > "$INSTALLER.sha256" \
    && sha256sum "$PORTABLE" > "$PORTABLE.sha256")

echo
echo "Done:"
ls -l "$OUT_DIR/$INSTALLER" "$OUT_DIR/$INSTALLER.sha256" "$OUT_DIR/$PORTABLE" "$OUT_DIR/$PORTABLE.sha256"
