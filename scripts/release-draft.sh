#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Puts the installers and the source of the libraries inside into a draft release that the
# workflow makes: it is from SANYECHKA DEVELOPMENT and not from one person's account. Nobody sees a
# draft until somebody presses "Publish release".
#   release-draft.sh <folder with installers> <folder with the source of the libraries>
# Needs GH_TOKEN, GITHUB_REPOSITORY and GITHUB_SHA, and MISH_UPDATE_KEY: the secret half of the
# key that the program trusts (crates/mish-app/src/updates/trust.rs), as OpenSSL writes it.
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

# The program installs an update only if its checksum is in this list, and only if the list is
# signed with the key whose public half it carries. So a release without the signature is none.
if [ -z "${MISH_UPDATE_KEY:-}" ]; then
  echo "::error::MISH_UPDATE_KEY is not set: the list of checksums cannot be signed"
  exit 1
fi
signature="$sums.sig"
key=$(mktemp)
trap 'rm "$key"' EXIT
(umask 077 && printf '%s\n' "$MISH_UPDATE_KEY" > "$key")
# 64 bytes, written as 128 hexadecimal digits on one line.
openssl pkeyutl -sign -inkey "$key" -rawin -in "$sums" | od -An -v -tx1 | tr -d ' \n' > "$signature"
echo >> "$signature"
if [ "$(tr -d '\n' < "$signature" | wc -c)" -ne 128 ]; then
  echo "::error::the signature of the list is not 64 bytes"
  exit 1
fi

# A trial version, one with a dash in it, is marked as one: the program offers those only to
# copies that are trial versions themselves, and the page of the project does not show it as
# the latest.
# It has a text of its own, which says what it is for.
trial=()
notes=packaging/release-notes.md
case "$version" in
  *-*)
    trial=(--prerelease)
    notes=packaging/release-notes-trial.md
    ;;
esac

gh release create "$tag" --repo "$GITHUB_REPOSITORY" --target "$GITHUB_SHA" --draft \
  ${trial[@]+"${trial[@]}"} \
  --title "MISH Effects $version" --notes-file "$notes" \
  "${files[@]}" "$sums" "$signature"
