#!/usr/bin/env bash
# Prints a release's notes for the Release workflow: the text in RELEASE_NOTES when it has any, else the version's
# “## <version>” section of CHANGELOG.md, then how to pull the image. Fails when neither has any text.
#
#   scripts/release-notes.sh 0.1.0 > notes.md
set -euo pipefail

version=${1:?usage: scripts/release-notes.sh <version>}
notes=${RELEASE_NOTES:-}

if [[ -z ${notes//[[:space:]]/} ]]; then
  # The lines after the heading, up to the next “## ”, without the blank lines around them.
  notes=$(awk -v heading="## $version" '
    { line = $0; sub(/[ \t\r]+$/, "", line) }
    inside && /^## / { exit }
    inside { print }
    line == heading { inside = 1 }
  ' CHANGELOG.md | sed -e '/./,$!d')
fi

if [[ -z ${notes//[[:space:]]/} ]]; then
  # shellcheck disable=SC1111 # the curly quotes are text, not shell quoting
  echo "::error::No notes for ${version}: fill its “## ${version}” section in CHANGELOG.md or the changelog field" >&2
  exit 1
fi

# shellcheck disable=SC2016 # the backticks are Markdown
printf '%s\n\n```sh\ndocker pull ghcr.io/mairwunnx/sentinela:%s\n```\n' "$notes" "$version"
