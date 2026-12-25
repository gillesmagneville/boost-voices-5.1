#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
#
# is-release-merge.sh - prints "true" if the commit GITHUB_SHA of main is the
# merge of a pull request titled "release: X.Y.Z", else "false". Only such a
# merge publishes a release: an ordinary merge never does, even when the
# release of VERSION was deleted.
#
# Fails if the title does not name the version written in VERSION.
#
# Usage: tools/is-release-merge.sh
# Needs: GH_TOKEN, GITHUB_REPOSITORY, GITHUB_SHA

set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
version="$(tr -d '[:space:]' < "$root/VERSION")"

title="$(gh api "repos/$GITHUB_REPOSITORY/commits/$GITHUB_SHA/pulls" \
    --jq ".[] | select(.merged_at != null and .base.ref == \"main\" and .merge_commit_sha == \"$GITHUB_SHA\") | .title")"

case "$title" in
    "release: $version") echo true ;;
    release:*)
        echo "error: the pull request is titled \"$title\", but VERSION is $version" >&2
        exit 1 ;;
    *) echo false ;;
esac
