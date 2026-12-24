#!/bin/bash
set -euo pipefail
# With "set -e" a failing command stops the script; without this message the
# stop would be silent, and the user could not tell where it happened.
trap 'echo "Error: the script stopped at line $LINENO (command: $BASH_COMMAND)." >&2' ERR

# ====================== CONFIGURATION ======================
PACKAGE_NAME="boost-voices"
PROJECT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# The root of the repository: VERSION and the icon, shared with Windows.
REPO_DIR="$(cd "$PROJECT_DIR/.." && pwd)"
VERSION_FILE="$REPO_DIR/VERSION"
ARCH="$(uname -m)"
# Working folder (outside the repository): AppDir, downloaded tools.
BUILD_DIR="${APPIMAGE_BUILD_DIR:-$HOME/appimage-build/$PACKAGE_NAME}"

# quick-sharun: the tool of the "Anylinux-AppImages" ecosystem
# (https://github.com/pkgforge-dev/Anylinux-AppImages) that bundles the
# libraries GTK 4 needs - glibc included, which makes the AppImage
# independent of the distribution that runs it - then assembles the
# .AppImage file. It is downloaded from a fixed commit of the project and its
# SHA-256 checksum is verified (same version as in planche-contact-linux).
QUICK_SHARUN_URL="${QUICK_SHARUN_URL:-https://raw.githubusercontent.com/pkgforge-dev/Anylinux-AppImages/c667d37d4bb827d51cf7dca7d5a314b13aefae24/useful-tools/quick-sharun.sh}"
QUICK_SHARUN_SHA256="${QUICK_SHARUN_SHA256:-4a99974f361fd3fb6367c8b6b054d8ee97b03710df8a029fa6e59af7ff5844b0}"

# ffmpeg: static build of the 8.1 branch by BtbN
# (https://github.com/BtbN/FFmpeg-Builds), checked against the checksum list
# published with it. It only needs glibc 2.28 or later.
FFMPEG_BUILD="${FFMPEG_BUILD:-ffmpeg-n8.1-latest-linux64-gpl-8.1}"
FFMPEG_BASE="${FFMPEG_BASE:-https://github.com/BtbN/FFmpeg-Builds/releases/download/latest}"
# When BtbN's files cannot be downloaded (their "latest" release is sometimes
# missing), the same ffmpeg 8.1 is taken from our AppImage 1.4.1.
FFMPEG_FALLBACK_URL="https://github.com/gillesmagneville/boost-voices-5.1/releases/download/v1.4.1/Boost-voices-1.4.1-x86_64.AppImage"
FFMPEG_FALLBACK_SHA256="db9345db109784079964392fd8f670bd94312f41b0d57abaeb41636d0af5c7b2"
# ===========================================================

show_help() {
    cat << EOF
Usage: ./build-appimage.sh [options]

Builds the Boost voices 5.1 AppImage (a single executable file, with GTK 4,
ffmpeg, ONNX Runtime and the separation model bundled) and its SHA-256
checksum:

    Boost-voices-<version>-${ARCH}.AppImage
    Boost-voices-<version>-${ARCH}.AppImage.sha256

The version is the one in the VERSION file (run ./build-deb.sh first to bump
it, if needed: both packages then carry the same number).

OPTIONS:
  --test       After the build, checks the AppImage: command line (real
               processing of a short test film) then, if xvfb-run is
               installed, starts the graphical interface
  --clean      Deletes the working folder and the generated AppImages
  --help, -h   Show this help

PREREQUISITES (Debian / Ubuntu):
  sudo apt install cargo libgtk-4-dev patchelf binutils curl python3 strace
  # + ffmpeg and xvfb for --test

ENVIRONMENT VARIABLES:
  APPIMAGE_BUILD_DIR   Working folder (default: ~/appimage-build/boost-voices)
  BANDIT_ONNX          Model to ship (otherwise model/bandit.onnx, otherwise
                       downloaded from the "model-bandit-plus-v3" release)
  FFMPEG_BUILD         BtbN build of ffmpeg to bundle
  QUICK_SHARUN_URL     Address of quick-sharun
  QUICK_SHARUN_SHA256  Expected checksum of that script
EOF
}

RUN_TEST=false
CLEAN=false

while [[ $# -gt 0 ]]; do
    case $1 in
        --test)      RUN_TEST=true; shift ;;
        --clean)     CLEAN=true; shift ;;
        --help|-h)   show_help; exit 0 ;;
        *)
            echo "Unknown option: $1"
            show_help
            exit 1
            ;;
    esac
done

run_test() {
    local image="$1" work
    work="$(mktemp -d)"
    echo ">>> Checking $(basename "$image")..."
    export APPIMAGE_EXTRACT_AND_RUN=1
    local ok=true

    # 1. Command line: a 20-second 5.1 film (a voice-like tone in the
    # Centre, noise elsewhere), processed for real with the bundled
    # ffmpeg, model and ONNX Runtime (on the processor).
    if command -v ffmpeg > /dev/null 2>&1; then
        ffmpeg -v error -f lavfi -i "sine=f=220:d=20" -f lavfi -i "anoisesrc=d=20:a=0.05" \
            -filter_complex "[0:a][1:a]amerge,pan=5.1|FL=c1|FR=c1|FC=c0|LFE=c1|BL=c1|BR=c1[a]" \
            -map "[a]" -c:a ac3 -b:a 448k "$work/test.mka"
        if HOME="$work" "$image" --cli "$work/test.mka" --cpu --out "$work/out.mkv" --language en \
                > "$work/cli.log" 2>&1 && [ -s "$work/out.mkv" ]; then
            echo "    [OK] command line: test film processed"
        else
            echo "    [FAIL] command line (log: $work/cli.log)"
            ok=false
        fi
    else
        echo "    [--] command line not tested (ffmpeg missing to create the test film)"
    fi

    # 2. Graphical interface: must still be running after 15 seconds.
    if command -v xvfb-run > /dev/null 2>&1; then
        local gui_pid gui_status=0 i
        mkdir -p "$work/tmp"
        HOME="$work" TMPDIR="$work/tmp" setsid xvfb-run -a "$image" < /dev/null > "$work/gui.log" 2>&1 &
        gui_pid=$!
        for i in $(seq 1 15); do
            sleep 1
            kill -0 "$gui_pid" 2> /dev/null || break
        done
        if kill -0 "$gui_pid" 2> /dev/null; then
            kill -TERM -- "-$gui_pid" 2> /dev/null || true
            for i in 1 2 3 4 5; do
                kill -0 "$gui_pid" 2> /dev/null || break
                sleep 1
            done
            kill -KILL -- "-$gui_pid" 2> /dev/null || true
            wait "$gui_pid" 2> /dev/null || true
            echo "    [OK] graphical interface: starts and stays open"
        else
            wait "$gui_pid" 2> /dev/null || gui_status=$?
            echo "    [FAIL] graphical interface: the program stopped by itself (code $gui_status, log: $work/gui.log)"
            ok=false
        fi
    else
        echo "    [--] graphical interface not tested (xvfb-run missing: sudo apt install xvfb)"
    fi

    if [ "$ok" = true ]; then
        rm -rf "$work"
    else
        echo "    Test files kept in $work"
        return 1
    fi
}

# === Clean mode ===
if [ "$CLEAN" = true ]; then
    echo ">>> Cleaning the working folder ($BUILD_DIR)..."
    rm -rf "$BUILD_DIR"
    echo ">>> Deleting the generated AppImages and checksums..."
    rm -f "$PROJECT_DIR"/*.AppImage "$PROJECT_DIR"/*.AppImage.sha256
    echo ">>> Cleaning done."
    exit 0
fi

# === Checking the tools ===
missing=()
for tool in cargo patchelf strings curl sha256sum tar xz python3; do
    command -v "$tool" > /dev/null 2>&1 || missing+=("$tool")
done
if [ "${#missing[@]}" -gt 0 ]; then
    echo "Error: missing tool(s): ${missing[*]}"
    echo "On Debian/Ubuntu: sudo apt install cargo libgtk-4-dev patchelf binutils curl xz-utils python3"
    exit 1
fi

# shellcheck source=packaging/common.sh
source "$PROJECT_DIR/packaging/common.sh"

if [ -f "$VERSION_FILE" ]; then
    VERSION="$(tr -d '[:space:]' < "$VERSION_FILE")"
else
    VERSION="0.1.0"
fi

APPIMAGE_NAME="Boost-voices-${VERSION}-${ARCH}.AppImage"
APPDIR="$BUILD_DIR/AppDir"
SHARE_DIR="$APPDIR/share/$PACKAGE_NAME"
OUT_DIR="$BUILD_DIR/dist"

echo ""
echo "========================================"
echo " AppImage $PACKAGE_NAME v$VERSION ($ARCH)"
echo " Working folder: $BUILD_DIR"
echo "========================================"
echo ""

build_binary "$VERSION"

rm -rf "$BUILD_DIR"
mkdir -p "$SHARE_DIR/lib" "$SHARE_DIR/bin" "$SHARE_DIR/docs" "$OUT_DIR" "$BUILD_DIR/tmp"

# === 1. Resources: model, ONNX Runtime, ffmpeg, manuals ===
echo ">>> Separation model..."
get_models "$SHARE_DIR"
echo ">>> ONNX Runtime $ORT_GPU_VERSION (CUDA 12)..."
get_ort "$SHARE_DIR/lib"

echo ">>> ffmpeg ($FFMPEG_BUILD)..."
mkdir -p "$CACHE_DIR"
FF_ARCHIVE="$CACHE_DIR/$FFMPEG_BUILD.tar.xz"
FF_SOURCE=btbn
if [ ! -f "$FF_ARCHIVE" ]; then
    if ! curl -fsSL --retry 3 -o "$FF_ARCHIVE.part" "$FFMPEG_BASE/$FFMPEG_BUILD.tar.xz" \
        || ! curl -fsSL --retry 3 -o "$FF_ARCHIVE.sums" "$FFMPEG_BASE/checksums.sha256"; then
        rm -f "$FF_ARCHIVE.part"
        FF_SOURCE=fallback
    fi
fi
if [ "$FF_SOURCE" = btbn ] && [ ! -f "$FF_ARCHIVE" ]; then
    expected="$(awk -v n="$FFMPEG_BUILD.tar.xz" '$2 == n { print $1 }' "$FF_ARCHIVE.sums")"
    if [ -z "$expected" ] || [ "$expected" != "$(sha256sum "$FF_ARCHIVE.part" | cut -d' ' -f1)" ]; then
        rm -f "$FF_ARCHIVE.part"
        echo "Error: the checksum of the downloaded ffmpeg does not match the one published by BtbN."
        exit 1
    fi
    mv "$FF_ARCHIVE.part" "$FF_ARCHIVE"
fi
if [ "$FF_SOURCE" = btbn ]; then
    tar -xJf "$FF_ARCHIVE" -C "$BUILD_DIR/tmp"
    cp "$BUILD_DIR/tmp/$FFMPEG_BUILD"/bin/{ffmpeg,ffprobe,ffplay} "$SHARE_DIR/bin/"
    cp "$BUILD_DIR/tmp/$FFMPEG_BUILD/LICENSE.txt" "$SHARE_DIR/bin/FFMPEG-LICENSE.txt" 2> /dev/null || true
    rm -rf "$BUILD_DIR/tmp/$FFMPEG_BUILD"
else
    echo "    BtbN's build cannot be downloaded: taking the ffmpeg of $(basename "$FFMPEG_FALLBACK_URL")."
    FF_OLD="$CACHE_DIR/$(basename "$FFMPEG_FALLBACK_URL")"
    if [ ! -f "$FF_OLD" ]; then
        curl -fsSL --retry 3 -o "$FF_OLD.part" "$FFMPEG_FALLBACK_URL"
        if [ "$(sha256sum "$FF_OLD.part" | cut -d' ' -f1)" != "$FFMPEG_FALLBACK_SHA256" ]; then
            rm -f "$FF_OLD.part"
            echo "Error: the checksum of $(basename "$FFMPEG_FALLBACK_URL") is not the expected one."
            exit 1
        fi
        mv "$FF_OLD.part" "$FF_OLD"
    fi
    chmod +x "$FF_OLD"
    mkdir -p "$BUILD_DIR/tmp/old"
    (cd "$BUILD_DIR/tmp/old" && "$FF_OLD" --appimage-extract > /dev/null)
    cp "$BUILD_DIR"/tmp/old/AppDir/share/boost-voices/bin/{ffmpeg,ffprobe,ffplay,FFMPEG-LICENSE.txt} "$SHARE_DIR/bin/"
    rm -rf "$BUILD_DIR/tmp/old"
fi

cp "$PROJECT_DIR"/docs/boost-voices-manual*.html "$SHARE_DIR/docs/"
for extra in LICENSE CODE_OF_CONDUCT.md CODE_OF_CONDUCT.fr.md; do
    if [ -f "$PROJECT_DIR/$extra" ]; then
        cp "$PROJECT_DIR/$extra" "$SHARE_DIR/"
    fi
done
echo "$VERSION" > "$SHARE_DIR/VERSION"

# === 2. Icon and metadata ===
mkdir -p "$APPDIR/share/icons" "$APPDIR/share/metainfo"
cp -r "$REPO_DIR/assets/icons/hicolor" "$APPDIR/share/icons/"
cp "$PROJECT_DIR/metainfo/$PACKAGE_NAME.metainfo.xml" "$APPDIR/share/metainfo/"
cp "$PROJECT_DIR/packaging/$PACKAGE_NAME.desktop" "$BUILD_DIR/$PACKAGE_NAME.desktop"
cp "$REPO_DIR/assets/icons/hicolor/256x256/apps/$PACKAGE_NAME.png" "$BUILD_DIR/$PACKAGE_NAME.png"

# === 3. quick-sharun: libraries, glibc, GTK 4, assembly ===
echo ">>> Downloading quick-sharun (checksum verification)..."
QUICK_SHARUN="$BUILD_DIR/quick-sharun.sh"
if ! curl -fsSL "$QUICK_SHARUN_URL" -o "$QUICK_SHARUN"; then
    echo "Error: quick-sharun could not be downloaded from:"
    echo "  $QUICK_SHARUN_URL"
    exit 1
fi
if ! echo "$QUICK_SHARUN_SHA256  $QUICK_SHARUN" | sha256sum -c - > /dev/null 2>&1; then
    echo "Error: the checksum of quick-sharun does not match the expected one."
    echo "  expected: $QUICK_SHARUN_SHA256"
    echo "  obtained: $(sha256sum "$QUICK_SHARUN" | cut -d' ' -f1)"
    exit 1
fi

# ONNX Runtime is loaded at run time (dlopen): its own dependencies are
# invisible to the analysis of the program, so they are named here.
find_lib() {
    ldconfig -p 2> /dev/null | awk -v n="$1" '$1 == n && !found { print $NF; found = 1 }'
}
EXTRA_LIBS=()
for lib in libstdc++.so.6 libgcc_s.so.1 libanl.so.1; do
    path="$(find_lib "$lib")"
    if [ -n "$path" ]; then
        EXTRA_LIBS+=("$path")
    fi
done

echo ">>> Bundling the libraries and assembling the AppImage (a few minutes)..."
QS_LOG="$BUILD_DIR/quick-sharun.log"
if ! (
    cd "$BUILD_DIR"
    export TMPDIR="$BUILD_DIR/tmp"
    export APPDIR OUTPATH="$OUT_DIR" OUTNAME="$APPIMAGE_NAME"
    export MAIN_BIN="$PACKAGE_NAME"
    export DESKTOP="$BUILD_DIR/$PACKAGE_NAME.desktop" ICON="$BUILD_DIR/$PACKAGE_NAME.png"
    export DEPLOY_GTK=1
    # GTK software rendering: no OpenGL / Vulkan driver of the machine is
    # needed (see planche-contact-linux for the details).
    export ALWAYS_SOFTWARE=1
    export ANYLINUX_DO_NOT_LOAD_LIBS='libEGL*:libGL.so*:libGLdispatch*:libgbm*'
    export STRACE_MODE=0
    export OUTPUT_APPIMAGE=1
    # Never copy /usr/share/boost-voices of this machine (installed .deb).
    export DEPLOY_DATADIR=0
    export DEPLOY_GSTREAMER=0
    sh "$QUICK_SHARUN" "$PROJECT_DIR/target/release/$PACKAGE_NAME" ${EXTRA_LIBS[@]+"${EXTRA_LIBS[@]}"}
) > "$QS_LOG" 2>&1; then
    echo "Error: quick-sharun failed. End of the log ($QS_LOG):"
    tail -n 25 "$QS_LOG" | sed 's/^/  /'
    exit 1
fi

if [ ! -f "$OUT_DIR/$APPIMAGE_NAME" ]; then
    echo "Error: $APPIMAGE_NAME was not produced (see $QS_LOG)."
    exit 1
fi

# === 4. Delivery: the AppImage and its checksum, at the project root ===
rm -f "$PROJECT_DIR"/*.AppImage "$PROJECT_DIR"/*.AppImage.sha256
cp "$OUT_DIR/$APPIMAGE_NAME" "$PROJECT_DIR/$APPIMAGE_NAME"
chmod +x "$PROJECT_DIR/$APPIMAGE_NAME"
(cd "$PROJECT_DIR" && sha256sum "$APPIMAGE_NAME" > "$APPIMAGE_NAME.sha256")

echo ""
echo "AppImage generated:"
ls -lh "$PROJECT_DIR/$APPIMAGE_NAME" | awk '{print "   " $5 "  " $NF}'
echo "   $(cat "$PROJECT_DIR/$APPIMAGE_NAME.sha256")"

# === 5. Optional check ===
if [ "$RUN_TEST" = true ]; then
    echo ""
    run_test "$PROJECT_DIR/$APPIMAGE_NAME"
fi
