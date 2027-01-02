#!/usr/bin/env bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
# Usage: stack/deploy/validate.sh DEPLOY
#
# Lets OpenTofu read each setup that the program DEPLOY writes: every resource,
# every argument and every reference has to exist in the cloud's provider. It asks
# no cloud and needs no account. The providers are those in aws.lock.hcl and
# google.lock.hcl, which OpenTofu downloads and compares with the hashes there.
set -euo pipefail
deploy=$1
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for cloud in aws google; do
  mkdir "$work/$cloud"
  cp "$here/$cloud.lock.hcl" "$work/$cloud/.terraform.lock.hcl"
  "$deploy" "$cloud-setup" notes ghcr.io/you/notes:1.0 > "$work/$cloud/main.tf"
  (
    cd "$work/$cloud"
    tofu init -backend=false -input=false -lockfile=readonly -no-color > init.log || { cat init.log; exit 1; }
    tofu fmt -check -diff -no-color
    echo "$cloud:"
    tofu validate -no-color
  )
done
