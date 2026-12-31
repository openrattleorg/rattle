#!/bin/bash
# Run repo code on the owner's machine without the owner's login.
#
# Core maintainers merge workflows, CI scripts, build files and the rest of
# the tree, and the owner's machine runs that code when it checks or lands a
# PR. The owner's gh login can administer the org, so repo code runs here:
#   - with a clean environment: no GH_TOKEN, cloud keys or other secrets;
#   - with no keychain: the gh, git and bot tokens live there;
#   - with no reads of credential files (gh, ssh, git, netrc, cloud, agents);
#   - with no network unless --net is given (a build that fetches crates), and
#     no local sockets, Apple events or app launches, which would let it ask a
#     program outside the box to act for it;
#   - writing only the checkout's files and a temp folder of its own. The
#     git folder is read-only, so it cannot make a commit, move a branch or
#     set a hook, and so are tools/hooks/ and tools/maintainer/, which run
#     outside this box.
# macOS only (sandbox-exec). Usage: tools/maintainer/sandboxed.sh [--net] CMD...
set -euo pipefail
net=0
if [ "${1:-}" = "--net" ]; then net=1; shift; fi
[ $# -gt 0 ] || { echo "usage: sandboxed.sh [--net] CMD..." >&2; exit 2; }
top=$(git rev-parse --show-toplevel)
gitdir=$(cd "$top" && cd "$(git rev-parse --git-common-dir)" && pwd -P)
top=$(cd "$top" && pwd -P)
home=$(cd "$HOME" && pwd -P)
# Its own temp folder: the caller's holds files that run outside the box.
tmp=$(mktemp -d "${TMPDIR:-/tmp}/sandboxed.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
tmp=$(cd "$tmp" && pwd -P)

# The last matching rule wins. TOP, TOP/tools and TOP/.git are named one by
# one because a folder that can be renamed takes a denied one away with it.
profile='(version 1)
(allow default)
(deny mach-lookup
  (global-name "com.apple.SecurityServer")
  (global-name "com.apple.securityd.xpc")
  (global-name "com.apple.security.agent")
  (global-name "com.apple.security.authhost"))
(deny appleevent-send)
(deny lsopen)
(deny file-ioctl (regex #"^/dev/tty"))
(deny file-read*
  (subpath (string-append (param "HOME") "/.ssh"))
  (subpath (string-append (param "HOME") "/.gnupg"))
  (subpath (string-append (param "HOME") "/.config/gh"))
  (subpath (string-append (param "HOME") "/.config/gcloud"))
  (subpath (string-append (param "HOME") "/.config/git/credentials"))
  (subpath (string-append (param "HOME") "/.aws"))
  (subpath (string-append (param "HOME") "/.azure"))
  (subpath (string-append (param "HOME") "/.kube"))
  (subpath (string-append (param "HOME") "/.docker"))
  (subpath (string-append (param "HOME") "/.wrangler"))
  (subpath (string-append (param "HOME") "/.local/share/mcp"))
  (subpath (string-append (param "HOME") "/Library/Preferences/.wrangler"))
  (subpath (string-append (param "HOME") "/Library/Keychains"))
  (subpath (string-append (param "HOME") "/Library/Cookies"))
  (subpath (string-append (param "HOME") "/Library/Application Support"))
  (subpath (string-append (param "HOME") "/.claude"))
  (literal (string-append (param "HOME") "/.claude.json"))
  (subpath (string-append (param "HOME") "/.codex"))
  (subpath (string-append (param "HOME") "/ci/secrets"))
  (literal (string-append (param "CARGO") "/credentials"))
  (literal (string-append (param "CARGO") "/credentials.toml"))
  (literal (string-append (param "HOME") "/.npmrc"))
  (literal (string-append (param "HOME") "/.pypirc"))
  (literal (string-append (param "HOME") "/.git-credentials"))
  (literal (string-append (param "HOME") "/.netrc")))
(deny file-write*)
(allow file-write*
  (subpath "/dev")
  (subpath (param "TOP"))
  (subpath (param "TMP"))
  (regex #"^/private/tmp/diff\.[^/]*$"))  ; where macOS diff keeps a copy of a pipe it reads, whatever TMPDIR says
(deny file-write*
  (subpath (param "GITDIR"))
  (literal (param "TOP"))
  (literal (string-append (param "TOP") "/.git"))
  (literal (string-append (param "TOP") "/tools"))
  (subpath (string-append (param "TOP") "/tools/hooks"))
  (subpath (string-append (param "TOP") "/tools/maintainer")))
(deny network-outbound)'
clean=(HOME="$HOME" PATH="$PATH" TMPDIR="$tmp" LANG="${LANG:-en_US.UTF-8}"
  USER="${USER:-}" TERM="${TERM:-dumb}" GIT_CONFIG_NOSYSTEM=1 GIT_OPTIONAL_LOCKS=0)
# Where the toolchains are, when they are not in the home folder.
[ -z "${RUSTUP_HOME:-}" ] || clean+=(RUSTUP_HOME="$RUSTUP_HOME")
[ -z "${CARGO_HOME:-}" ] || clean+=(CARGO_HOME="$CARGO_HOME")
if [ $net = 1 ]; then
  profile="$profile
(allow network-outbound (remote ip) (literal \"/private/var/run/mDNSResponder\"))"
  # Crates it fetches stay in the box: the owner's own builds never use them.
  clean+=(CARGO_HOME="$tmp/cargo")
fi
[ -z "${PR_BODY:-}" ] || clean+=(PR_BODY="$PR_BODY")
# `git commit PATH` stages into an index of its own; a hook's check must read that one.
[ -z "${GIT_INDEX_FILE:-}" ] || clean+=(GIT_INDEX_FILE="$GIT_INDEX_FILE")

/usr/bin/sandbox-exec -D HOME="$home" -D TOP="$top" -D TMP="$tmp" -D GITDIR="$gitdir" -D CARGO="${CARGO_HOME:-$home/.cargo}" -p "$profile" \
  /usr/bin/env -i "${clean[@]}" "$@"
