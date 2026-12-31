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

# These scripts run with the owner's logins: each is owner-only in CODEOWNERS, and they come from the commit,
# alone in a folder of their own, not from the checkout, which boxed code may write.
mkdir "$build/run"
git archive "$rev" tools/site-stats/numbers.json .github/scripts/{build_site.sh,fork_table.py,support_matrix.py,functionality_checklist.py,subjects.py,indexnow.py} | tar -x -C "$build/run"
"$build/run/.github/scripts/build_site.sh" "$build/site" "$rev"
# wrangler reads .env, wrangler.toml and functions/ from the folder it starts in, and an .env could send the
# login elsewhere: start it in one that holds none.
subject=$(git log -1 --format=%s "$rev")
mkdir "$build/empty"
(cd "$build/empty" && "${WRANGLER:-wrangler}" pages deploy "$build/site" --project-name=openrattle \
  --branch=main --commit-hash="$rev" --commit-message="$subject")
# Bing, and the AI answers built on it (ChatGPT search, Copilot), learn of the change at once.
python3 -I -B "$build/run/.github/scripts/indexnow.py" "$build/site"
