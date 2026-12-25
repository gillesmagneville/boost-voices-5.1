#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
#
# publish-release.sh - publishes the release vVERSION with the given files;
# run by the CI after the merge of a "release: X.Y.Z" pull request, once
# everything is built and tested (see tools/is-release-merge.sh).
#
#   - vVERSION is already published: nothing is changed;
#   - the tag vVERSION exists on another commit (a release that was deleted):
#     error, since a version number is never used for two different builds;
#   - otherwise: a draft is made (replacing one left by a former attempt),
#     then published once every file is there. Publishing creates the tag.
#
# If something fails on the way, the release stays a draft, or absent: an
# incomplete release is never public.
#
# The notes come from tools/release-notes.sh, which fails if a CHANGELOG
# section is missing.
#
# Usage: tools/publish-release.sh "TITLE" FILE...
# Needs: GH_TOKEN, GITHUB_REPOSITORY, GITHUB_SHA

set -euo pipefail
[ $# -ge 2 ] || { echo "usage: $0 TITLE FILE..." >&2; exit 2; }
title="$1"; shift
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
version="$(tr -d '[:space:]' < "$root/VERSION")"
tag="v$version"
repo="repos/$GITHUB_REPOSITORY"

for f in "$@"; do
    [ -s "$f" ] || { echo "error: $f is missing or empty" >&2; exit 1; }
done

notes="$(mktemp)"
trap 'rm -f "$notes"' EXIT
bash "$root/tools/release-notes.sh" "$version" > "$notes"

# Drafts are not found by tag name (their tag does not exist yet): look for
# the release in the list, drafts included.
existing="$(gh api "$repo/releases?per_page=100" \
    --jq ".[] | select(.tag_name == \"$tag\") | \"\(.id) \(.draft)\"")"
if grep -q ' false$' <<< "$existing"; then
    echo "Release $tag is already published: nothing to do."
    exit 0
fi

tagged="$(gh api "$repo/git/matching-refs/tags/$tag" \
    --jq ".[] | select(.ref == \"refs/tags/$tag\") | .object.sha")"
if [ -n "$tagged" ] && [ "$tagged" != "$GITHUB_SHA" ]; then
    echo "error: the tag $tag already exists on $tagged: publish this build under a new version number" >&2
    exit 1
fi

while read -r id _; do
    [ -n "$id" ] || continue
    echo "Replacing the draft release $tag left by a former attempt."
    gh api -X DELETE "$repo/releases/$id" > /dev/null
done <<< "$existing"

gh release create "$tag" "$@" --draft --target "$GITHUB_SHA" \
    --title "$title $tag" --notes-file "$notes"

# The new draft can take a few seconds to show in the list.
id=""; count=0
for _ in 1 2 3 4 5; do
    read -r id count <<< "$(gh api "$repo/releases?per_page=100" \
        --jq ".[] | select(.tag_name == \"$tag\" and .draft) | \"\(.id) \([.assets[] | select(.state == \"uploaded\")] | length)\"")"
    [ "${count:-0}" -ne $# ] || break
    sleep 3
done
if [ "${count:-0}" -ne $# ]; then
    echo "error: ${count:-0} file(s) in the draft $tag instead of $#: not published" >&2
    exit 1
fi
gh api -X PATCH "$repo/releases/$id" -F draft=false -f make_latest=true > /dev/null
echo "Release $tag published: https://github.com/$GITHUB_REPOSITORY/releases/tag/$tag"
