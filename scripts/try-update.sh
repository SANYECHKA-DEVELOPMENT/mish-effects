#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Installs a release that is out and has it update itself to the newest one, as a user would
# with "Download and install", but without a window: `mish --update`.
# usage: scripts/try-update.sh <tag to start from> dmg|tar|deb
set -euo pipefail
from=$1
what=$2
repo=${GITHUB_REPOSITORY:-SANYECHKA-DEVELOPMENT/mish-effects}
work=$(mktemp -d)

# A trial version is offered trial versions too, a release only releases.
only=''
case "$from" in *-*) ;; *) only='| select(.prerelease | not)' ;; esac
newest=$(gh api "repos/$repo/releases?per_page=30" \
  --jq "[.[] | select(.draft | not) $only] | .[0].tag_name")
if [ "$newest" = "$from" ]; then
  echo "::error::$from is the newest release: there is nothing to update to"
  exit 1
fi
want=${newest#v}
echo "from $from to $newest"

have() { "$mish" --version | sed 's/^MISH Effects //'; }
check() {
  if [ "$(have)" != "$1" ]; then
    echo "::error::the program is version $(have), and $1 was expected"
    exit 1
  fi
}

case "$what" in
  dmg)
    gh release download "$from" --repo "$repo" --pattern '*-macos-arm64.dmg' --dir "$work"
    mkdir "$work/image" "$work/Applications"
    hdiutil attach -quiet -nobrowse -readonly -mountpoint "$work/image" "$work"/*.dmg
    app="$work/Applications/MISH Effects.app"
    ditto "$work/image/MISH Effects.app" "$app"
    hdiutil detach -quiet "$work/image"
    mish="$app/Contents/MacOS/mish"
    check "${from#v}"
    # With a start afterwards, as "Restart now" does it.
    "$mish" --update --restart
    check "$want"
    started=no
    for _ in $(seq 60); do
      if pgrep -f "$app/Contents/MacOS/mish" >/dev/null; then
        started=yes
        break
      fi
      sleep 1
    done
    if [ "$started" != yes ]; then
      echo "::error::the program was not started again"
      exit 1
    fi
    pkill -f "$app/Contents/MacOS/mish" || true
    ;;
  tar)
    gh release download "$from" --repo "$repo" --pattern '*-linux-x86_64.tar.gz' --dir "$work"
    tar -xzf "$work"/*.tar.gz -C "$work"
    # What the programs are linked with and a bare machine may lack.
    sudo apt-get update -qq
    sudo apt-get install -y -qq libasound2t64
    mish=$(echo "$work"/mish-effects-*/usr/bin/mish)
    check "${from#v}"
    "$mish" --update
    check "$want"
    ;;
  deb)
    gh release download "$from" --repo "$repo" --pattern '*-linux-x86_64.deb' --dir "$work"
    sudo apt-get update -qq
    sudo apt-get install -y -qq "$work"/*.deb
    mish=/usr/bin/mish
    check "${from#v}"
    # Only the installer of the system may write to /usr: the program hands the checked
    # package over, says where it lies in its last line, and ends with 3.
    code=0
    said=$("$mish" --update) || code=$?
    echo "$said"
    if [ "$code" != 3 ]; then
      echo "::error::mish --update ended with $code, and 3 was expected"
      exit 1
    fi
    package=$(tail -n 1 <<<"$said")
    sudo apt-get install -y -qq "$package"
    check "$want"
    ;;
  *)
    echo "usage: $0 <tag> dmg|tar|deb"
    exit 2
    ;;
esac
echo "updated from $from to $(have)"
