#!/usr/bin/env bash
# Publishes the web page at origin/main to Cloudflare Pages (project
# "openrattle", served at https://openrattle.org/). land-pr.sh runs it after
# landing a pull request that touches site/; a maintainer can run it by hand.
#
# Needs a wrangler logged in to the Cloudflare account that owns the project
# (set WRANGLER to its path if it is not on PATH) and gh for the fork table.
set -euo pipefail

root=$(git rev-parse --show-toplevel)
cd "$root"
git fetch -q origin main
rev=$(git rev-parse origin/main)
build=$(mktemp -d)
trap 'rm -rf "$build"' EXIT

.github/scripts/build_site.sh "$build/site" "$rev"
"${WRANGLER:-wrangler}" pages deploy "$build/site" --project-name=openrattle \
  --branch=main --commit-hash="$rev" \
  --commit-message="$(git log -1 --format=%s "$rev")"
# Bing, and the AI answers built on it (ChatGPT search, Copilot), learn of the change at once.
python3 -B .github/scripts/indexnow.py "$build/site"
