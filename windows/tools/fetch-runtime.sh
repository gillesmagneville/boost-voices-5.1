#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
#
# fetch-runtime.sh DEST - puts in DEST (the engine\ folder of the program)
# the three large binary parts that are not in the repository:
#
#   * ONNX Runtime 1.24.4 with DirectML (onnxruntime.dll, DirectML.dll):
#     official onnxruntime-directml wheel from PyPI, checked against the
#     SHA-256 published by PyPI. DirectML runs the model on any DirectX 12
#     graphics card (NVIDIA, AMD, Intel), with no CUDA to install.
#   * ffmpeg, ffprobe and ffplay 8.1 for Windows (BtbN "gpl-shared" build,
#     checked against the checksums.sha256 of that release), with their DLLs.
#   * the separation model bandit.onnx, published by the CI of
#     boost-voices-5.1-linux in its release model-bandit-plus-v2, with its
#     SHA-256.
#
# Downloads are cached in ~/.cache/boost-voices-build (BOOST_VOICES_CACHE
# changes it). BANDIT_ONNX=/path/to/bandit.onnx uses a local model instead.
#
# Requirements: curl, python3, sha256sum, unzip (or python3 alone for zips).

set -euo pipefail

ORT_VERSION="${ORT_VERSION:-1.24.4}"
FFMPEG_RELEASE_URL="${FFMPEG_RELEASE_URL:-https://github.com/BtbN/FFmpeg-Builds/releases/download/latest}"
FFMPEG_ZIP="${FFMPEG_ZIP:-ffmpeg-n8.1-latest-win64-gpl-shared-8.1.zip}"
MODEL_RELEASE="${MODEL_RELEASE:-model-bandit-plus-v2}"
MODEL_URL="https://github.com/gillesmagneville/boost-voices-5.1-linux/releases/download/$MODEL_RELEASE"
CACHE_DIR="${BOOST_VOICES_CACHE:-$HOME/.cache/boost-voices-build}"

die() { echo "error: $*" >&2; exit 1; }
[ $# -eq 1 ] || die "usage: $0 DEST"
DEST="$1"
mkdir -p "$DEST" "$CACHE_DIR"

unzip_to() { python3 -I -c 'import sys, zipfile; zipfile.ZipFile(sys.argv[1]).extractall(sys.argv[2])' "$1" "$2"; }
sha() { sha256sum "$1" | cut -d' ' -f1; }

# ------------------------------------------------------------ ONNX Runtime
ort_dir="$CACHE_DIR/onnxruntime-directml-$ORT_VERSION"
if [ ! -f "$ort_dir/onnxruntime/capi/onnxruntime.dll" ]; then
    echo ">>> Downloading ONNX Runtime $ORT_VERSION with DirectML (about 25 MB)..."
    read -r url digest < <(curl -fsSL --retry 3 "https://pypi.org/pypi/onnxruntime-directml/$ORT_VERSION/json" \
        | python3 -I -c '
import json, sys
for f in json.load(sys.stdin)["urls"]:
    n = f["filename"]
    if n.endswith("win_amd64.whl") and "cp312" in n:
        print(f["url"], f["digests"]["sha256"]); break')
    [ -n "${url:-}" ] || die "no win_amd64 wheel of onnxruntime-directml $ORT_VERSION on PyPI"
    curl -fL --retry 3 -o "$CACHE_DIR/ort-dml.whl" "$url"
    [ "$(sha "$CACHE_DIR/ort-dml.whl")" = "$digest" ] || { rm -f "$CACHE_DIR/ort-dml.whl"; die "the checksum of the ONNX Runtime wheel does not match PyPI's"; }
    rm -rf "$ort_dir"; mkdir -p "$ort_dir"
    unzip_to "$CACHE_DIR/ort-dml.whl" "$ort_dir"
    rm -f "$CACHE_DIR/ort-dml.whl"
fi
for dll in onnxruntime.dll DirectML.dll; do
    [ -f "$ort_dir/onnxruntime/capi/$dll" ] || die "$dll missing from the onnxruntime-directml wheel"
    cp "$ort_dir/onnxruntime/capi/$dll" "$DEST/"
done
cp "$ort_dir/onnxruntime/capi/onnxruntime_providers_shared.dll" "$DEST/" 2>/dev/null || true

# ------------------------------------------------------------------ ffmpeg
ff_dir="$CACHE_DIR/${FFMPEG_ZIP%.zip}"
if [ ! -d "$ff_dir" ]; then
    echo ">>> Downloading ffmpeg for Windows ($FFMPEG_ZIP)..."
    curl -fsSL --retry 3 -o "$CACHE_DIR/ffmpeg-checksums.sha256" "$FFMPEG_RELEASE_URL/checksums.sha256"
    expected="$(grep " $FFMPEG_ZIP\$" "$CACHE_DIR/ffmpeg-checksums.sha256" | cut -d' ' -f1)"
    [ -n "$expected" ] || die "$FFMPEG_ZIP is not listed in $FFMPEG_RELEASE_URL/checksums.sha256"
    curl -fL --retry 3 -o "$CACHE_DIR/ffmpeg.zip" "$FFMPEG_RELEASE_URL/$FFMPEG_ZIP"
    [ "$(sha "$CACHE_DIR/ffmpeg.zip")" = "$expected" ] || { rm -f "$CACHE_DIR/ffmpeg.zip"; die "the checksum of $FFMPEG_ZIP does not match"; }
    rm -rf "$ff_dir.tmp"; mkdir -p "$ff_dir.tmp"
    unzip_to "$CACHE_DIR/ffmpeg.zip" "$ff_dir.tmp"
    rm -f "$CACHE_DIR/ffmpeg.zip"
    mv "$ff_dir.tmp"/* "$ff_dir"
    rmdir "$ff_dir.tmp"
fi
for exe in ffmpeg.exe ffprobe.exe ffplay.exe; do
    [ -f "$ff_dir/bin/$exe" ] || die "$exe missing from $FFMPEG_ZIP"
done
cp "$ff_dir"/bin/*.exe "$ff_dir"/bin/*.dll "$DEST/"
mkdir -p "$DEST/licenses"
cp "$ff_dir/LICENSE.txt" "$DEST/licenses/ffmpeg-LICENSE.txt" 2>/dev/null || true

# ------------------------------------------------------------------- model
if [ -n "${BANDIT_ONNX:-}" ] && [ -f "$BANDIT_ONNX" ]; then
    cp "$BANDIT_ONNX" "$DEST/bandit.onnx"
else
    cached="$CACHE_DIR/bandit-$MODEL_RELEASE.onnx"
    if [ ! -f "$cached" ]; then
        echo ">>> Downloading the separation model ($MODEL_RELEASE, about 150 MB)..."
        curl -fL --retry 3 -o "$cached.part" "$MODEL_URL/bandit.onnx"
        curl -fsSL --retry 3 -o "$cached.sha256" "$MODEL_URL/bandit.onnx.sha256"
        [ "$(cut -d' ' -f1 < "$cached.sha256")" = "$(sha "$cached.part")" ] || { rm -f "$cached.part"; die "the checksum of the downloaded model does not match"; }
        mv "$cached.part" "$cached"
    fi
    cp "$cached" "$DEST/bandit.onnx"
fi

echo ">>> Runtime ready in $DEST:"
ls -la "$DEST"
