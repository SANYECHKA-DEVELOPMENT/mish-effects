#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Did every system of this run pass? Fails if one did not.
#
# GitHub sometimes has no machine for the Mac with Apple silicon and gives the job up after a
# quarter of an hour. That is not a failure of the code: it is said as a warning, and the
# systems that ran decide. One that ran and failed counts. Should the Mac be asked for with
# two systems again, one of them that passes is enough.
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
  echo "::warning::macOS ARM was not tested: GitHub had no machine for it."
fi
exit "$bad"
