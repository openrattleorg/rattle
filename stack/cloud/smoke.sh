#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
#
# smoke.sh IMAGE: runs the image read-only, as its own user, and checks the
# app answers over the network as the notes tests say it does: sign up, a note,
# sign out. Then checks
# the image stays small and runs as a non-root user, and that `docker stop`
# (SIGTERM) lets a request in hand finish.
set -euo pipefail
image=$1
port=${SMOKE_PORT:-18080}
name=notes-smoke-$$
jar=$(mktemp)
trap 'docker rm -fv "$name" > /dev/null 2>&1 || :; rm -f "$jar"' EXIT
# A fresh volume inherits /data's owner from the image. A tmpfs with a
# preset uid would hide a root-owned directory (#2101). rm -v removes the volume.
docker run -d --read-only --cap-drop ALL -v /data --name "$name" -p "127.0.0.1:$port:8080" "$image" > /dev/null
base=http://127.0.0.1:$port
for _ in $(seq 50); do
  curl -fs "$base/health" > /dev/null && break
  sleep 0.2
done
fail() { echo "smoke: $*" >&2; docker logs "$name" >&2 || :; exit 1; }
status() { curl -s -o /dev/null -w '%{http_code}' "$@"; }
[ "$(curl -fs "$base/health")" = ok ] || fail "/health is not ok"
[ "$(status -X POST -d '{"text": "no session"}' "$base/api/notes")" = 401 ] || fail "a note was taken with no session"
[ "$(curl -fs -c "$jar" -X POST -d '{"name": "smoke", "password": "smoke-test-password"}' "$base/api/signup")" = '{"name":"smoke"}' ] || fail "sign up failed"
[ "$(status -X POST -d '{"name": "smoke", "password": "smoke-test-password"}' "$base/api/signup")" = 409 ] || fail "a taken name was not refused"
[ "$(curl -fs -b "$jar" -X POST -d '{"text": "<b>hi</b>"}' "$base/api/notes")" = '{"id":1,"text":"<b>hi</b>"}' ] || fail "POST did not add a note"
[ "$(curl -fs -b "$jar" "$base/api/notes")" = '{"notes":[{"id":1,"text":"<b>hi</b>"}]}' ] || fail "the note is not listed"
curl -fs -b "$jar" "$base/" | grep -qF '<span>&lt;b&gt;hi&lt;/b&gt;</span>' || fail "the page does not show the note escaped"
signed_out_page=$(curl -fs "$base/") || fail "could not fetch the signed-out page"
[[ "$signed_out_page" != *'&lt;b&gt;hi'* ]] || fail "the page shows a note to someone who is signed out"
[ "$(status -b "$jar" -X POST -d 'nope' "$base/api/notes")" = 400 ] || fail "a bad body was not refused"
[ "$(status -b "$jar" -X POST "$base/api/logout")" = 204 ] || fail "sign out failed"
[ "$(status -b "$jar" "$base/api/notes")" = 401 ] || fail "the session works after sign out"
[ "$(docker inspect -f '{{.Config.User}}' "$image")" = 65534:65534 ] || fail "the image does not run as nobody"
size=$(docker image inspect -f '{{.Size}}' "$image")
[ "$size" -lt 5000000 ] || fail "the image is $size bytes, over 5 MB"
# A request whose head is half sent when SIGTERM comes. Its answer has to arrive whole, while nobody new is served,
# and the program has to end by itself: status 0, not 143 (it died of the signal) or 137 (Docker gave up waiting).
exec 3<> "/dev/tcp/127.0.0.1/$port"
printf 'GET /health HTTP/1.1\r\nHost: smoke\r\n' >&3
sleep 1
docker stop -t 10 "$name" > /dev/null &
stopping=$!
for _ in $(seq 40); do
  curl -fs "$base/health" > /dev/null || break
  sleep 0.1
done
! curl -fs "$base/health" > /dev/null || fail "a new request was served 4 seconds after SIGTERM"
printf '\r\n' >&3
answer=$(timeout 10 cat <&3) || fail "the request in hand did not end after SIGTERM"
exec 3>&-
[[ "$answer" == 'HTTP/1.1 200 '*$'\r\nConnection: close\r\n'*$'\r\n\r\nok' ]] || fail "SIGTERM cut off the request in hand: $answer"
wait "$stopping"
ended=$(docker inspect -f '{{.State.ExitCode}}' "$name")
[ "$ended" = 0 ] || fail "SIGTERM ended the program with status $ended"
echo "smoke: ok ($size bytes)"
