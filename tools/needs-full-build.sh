#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
#
# needs-full-build.sh - prints "true" if this run of the CI must build and
# test everything, else "false".
#
# Two runs need no build:
#   - a push to main that keeps the same VERSION: it is an ordinary merge,
#     whose pull request was already built and tested, and it publishes
#     nothing;
#   - a pull request that only edits existing .md files: they are only copied
#     into the packages. Adding, removing or renaming one is built, since the
#     packages name some of them.
# Everything else is built: the other pull requests, runs started by hand, and
# the merge of a release, which always raises VERSION (or, failing that, is
# titled "release: ..."). In doubt, the answer is "true".
#
# This does not decide what is published: see tools/is-release-merge.sh.
#
# Usage: tools/needs-full-build.sh
# Needs: GITHUB_EVENT_NAME; for a push, BEFORE (the commit main was on); for a
# pull request, its merge commit checked out with its first parent

set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

if [ "${GITHUB_EVENT_NAME:-}" = pull_request ]; then
    # One line per file: its status (M: edited) and its name.
    if changes="$(git diff --no-renames --name-status HEAD^1 HEAD)" \
        && [ -n "$changes" ] && ! grep -qvP '^M\t.*\.md$' <<< "$changes"; then
        echo false
    else
        echo true
    fi
    exit 0
fi

if [ "${GITHUB_EVENT_NAME:-}" != push ]; then
    echo true
    exit 0
fi

case "$(git log -1 --format=%s)" in
    release:*) echo true; exit 0 ;;
esac

# The checkout of the CI only has the last commit.
before="${BEFORE:-}"
if ! git cat-file -e "$before^{commit}" 2> /dev/null \
    && ! git fetch --quiet --depth=1 origin "$before" 2> /dev/null; then
    echo "The former commit of main cannot be read: everything is built." >&2
    echo true
    exit 0
fi

if git diff --quiet "$before" HEAD -- VERSION; then
    echo false
else
    echo true
fi
