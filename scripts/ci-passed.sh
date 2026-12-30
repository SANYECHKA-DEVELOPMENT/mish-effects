#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Did every system of this run pass? Fails if one did not.
#
# The Mac with Apple silicon is asked for twice, with this system and with the one before, for
# GitHub often has no machine for it: that happened to more than half of these jobs (18 of 31 on
# 2026-12-23, 16 of 31 on 2026-12-30), and in 78 runs only one failed there and nowhere else.
# One of the two that passes is enough. Both may be missing, and then it was not tested. One
# that ran and failed counts, whatever the other did.
# Needs SYSTEMS, the list from ci.yml, and what ci-jobs.sh does.
set -euo pipefail
source "$(dirname "$0")/ci-jobs.sh"

passed=$(names '.conclusion == "success"')
missing=$(lost)
is() { grep -qxF "$1" <<<"$2"; }

bad=0
arm=0
arm_passed=0
while read -r system; do
  case "$system" in
    "macOS ARM"*)
      arm=1
      if is "$system" "$passed"; then
        echo "$system: passed"
        arm_passed=1
      elif is "$system" "$missing"; then
        echo "$system: GitHub had no machine"
      else
        echo "::error::$system did not pass"
        bad=1
      fi
      ;;
    *)
      if is "$system" "$passed"; then
        echo "$system: passed"
      else
        echo "::error::$system did not pass"
        bad=1
      fi
      ;;
  esac
done < <(jq -r '.[].name' <<<"$SYSTEMS")
if [ "$arm" = 1 ] && [ "$arm_passed" = 0 ] && [ "$bad" = 0 ]; then
  echo "::warning::macOS ARM was not tested: GitHub had no machine of either kind."
fi
exit "$bad"
