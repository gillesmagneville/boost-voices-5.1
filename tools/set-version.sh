#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
#
# set-version.sh - sets the version of the project everywhere it is written,
# or checks that every place agrees with VERSION.
#
#   VERSION             the reference, for Linux and Windows (also read by
#                       the Windows window and installer)
#   linux/Cargo.toml, linux/Cargo.lock
#                       [package] version and the entry of boost-voices
#   windows/engine/Cargo.toml, windows/Cargo.lock
#                       [package] version and the entry of boost-voices-engine
#   linux/metainfo/boost-voices.metainfo.xml   a <release> entry for the version
#   README.md, README.fr.md   the "Latest release" links
#   CHANGELOG.md, CHANGELOG.fr.md
#                       the [Unreleased] / [Non publié] section becomes the
#                       section of the version (dated today), and a new empty
#                       one is opened above it
#
# Usage: tools/set-version.sh X.Y.Z     (e.g. tools/set-version.sh 1.3.0)
#        tools/set-version.sh --check   (used by the CI on every build)
#
# Nothing is committed: review the change, write the CHANGELOG sections if
# they are still empty, check them with tools/release-notes.sh X.Y.Z, then
# commit on a release/X.Y.Z branch (see CONTRIBUTING.md, "Publishing a
# release").

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
# The Rust packages: Cargo.toml|Cargo.lock|crate.
CRATES="linux/Cargo.toml|linux/Cargo.lock|boost-voices windows/engine/Cargo.toml|windows/Cargo.lock|boost-voices-engine"
METAINFO="linux/metainfo/boost-voices.metainfo.xml"
# The version of the [package] section of a Cargo.toml.
cargo_toml_version() {
    awk '/^\[/ { p = ($0 == "[package]") } p && /^version = / { gsub(/"/, "", $3); print $3; exit }' "$1"
}
# The version of a crate's own entry in a Cargo.lock: lock, crate.
cargo_lock_version() {
    awk -v crate="$2" '$0 == "name = \"" crate "\"" { ours = 1; next }
        ours && /^version = / { gsub(/"/, "", $3); print $3; exit } { ours = 0 }' "$1"
}
# The version of the "Latest release" link of a README.
readme_version() {
    grep -m1 -oE '\*\*(Latest release|Dernière version) ?: \[v[0-9]+\.[0-9]+\.[0-9]+\]' "$1" \
        | grep -oE '[0-9]+\.[0-9]+\.[0-9]+'
}
# The newest <release> of the AppStream metadata.
metainfo_version() {
    grep -m1 -oE '<release version="[^"]+"' "$METAINFO" | cut -d'"' -f2
}
if [ "${1:-}" = "--check" ]; then
    version="$(tr -d '[:space:]' < VERSION)"
    status=0
    check() { # place, value
        if [ "$2" != "$version" ]; then
            echo "error: $1 says '$2', VERSION says '$version' (run tools/set-version.sh $version)" >&2
            status=1
        fi
    }
    for c in $CRATES; do
        IFS='|' read -r toml lock crate <<< "$c"
        check "$toml" "$(cargo_toml_version "$toml")"
        check "$lock ($crate)" "$(cargo_lock_version "$lock" "$crate")"
    done
    check README.md "$(readme_version README.md)"
    check README.fr.md "$(readme_version README.fr.md)"
    check "$METAINFO" "$(metainfo_version)"
    grep -q "^## \[$version\]" CHANGELOG.md || { echo "error: CHANGELOG.md has no section [$version]" >&2; status=1; }
    grep -q "^## \[$version\]" CHANGELOG.fr.md || { echo "error: CHANGELOG.fr.md has no section [$version]" >&2; status=1; }
    [ $status -eq 0 ] && echo "Version $version: every place agrees."
    exit $status
fi

[ $# -eq 1 ] || { echo "usage: $0 X.Y.Z | --check" >&2; exit 2; }
NEW="$1"
[[ "$NEW" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "error: the version must look like 1.2.3" >&2; exit 1; }
OLD="$(tr -d '[:space:]' < VERSION)"
TODAY="$(date +%Y-%m-%d)"
old_re="${OLD//./\\.}"

echo "$NEW" > VERSION

for c in $CRATES; do
    IFS='|' read -r toml lock crate <<< "$c"
    awk -v v="$NEW" '/^\[/ { p = ($0 == "[package]") }
        p && /^version = / { print "version = \"" v "\""; p = 0; next } { print }' \
        "$toml" > "$toml.new" && mv "$toml.new" "$toml"
    awk -v v="$NEW" -v crate="$crate" '$0 == "name = \"" crate "\"" { ours = 1; print; next }
        ours && /^version = / { print "version = \"" v "\""; ours = 0; next } { ours = 0; print }' \
        "$lock" > "$lock.new" && mv "$lock.new" "$lock"
done

# READMEs: only the download lines name the version.
for f in README.md README.fr.md; do
    sed -i -E "/[Bb]oost-voices[-_]$old_re|releases\/(tag|download)\/v$old_re/ s/(^|[^0-9.])$old_re([^0-9]|\$)/\1$NEW\2/g" "$f"
done

# AppStream metadata: the newest release first.
if ! grep -q "<release version=\"$NEW\"" "$METAINFO"; then
    sed -i "0,/^\( *\)<releases>\$/s//&\n\1  <release version=\"$NEW\" date=\"$TODAY\"\/>/" "$METAINFO"
fi
# CHANGELOGs: [Unreleased] becomes the section of the version.
for pair in "CHANGELOG.md|Unreleased" "CHANGELOG.fr.md|Non publié"; do
    f="${pair%%|*}"; label="${pair#*|}"
    if grep -q "^## \[$NEW\]" "$f"; then
        continue
    elif grep -q "^## \[$label\]" "$f"; then
        awk -v label="$label" -v v="$NEW" -v d="$TODAY" '
            !done && $0 == "## [" label "]" { print; print ""; print "## [" v "] - " d; done = 1; next }
            { print }' "$f" > "$f.new" && mv "$f.new" "$f"
    else
        echo "warning: $f has neither a [$label] nor a [$NEW] section: write it by hand" >&2
    fi
done

echo "Version $OLD -> $NEW. Now:"
echo "  - write or check the [$NEW] sections of CHANGELOG.md and CHANGELOG.fr.md;"
echo "  - tools/release-notes.sh $NEW   (the notes of the draft release)"
echo "  - tools/set-version.sh --check"
