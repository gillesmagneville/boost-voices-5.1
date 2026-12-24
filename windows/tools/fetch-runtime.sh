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
#     checked against the checksums.sha256 of that release), with their DLLs;
#     when it cannot be downloaded (BtbN's "latest" release is sometimes
#     missing), the same files from our portable version 1.4.1.
#   * the separation model bandit.onnx, published by the CI of this
#     repository in its release model-bandit-plus-v3, with its SHA-256 (while
#     that release cannot be reached: the same release of the former
#     boost-voices-5.1-linux repository).
#
# Downloads are cached in ~/.cache/boost-voices-build (BOOST_VOICES_CACHE
# changes it). BANDIT_ONNX=/path/to/bandit.onnx uses a local model instead.
#
# Requirements: curl, python3, sha256sum, unzip (or python3 alone for zips).

set -euo pipefail

ORT_VERSION="${ORT_VERSION:-1.24.4}"
FFMPEG_RELEASE_URL="${FFMPEG_RELEASE_URL:-https://github.com/BtbN/FFmpeg-Builds/releases/download/latest}"
FFMPEG_ZIP="${FFMPEG_ZIP:-ffmpeg-n8.1-latest-win64-gpl-shared-8.1.zip}"
FFMPEG_FALLBACK_URL="https://github.com/gillesmagneville/boost-voices-5.1/releases/download/v1.4.1/boost-voices-1.4.1-windows-portable.zip"
FFMPEG_FALLBACK_SHA256="8636b8ea1976604fa05b04bd18c75b55d53a801e20c1602295f00330f047038c"
MODEL_RELEASE="${MODEL_RELEASE:-model-bandit-plus-v3}"
MODEL_URLS="${MODEL_URLS:-https://github.com/gillesmagneville/boost-voices-5.1/releases/download/$MODEL_RELEASE https://github.com/gillesmagneville/boost-voices-5.1-linux/releases/download/$MODEL_RELEASE}"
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
    if curl -fsSL --retry 3 -o "$CACHE_DIR/ffmpeg-checksums.sha256" "$FFMPEG_RELEASE_URL/checksums.sha256" \
        && curl -fL --retry 3 -o "$CACHE_DIR/ffmpeg.zip" "$FFMPEG_RELEASE_URL/$FFMPEG_ZIP"; then
        ff_source=btbn
    else
        rm -f "$CACHE_DIR/ffmpeg.zip"
        ff_source=fallback
    fi
fi
if [ ! -d "$ff_dir" ] && [ "$ff_source" = btbn ]; then
    expected="$(grep " $FFMPEG_ZIP\$" "$CACHE_DIR/ffmpeg-checksums.sha256" | cut -d' ' -f1)"
    [ -n "$expected" ] || die "$FFMPEG_ZIP is not listed in $FFMPEG_RELEASE_URL/checksums.sha256"
    [ "$(sha "$CACHE_DIR/ffmpeg.zip")" = "$expected" ] || { rm -f "$CACHE_DIR/ffmpeg.zip"; die "the checksum of $FFMPEG_ZIP does not match"; }
    rm -rf "$ff_dir.tmp"; mkdir -p "$ff_dir.tmp"
    unzip_to "$CACHE_DIR/ffmpeg.zip" "$ff_dir.tmp"
    rm -f "$CACHE_DIR/ffmpeg.zip"
    mv "$ff_dir.tmp"/* "$ff_dir"
    rmdir "$ff_dir.tmp"
elif [ ! -d "$ff_dir" ]; then
    # Not kept under the name of BtbN's build: the next run tries it again.
    ff_dir="$CACHE_DIR/ffmpeg-from-1.4.1"
    if [ ! -d "$ff_dir" ]; then
        echo ">>> BtbN's build cannot be downloaded: taking the ffmpeg of $(basename "$FFMPEG_FALLBACK_URL")..."
        curl -fL --retry 3 -o "$CACHE_DIR/portable.zip" "$FFMPEG_FALLBACK_URL"
        [ "$(sha "$CACHE_DIR/portable.zip")" = "$FFMPEG_FALLBACK_SHA256" ] || { rm -f "$CACHE_DIR/portable.zip"; die "the checksum of $(basename "$FFMPEG_FALLBACK_URL") is not the expected one"; }
        rm -rf "$ff_dir.tmp" "$ff_dir.zip.tmp"; mkdir -p "$ff_dir.tmp/bin"
        unzip_to "$CACHE_DIR/portable.zip" "$ff_dir.zip.tmp"
        rm -f "$CACHE_DIR/portable.zip"
        old="$ff_dir.zip.tmp/BoostVoices51-1.4.1/engine"
        cp "$old"/{ffmpeg,ffprobe,ffplay}.exe "$old"/av*.dll "$old"/sw*.dll "$ff_dir.tmp/bin/"
        cp "$old/licenses/ffmpeg-LICENSE.txt" "$ff_dir.tmp/LICENSE.txt"
        rm -rf "$ff_dir.zip.tmp"
        mv "$ff_dir.tmp" "$ff_dir"
    fi
fi
for exe in ffmpeg.exe ffprobe.exe ffplay.exe; do
    [ -f "$ff_dir/bin/$exe" ] || die "$exe missing from $FFMPEG_ZIP"
done
cp "$ff_dir"/bin/*.exe "$ff_dir"/bin/*.dll "$DEST/"
mkdir -p "$DEST/licenses"
cp "$ff_dir/LICENSE.txt" "$DEST/licenses/ffmpeg-LICENSE.txt" 2>/dev/null || true

# ------------------------------------------------------------------- model
# bandit.onnx (fp32, required) and its fp16 variants (the engine times them
# on the graphics card and keeps the fastest; without them it uses fp32).
for m in bandit.onnx bandit-fp16.onnx bandit-fp16-gru32.onnx; do
    local_model=""
    if [ -n "${BANDIT_ONNX:-}" ]; then
        if [ "$m" = bandit.onnx ]; then local_model="$BANDIT_ONNX"; else local_model="$(dirname "$BANDIT_ONNX")/$m"; fi
    fi
    if [ -n "$local_model" ] && [ -f "$local_model" ]; then
        cp "$local_model" "$DEST/$m"
        continue
    fi
    cached="$CACHE_DIR/${m%.onnx}-$MODEL_RELEASE.onnx"
    if [ ! -f "$cached" ]; then
        echo ">>> Downloading the separation model $m ($MODEL_RELEASE, 75 to 150 MB)..."
        got=false
        for url in $MODEL_URLS; do
            if curl -fL --retry 3 -o "$cached.part" "$url/$m" \
                && curl -fsSL --retry 3 -o "$cached.sha256" "$url/$m.sha256"; then
                got=true; break
            fi
            rm -f "$cached.part" "$cached.sha256"
        done
        if [ "$got" != true ]; then
            [ "$m" = bandit.onnx ] && die "the model could not be downloaded from $MODEL_URLS"
            echo "Warning: $m could not be downloaded: the engine will only compute in fp32." >&2
            continue
        fi
        [ "$(cut -d' ' -f1 < "$cached.sha256")" = "$(sha "$cached.part")" ] || { rm -f "$cached.part"; die "the checksum of the downloaded model $m does not match"; }
        mv "$cached.part" "$cached"
    fi
    cp "$cached" "$DEST/$m"
done

echo ">>> Runtime ready in $DEST:"
ls -la "$DEST"
