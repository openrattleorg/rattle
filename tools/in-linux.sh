#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
#
# in-linux.sh COMMAND...: runs a command in this checkout on x86-64 Linux, in a container. The Rattle compiler runs only
# there so far, so this is the way to build and test on a Mac or an ARM machine:
#
#   tools/in-linux.sh tools/cargo-rattle/cargo-rattle --help
#
# It needs Docker (or another docker command) and gh with a login: GitHub gives the compiler only to a login. Only
# compiler.sh gets the login's token, by the name of its variable; the command runs without it. The first run makes the
# image and fetches the compiler, and both are kept, the compiler in the volume open-rattle-cache.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ $# -eq 0 ]; then
  echo "usage: tools/in-linux.sh COMMAND..., for example tools/in-linux.sh tools/cargo-rattle/cargo-rattle --help" >&2
  exit 2
fi
for needed in docker gh; do
  if ! command -v "$needed" > /dev/null; then
    echo "in-linux.sh: $needed is not installed" >&2
    exit 1
  fi
done
image=open-rattle-linux
docker build --quiet --platform linux/amd64 --tag "$image" - > /dev/null << 'END'
FROM ubuntu:24.04
RUN apt-get update -qq && apt-get install -qq -y --no-install-recommends ca-certificates gcc gh git libc6-dev python3 > /dev/null
RUN git config --system --add safe.directory '*'
END
in_container() {
  docker run --rm --platform linux/amd64 --volume "$PWD":/work --workdir /work \
    --volume open-rattle-cache:/cache --env XDG_CACHE_HOME=/cache "$@"
}
GH_TOKEN=${GH_TOKEN:-$(gh auth token)} in_container --env GH_TOKEN "$image" bash tools/compiler.sh > /dev/null
in_container "$image" "$@"
