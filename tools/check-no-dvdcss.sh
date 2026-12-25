#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
#
# check-no-dvdcss.sh PATH... - fails if one of the files (or a file of one of
# the folders) contains libdvdcss, the library that decrypts protected DVDs.
# The program must not ship any means of circumventing a protection, as the
# README and the manual state. ffmpeg builds can carry it statically linked,
# under no file name of its own: this looks for the names of its environment
# variables inside the binaries.

set -euo pipefail
[ $# -ge 1 ] || { echo "usage: $0 PATH..." >&2; exit 2; }
for p in "$@"; do
    [ -e "$p" ] || { echo "error: $p does not exist" >&2; exit 2; }
done

status=0
found="$(LC_ALL=C grep -rlaE 'DVDCSS_(METHOD|CACHE)' -- "$@")" || status=$?
# grep: 0 = found, 1 = not found, anything else = it could not read.
if [ "$status" -gt 1 ]; then
    echo "error: some files could not be checked for libdvdcss" >&2
    exit 2
fi
if [ -n "$found" ]; then
    echo "error: libdvdcss (DVD decryption) found in:" >&2
    echo "$found" | sed 's/^/  /' >&2
    exit 1
fi
echo "No libdvdcss in: $*"
