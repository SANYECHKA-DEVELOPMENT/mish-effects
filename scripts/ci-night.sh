#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# After the run of the night: tells in an issue which systems failed, for nobody watches then.
# The next night adds to the same issue, and the first one that passes closes it.
#
# A system for which GitHub had no machine is not told of: that job is started again
# (ci-retry.sh), and this script runs once more with it.
# Needs GH_TOKEN, GITHUB_REPOSITORY, RUN_ID, ATTEMPT and URL, and what ci-jobs.sh does.
set -euo pipefail
source "$(dirname "$0")/ci-jobs.sh"

title="The check of the night failed"
# The systems alone: the jobs that only sum up fail with them.
systems() { grep -vxF -e "Passed" -e "Tell of the night" -e "Systems" || true; }
bad=$(failed | systems)
unsure=$( { lost; stopped; } | systems)
open=$(gh issue list --repo "$GITHUB_REPOSITORY" --state open --search "\"$title\" in:title" \
  --json number,title --jq "[.[] | select(.title == \"$title\")][0].number // empty")
day=$(date -u +%F)

if [ -z "$bad" ]; then
  if [ -n "$open" ] && [ -z "$unsure" ]; then
    gh issue close "$open" --repo "$GITHUB_REPOSITORY" \
      --comment "The night of $day passed on every system: $URL"
  fi
  exit 0
fi

where=$(paste -sd, - <<<"$bad" | sed 's/,/, /g')
line="$day, on $where: $URL"
if [ -n "$open" ]; then
  gh issue comment "$open" --repo "$GITHUB_REPOSITORY" --body "$line"
else
  gh issue create --repo "$GITHUB_REPOSITORY" --title "$title" --body "\`main\` did not pass on every system in the night. What failed is named at the top of the run, under \"Annotations\". The Mac with Intel is not in the merge queue, so this is where a fault that only shows there is seen first.

$line"
fi
