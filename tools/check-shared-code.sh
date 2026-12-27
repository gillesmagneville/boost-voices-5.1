#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
#
# check-shared-code.sh - checks that the audio processing is the same on
# Linux and on Windows: the modules below must be identical in linux/src/
# and in windows/engine/src/ (same sound on both systems). Run by the CI on
# every build; a change to one of them is copied to the other.
#
# Usage: tools/check-shared-code.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
status=0
for m in analysis.rs balance.rs dsp.rs ffmpeg.rs format.rs i18n_scan.rs pipeline.rs report.rs separate.rs stft.rs tracks.rs work.rs; do
    if ! cmp -s "$root/linux/src/$m" "$root/windows/engine/src/$m"; then
        echo "error: linux/src/$m and windows/engine/src/$m differ: the audio processing must be the same on both systems" >&2
        diff -u "$root/linux/src/$m" "$root/windows/engine/src/$m" | head -n 40 >&2 || true
        status=1
    fi
done
[ $status -eq 0 ] && echo "The shared audio modules are identical on Linux and Windows."
exit $status
