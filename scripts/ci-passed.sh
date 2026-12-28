#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Did every system of this run pass? Fails if one did not.
#
# There is one exception: macOS ARM may be missing if GitHub had no machine for it. That happened
# to more than half of these jobs (18 of 31 on 2026-12-23), and in 78 runs only one failed there
# and nowhere else. One that ran and failed counts.
# Needs SYSTEMS, the list from ci.yml, and what ci-jobs.sh does.
set -euo pipefail
source "$(dirname "$0")/ci-jobs.sh"

bad=0
while read -r system; do
  if grep -qxF "$system" <<<"$(names '.conclusion == "success"')"; then
    echo "$system: passed"
  elif [ "$system" = "macOS ARM" ] && grep -qxF "$system" <<<"$(lost)"; then
    echo "::warning::macOS ARM was not tested: GitHub had no machine."
  else
    echo "::error::$system did not pass"
    bad=1
  fi
done < <(jq -r '.[].name' <<<"$SYSTEMS")
exit "$bad"
