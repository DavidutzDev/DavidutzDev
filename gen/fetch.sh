#!/usr/bin/env bash
# Refreshes the data the generator reads but cannot fetch itself (it has no
# network code): the contribution calendar shown on the profile.
# Needs an authenticated `gh`. Run before `cargo run --release`.
set -euo pipefail
cd "$(dirname "$0")"
gh api graphql -f query='{ user(login: "DavidutzDev") { contributionsCollection { contributionCalendar {
  totalContributions weeks { contributionDays { date contributionCount } } } } } }' \
  --jq '.data.user.contributionsCollection.contributionCalendar
        | "total \(.totalContributions)", (.weeks[] | [.contributionDays[] | "\(.date) \(.contributionCount)"] | join(" "))' \
  > data/calendar.txt
echo "wrote data/calendar.txt ($(head -1 data/calendar.txt))"
