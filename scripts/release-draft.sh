#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Puts the installers and the source of the libraries inside into a draft release that the
# workflow makes: it is from SANYECHKA DEVELOPMENT and not from one person's account. Nobody sees a
# draft until somebody presses "Publish release".
#   release-draft.sh <folder with installers> <folder with the source of the libraries>
# Needs GH_TOKEN, GITHUB_REPOSITORY and GITHUB_SHA.
set -euo pipefail

installers=$1
sources=$2
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)
tag="v$version"

# One file of each kind, or nothing: a release without one of them would be noticed too late.
files=()
one() {
  local found
  found=$(find "$1" -type f -name "$2" ! -name '*-library-recipes.tar.gz' | sort)
  if [ -z "$found" ] || [ "$(wc -l <<<"$found")" -ne 1 ]; then
    echo "::error::one file $2 was expected, not: ${found:-none}"
    exit 1
  fi
  files+=("$found")
}
one "$installers" "MISH-Effects-$version-macos-arm64.dmg"
one "$installers" "MISH-Effects-$version-macos-x86_64.dmg"
one "$installers" "MISH-Effects-$version-windows-*-setup.exe"
one "$installers" "mish-effects-$version-*.deb"
one "$installers" "mish-effects-$version-*.rpm"
one "$installers" "mish-effects-$version-linux-*.tar.gz"
one "$sources" "mish-effects-$version-library-sources.tar"

if gh release view "$tag" --repo "$GITHUB_REPOSITORY" >/dev/null 2>&1; then
  echo "::error::there is a release $tag already"
  exit 1
fi

sums="$sources/SHA256SUMS.txt"
: > "$sums"
for f in "${files[@]}"; do
  (cd "$(dirname "$f")" && sha256sum "$(basename "$f")") >> "$sums"
done
cat "$sums"

gh release create "$tag" --repo "$GITHUB_REPOSITORY" --target "$GITHUB_SHA" --draft \
  --title "MISH Effects $version" --notes-file packaging/release-notes.md \
  "${files[@]}" "$sums"
