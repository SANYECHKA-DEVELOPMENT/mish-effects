#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Says what failed in a log of `cargo xtask ci`, and which tests took longest, as annotations of
# the run. The log itself can only be read by someone who is signed in to GitHub, the
# annotations by everybody:
#   curl https://api.github.com/repos/<owner>/<name>/check-runs/<job>/annotations
# Usage: ci-name-failures.sh <log>. A log that is not there means that an earlier step failed.
set -euo pipefail

log=${1:?the log of the check}
if [ ! -f "$log" ]; then
  echo "No log: it did not come to the check."
  exit 0
fi

# Without colours and the line ends of Windows.
plain=$(sed -E $'s/\x1b\\[[0-9;]*m//g; s/\r$//' "$log")

slowest=$(awk '
  /^ *(PASS|FAIL|TIMEOUT|ABORT) +\[/ {
    time = $0; sub(/^[^\[]*\[ */, "", time); sub(/s\].*/, "", time)
    name = $0; sub(/^[^\]]*\] *(\([^)]*\) *)?/, "", name)
    if (!seen[name]++) printf "%8.1f s  %s\n", time, name
  }
' <<<"$plain" | sort -rn | sed -n '1,12p')
if [ -n "$slowest" ]; then
  echo "::notice title=Slowest tests::${slowest//$'\n'/%0A}"
fi

# The results of cargo-nextest, what a panic says (it stands below the place, and may have empty
# lines in it), how far a long test came, how a process ended, and errors of the compiler with
# their place. The summary at the end repeats results, so every line is taken once.
found=$(awk '
  function take(line) { if (!seen[line]++ && ++count <= 120) print substr(line, 1, 400) }
  /^ *(TRY [0-9]+ )?(FAIL|ABORT|TIMEOUT|LEAK-FAIL|SIG[A-Z0-9]+) +\[/ { take($0); next }
  / panicked at / { take($0); below = 16; next }
  below > 0 {
    below--
    if ($0 ~ /^ *(note:|stack backtrace:)/) below = 0
    else if ($0 !~ /^ *$/) take($0)
    next
  }
  /^ *reached: / { take($0); next }
  /with code 0x[0-9a-fA-F]+/ { take($0); next }
  /^error(\[|:)/ { take($0); place = 1; next }
  place && /^ *--> / { take($0); place = 0 }
' <<<"$plain")
if [ -z "$found" ]; then
  echo "Nothing in the log looks like a failure."
  exit 0
fi

# One annotation for all: GitHub shows ten of a step at most.
found=${found//'%'/%25}
found=${found//$'\n'/%0A}
echo "::error title=What failed::$found"
