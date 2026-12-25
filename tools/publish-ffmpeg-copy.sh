#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
#
# publish-ffmpeg-copy.sh - keeps our own copy of the ffmpeg builds we ship, in
# the release ffmpeg-n8.1-lgpl of this repository; run by the CI on a push to
# main, it does nothing once that release exists. The build scripts
# (linux/build-appimage.sh, windows/tools/fetch-runtime.sh) take ffmpeg there
# when BtbN's "latest" release cannot be downloaded, which happens.
#
# Needs: GH_TOKEN, GITHUB_REPOSITORY, curl, tar, python3

set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
tag="ffmpeg-n8.1-lgpl"
base="https://github.com/BtbN/FFmpeg-Builds/releases/download/latest"
files=(ffmpeg-n8.1-latest-linux64-lgpl-8.1.tar.xz ffmpeg-n8.1-latest-win64-lgpl-shared-8.1.zip)

if gh api "repos/$GITHUB_REPOSITORY/releases/tags/$tag" > /dev/null 2>&1; then
    echo "Release $tag already exists."
    exit 0
fi

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
cd "$work"
for f in all.sha256 "${files[@]}"; do
    name="$f"; [ "$f" = all.sha256 ] && name=checksums.sha256
    if ! curl -fsSL --retry 3 -o "$f" "$base/$name"; then
        # Not an error of ours: the next push to main tries again.
        echo "::warning::BtbN's $name cannot be downloaded: our copy of ffmpeg is not published this time."
        exit 0
    fi
done
for f in "${files[@]}"; do
    awk -v n="$f" '$2 == n' all.sha256
done > checksums.sha256
[ "$(wc -l < checksums.sha256)" -eq "${#files[@]}" ] || { echo "error: a file is not listed by BtbN" >&2; exit 1; }
sha256sum -c checksums.sha256

mkdir content
tar -xJf "${files[0]}" -C content
python3 -I -c 'import sys, zipfile; zipfile.ZipFile(sys.argv[1]).extractall(sys.argv[2])' "${files[1]}" content
"$root/tools/check-no-dvdcss.sh" content

gh release create "$tag" "${files[@]}" checksums.sha256 --repo "$GITHUB_REPOSITORY" --latest=false \
    --title "ffmpeg 8.1 (LGPL builds by BtbN)" \
    --notes "Unmodified copy of two LGPL builds of [ffmpeg](https://ffmpeg.org/) 8.1 made by [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds), without libdvdcss. The build scripts of Boost voices 5.1 use it when BtbN's files cannot be downloaded. The program releases already contain ffmpeg: there is nothing to download here to use the program."
