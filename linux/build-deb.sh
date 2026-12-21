#!/bin/bash
set -euo pipefail
trap 'echo "Error: the script stopped at line $LINENO (command: $BASH_COMMAND)." >&2' ERR

# ====================== CONFIGURATION ======================
PACKAGE_NAME="boost-voices"
MAINTAINER="Gilles MAGNEVILLE <gilles@magneville.fr>"
DESCRIPTION="Clearer dialogue in 5.1 film soundtracks (AI voice separation, EQ, ducking, adjustable levels)"
URL="https://github.com/gillesmagneville/boost-voices-5.1"
PROJECT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# The root of the repository: VERSION and the icon, shared with Windows.
REPO_DIR="$(cd "$PROJECT_DIR/.." && pwd)"
BUILD_DIR="${DEB_BUILD_DIR:-$HOME/deb-build/$PACKAGE_NAME}"
VERSION_FILE="$REPO_DIR/VERSION"
# ===========================================================

show_help() {
    cat << EOF
Usage: ./build-deb.sh [options]

Builds the Debian package of Boost voices 5.1:

    ${PACKAGE_NAME}_<version>_amd64.deb

The package contains the program, the separation model (bandit.onnx and its fp16 variants), ONNX
Runtime with CUDA 12, the manuals, the icon and the menu entry. ffmpeg and
GTK 4 come from the distribution (declared dependencies).

OPTIONS:
  --major               Bump the major number         (e.g. 1.2.3 → 2.0.0)
  --minor               Bump the minor number         (e.g. 1.2.3 → 1.3.0)
  --patch               Bump the patch number         (e.g. 1.2.3 → 1.2.4)
  --no-version-change   Rebuild the package without changing the version
  --yes, -y             Do not ask for confirmation (for scripts and CI)
  --clean               Clean the build folder and delete every .deb
  --help, -h            Show this help

Without an argument → interactive mode (asks major / minor / patch / no-version-change)

PREREQUISITES (Debian / Ubuntu):
  sudo apt install cargo libgtk-4-dev curl python3 ruby
  gem install --user-install fpm

ENVIRONMENT VARIABLES:
  BANDIT_ONNX      Model to ship (otherwise model/bandit.onnx, otherwise it is
                   downloaded from the "model-bandit-plus-v3" release)
  DEB_BUILD_DIR    Working folder (default: ~/deb-build/boost-voices)
EOF
}

INCREMENT=""
NO_VERSION_CHANGE=false
CLEAN=false
ASSUME_YES=false

while [[ $# -gt 0 ]]; do
    case $1 in
        --major)              INCREMENT="major"; shift ;;
        --minor)              INCREMENT="minor"; shift ;;
        --patch)              INCREMENT="patch"; shift ;;
        --no-version-change)  NO_VERSION_CHANGE=true; shift ;;
        --yes|-y)             ASSUME_YES=true; shift ;;
        --clean)              CLEAN=true; shift ;;
        --help|-h)            show_help; exit 0 ;;
        *)
            echo "Unknown option: $1"
            show_help
            exit 1
            ;;
    esac
done

# === Clean mode ===
if [ "$CLEAN" = true ]; then
    echo ">>> Cleaning the build folder..."
    rm -rf "$BUILD_DIR"
    echo ">>> Deleting the existing .deb packages..."
    rm -f "$PROJECT_DIR"/*.deb
    echo ">>> Cleaning done."
    exit 0
fi

# === Checking the tools ===
missing=()
for tool in fpm cargo curl python3 sha256sum; do
    command -v "$tool" > /dev/null 2>&1 || missing+=("$tool")
done
if [ "${#missing[@]}" -gt 0 ]; then
    echo "Error: missing tool(s): ${missing[*]}"
    echo "On Debian/Ubuntu: sudo apt install cargo libgtk-4-dev curl python3 ruby"
    echo "then: gem install --user-install fpm"
    exit 1
fi

# shellcheck source=packaging/common.sh
source "$PROJECT_DIR/packaging/common.sh"

# === Reading the current version ===
if [ -f "$VERSION_FILE" ]; then
    CURRENT_VERSION=$(tr -d '[:space:]' < "$VERSION_FILE")
else
    CURRENT_VERSION="0.1.0"
fi

IFS='.' read -r MAJOR MINOR PATCH <<< "$CURRENT_VERSION"
MAJOR=${MAJOR:-0}
MINOR=${MINOR:-0}
PATCH=${PATCH:-0}

# === Interactive mode if no argument ===
if [ -z "$INCREMENT" ] && [ "$NO_VERSION_CHANGE" = false ]; then
    echo ""
    echo "Current version: $CURRENT_VERSION"
    echo ""
    echo "What do you want to do?"
    echo "  1) major              (→ $((MAJOR+1)).0.0)"
    echo "  2) minor              (→ $MAJOR.$((MINOR+1)).0)"
    echo "  3) patch              (→ $MAJOR.$MINOR.$((PATCH+1)))"
    echo "  4) no-version-change  (rebuild as $CURRENT_VERSION)"
    echo ""
    read -r -p "Your choice [1/2/3/4]: " CHOICE

    case $CHOICE in
        1) INCREMENT="major" ;;
        2) INCREMENT="minor" ;;
        3) INCREMENT="patch" ;;
        4) NO_VERSION_CHANGE=true ;;
        *)
            echo "Invalid choice. Cancelled."
            exit 1
            ;;
    esac
fi

# === Computing the new version ===
if [ "$NO_VERSION_CHANGE" = true ]; then
    NEW_VERSION="$CURRENT_VERSION"
else
    case $INCREMENT in
        major) MAJOR=$((MAJOR + 1)); MINOR=0; PATCH=0 ;;
        minor) MINOR=$((MINOR + 1)); PATCH=0 ;;
        patch) PATCH=$((PATCH + 1)) ;;
    esac
    NEW_VERSION="${MAJOR}.${MINOR}.${PATCH}"
fi

# === Asking for confirmation ===
echo ""
echo "========================================"
if [ "$NO_VERSION_CHANGE" = true ]; then
    echo "  Mode           : Rebuild without changing the version"
    echo "  Version        : $NEW_VERSION"
else
    echo "  Current version : $CURRENT_VERSION"
    echo "  New version     : $NEW_VERSION"
fi
echo "========================================"
echo ""
if [ "$ASSUME_YES" = false ]; then
    read -r -p "Build the package in version $NEW_VERSION? [y/N] " CONFIRM
    if [[ ! "$CONFIRM" =~ ^[yY]$ ]]; then
        echo "Build cancelled. No file was modified."
        exit 0
    fi
fi

# === From here on, the build is confirmed ===
DEB_FILE="$PROJECT_DIR/${PACKAGE_NAME}_${NEW_VERSION}_amd64.deb"

echo ""
echo "========================================"
echo " Building the package $PACKAGE_NAME v$NEW_VERSION"
echo "========================================"

# The program carries its version: it is compiled with NEW_VERSION even
# though the VERSION file is only updated after a successful build.
build_binary "$NEW_VERSION"

rm -rf "$BUILD_DIR"
LIB_DIR="$BUILD_DIR/usr/lib/$PACKAGE_NAME"
SHARE_DIR="$BUILD_DIR/usr/share/$PACKAGE_NAME"
DOC_DIR="$BUILD_DIR/usr/share/doc/$PACKAGE_NAME"
mkdir -p "$BUILD_DIR/usr/bin" "$LIB_DIR" "$SHARE_DIR/docs" "$DOC_DIR" \
         "$BUILD_DIR/usr/share/applications" "$BUILD_DIR/usr/share/metainfo"

echo ">>> Copying the program..."
cp "$PROJECT_DIR/target/release/$PACKAGE_NAME" "$LIB_DIR/"
ln -s "../lib/$PACKAGE_NAME/$PACKAGE_NAME" "$BUILD_DIR/usr/bin/$PACKAGE_NAME"
echo "$NEW_VERSION" > "$SHARE_DIR/VERSION"

echo ">>> Separation model..."
get_models "$LIB_DIR"

echo ">>> ONNX Runtime $ORT_GPU_VERSION (CUDA 12)..."
get_ort "$LIB_DIR"

# The four manuals (French: boost-voices-manual.html; English, German,
# Spanish: boost-voices-manual.<language>.html). The "Help" tab opens the one
# of the interface language.
MANUALS=0
for manual in "$PROJECT_DIR"/docs/boost-voices-manual*.html; do
    if [ -f "$manual" ]; then
        cp "$manual" "$SHARE_DIR/docs/"
        MANUALS=$((MANUALS + 1))
    fi
done
if [ "$MANUALS" -eq 0 ]; then
    echo "Warning: no manual (docs/boost-voices-manual*.html) found - the package will be built without a manual." >&2
fi

# The project documentation (root of the repository), in both languages (English by default, French
# in the .fr.md files). The code of conduct (Contributor Covenant 3.0) is
# under CC-BY-SA-4.0, the model and ONNX Runtime under MIT, hence the license
# expression given to fpm below.
for doc in README.md README.fr.md CHANGELOG.md CHANGELOG.fr.md CODE_OF_CONDUCT.md CODE_OF_CONDUCT.fr.md \
           SECURITY.md SECURITY.fr.md LICENSE; do
    if [ -f "$REPO_DIR/$doc" ]; then
        cp "$REPO_DIR/$doc" "$DOC_DIR/"
    fi
done
cp "$PROJECT_DIR/debian/copyright" "$DOC_DIR/copyright"

echo ">>> Icon, menu entry and AppStream metadata..."
cp -r "$REPO_DIR/assets/icons" "$BUILD_DIR/usr/share/"
cp "$PROJECT_DIR/packaging/$PACKAGE_NAME.desktop" "$BUILD_DIR/usr/share/applications/"
cp "$PROJECT_DIR/metainfo/$PACKAGE_NAME.metainfo.xml" "$BUILD_DIR/usr/share/metainfo/"

# === Normalizing the permissions ===
# cp applies the umask of the build machine: correct permissions are forced
# here, whatever that umask is.
echo ">>> Normalizing permissions..."
find "$BUILD_DIR" -type d -exec chmod 755 {} +
find "$BUILD_DIR" -type f -exec chmod 644 {} +
chmod 755 "$LIB_DIR/$PACKAGE_NAME" "$LIB_DIR"/libonnxruntime*.so*

echo ">>> Creating the .deb package..."
rm -f "$PROJECT_DIR"/*.deb
# fpm never runs a DEBIAN/ folder: the maintainer scripts are declared with
# --after-install / --after-remove.
fpm -s dir -t deb \
    -n "$PACKAGE_NAME" \
    -v "$NEW_VERSION" \
    -a amd64 \
    -p "$DEB_FILE" \
    --license "GPL-3.0-only AND MIT AND CC-BY-SA-4.0" \
    --maintainer "$MAINTAINER" \
    --vendor "Gilles MAGNEVILLE" \
    --description "$DESCRIPTION" \
    --url "$URL" \
    --category sound \
    --depends ffmpeg \
    --depends libgtk-4-1 \
    --deb-no-default-config-files \
    --after-install "$PROJECT_DIR/debian/postinst" \
    --after-remove "$PROJECT_DIR/debian/postrm" \
    -C "$BUILD_DIR" \
    usr/ > /dev/null

echo ""
echo "Package generated:"
ls -lh "$DEB_FILE" | awk '{print "   " $5 "  " $NF}'

# The project's VERSION file is only updated here, once the .deb has really
# been built.
if [ "$NO_VERSION_CHANGE" = true ]; then
    echo "   Version unchanged: $NEW_VERSION"
else
    echo "$NEW_VERSION" > "$VERSION_FILE"
    echo "   Version recorded: $NEW_VERSION"
fi
