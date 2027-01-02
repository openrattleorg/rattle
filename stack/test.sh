#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
#
# test.sh [CRATE...]: builds the crates of stack/ with the Rattle compiler, in the order of CRATES below, and runs
# their tests. With names, only the tests of those. A crate with src/main.rt is also built as a program,
# $STACK_OUT/NAME. No crates.io: each crate may use only the crates listed before it.
#
# rattle.sh does the building, and lists what does not pass yet; its variables (STACK_OUT, STACK_JOBS, STACK_PROGRAMS
# and the others) work here too. This script adds the compiler (compiler.sh: the one that STACK_RATTLE names, or the
# one that CI uses) and the checks of the stack that are Python. It ends with 1 when any of them fails.
set -euo pipefail
cd "$(dirname "$0")"

# folder:crate_name:dependencies (comma separated crate names), in build order
CRATES=(
  "no-panic:no_panic:"
  "foreign:foreign:"
  "foreign-gtk:foreign_gtk:foreign"
  "ui:ui:"
  "ui-native:ui_native:ui"
  "ui-state:ui_state:ui"
  "datetime:datetime:"
  "ui-primitives:ui_primitives:ui,datetime"
  "ui-charts:ui_charts:ui,datetime"
  "ui-terminal:ui_terminal:ui,ui_state"
  "http:http:"
  "http2:http2:"
  "grpc:grpc:http2"
  "compress:compress:"
  "ws:ws:http,compress"
  "json:json:"
  "graphql:graphql:"
  "csv:csv:"
  "pdf:pdf:"
  "toml:toml:"
  "protobuf:protobuf:"
  "kafka:kafka:"
  "bson:bson:"
  "xml:xml:"
  "yaml:yaml:"
  "regex:regex:"
  "ui-web:ui_web:ui,ui_state,json"
  "ui-desktop:ui_desktop:foreign,foreign_gtk,ui,ui_state,json,ui_web,compress"
  "crypto:crypto:foreign"
  "uuid:uuid:crypto"
  "tls:tls:crypto"
  "x509:x509:crypto,tls"
  "http3:http3:crypto,http,http2,tls"
  "ui-pwa:ui_pwa:json,crypto"
  "image:image:compress"
  "assets:assets:json,crypto,image"
  "runtime:runtime:"
  "jobs:jobs:datetime,runtime"
  "server:server:http,http2,runtime,datetime"
  "https:https:http,http3,crypto,tls,server,ws"
  "metrics:metrics:http,server,no_panic"
  "client:client:http,ws,server,tls,x509,crypto"
  "grpc-client:grpc_client:grpc,http2,client,tls,x509"
  "kafka-client:kafka_client:kafka,client,tls,x509"
  "load:load:http,server,client"
  "games:games:foreign,json,crypto,x509,client"
  "ui-registry:ui_registry:ui,datetime,ui_primitives,http,json,crypto,tls,x509,server,https,client"
  "middleware:middleware:http,server,compress,no_panic"
  "object-store:object_store:json,datetime,http,crypto,tls,x509,server,https,client"
  "log:log:http,json,server,datetime"
  "telemetry:telemetry:json,client,log,metrics,datetime,http,server,no_panic"
  "files:files:http,server,datetime,no_panic"
  "app:app:http,json,crypto,assets,server,datetime,files,compress,image"
  "docs:docs:"
  "bindgen:bindgen:"
  "lsp:lsp:json,foreign"
  "session:session:http,crypto,server,no_panic"
  "google-storage:google_storage:json,client,crypto,tls,session,no_panic"
  "b2:b2:json,client,crypto,tls,no_panic"
  "secret-store:secret_store:json,datetime,crypto,tls,client,object_store,google_storage"
  "azure-blob:azure_blob:crypto,datetime,client"
  "google:google:json,client,google_storage,no_panic"
  "postgres:postgres:crypto,tls,x509"
  "mysql:mysql:crypto,tls,x509"
  "db-token:db_token:datetime,object_store,postgres"
  "redis:redis:crypto,tls,x509"
  "mail:mail:crypto,tls,x509"
  "number:number:"
  "parallel:parallel:"
  "db:db:"
  "migrate:migrate:crypto,postgres,db"
  "orm:orm:postgres,db"
  "auth:auth:http,json,crypto,session,no_panic"
  "openid:openid:foreign,json,http,crypto,x509,server,https,client,session,auth,tls"
  "passkeys:passkeys:json,http,crypto,db,session,auth,no_panic"
  "web-push:web_push:json,crypto,datetime,session,client,no_panic"
  "notes:notes:ui,http,json,server,crypto,session,db,orm,auth,middleware,https,no_panic"
  "guide:guide:ui,http,json,server,crypto,session,auth,postgres"
  "cloud-save:cloud_save:foreign,http,json,crypto,server,client,session,datetime"
  "rpc:rpc:http,json,ws,server,client,session,crypto"
  "ai-models:ai_models:json,client,rpc"
  "ui-server:ui_server:ui,ui_state,http,server,client,no_panic"
  "ui-live:ui_live:ui,ui_state,ui_web,json,http,ws,server,client,crypto"
  "deploy:deploy:"
  "publish-site:publish_site:crypto,tls,x509,client,object_store,files,assets,datetime"
  "aws:aws:json,crypto,client,object_store,datetime"
  "warehouse:warehouse:json,client,datetime,session,crypto,tls,compress,google_storage,aws,no_panic"
  "cloud-db:cloud_db:json,crypto,client,object_store,datetime,aws"
  "cloud-jobs:cloud_jobs:http,json,crypto,session,client,object_store,datetime,no_panic,auth,aws,google_storage,secret_store"
  "cbindgen:cbindgen:"
  "serverless:serverless:http,json,server,client"
  "gpu-core:gpu_core:"
  "gpu:gpu:gpu_core"
  "cpu:cpu:gpu_core"
  "monitoring:monitoring:crypto,datetime,json,client,object_store"
  "stablehlo:stablehlo:"
  "vulkan:vulkan:"
  "linux:linux:"
  "port:port:no_panic"
)

# A typo must not report success without running any tests.
for crate in "$@"; do
  for spec in "${CRATES[@]}"; do
    if [[ ${spec%%:*} == "$crate" ]]; then
      continue 2
    fi
  done
  printf 'test.sh: unknown crate %q\n' "$crate" >&2
  exit 2
done

failures=()
fail() {
  failures+=("$1")
}

if [ -z "${STACK_BUILD_ONLY:-}" ]; then
  # Check the HTTP grammar on every test run, including CI runs with selected crates.
  if [ -f http/src/specs.rt ] && [ -d ../rattle/examples/http ]; then
    STACK_PROGRAMS="$(printenv STACK_PROGRAMS || true)"
    STACK_PROGRAMS="$STACK_PROGRAMS
http_specs	http/src/specs.rt"
    export STACK_PROGRAMS
    specs=1
  fi
  # The first program of GUIDE.md stands on http and server, so a run that has both builds it for guide/test.py.
  if [ -f guide/test.py ] && [ -z "${STACK_REUSE:-}" ] && { [ $# -eq 0 ] || [[ " $* " == *" http "* && " $* " == *" server "* ]]; } &&
    [[ "$(printenv STACK_PROGRAMS || true)" != *"hello	"* ]]; then
    STACK_PROGRAMS="$(printenv STACK_PROGRAMS || true)
hello	guide/examples/hello.rt"
    export STACK_PROGRAMS
  fi
  if command -v python3 > /dev/null; then
    # The proofs have to be about the request heads that the tests use (http/README.md).
    if [ -f http/heads.py ] && [ -d ../rattle/examples/http ]; then
      python3 -B http/heads.py || fail "http: http/heads.py failed"
    fi
    # The example release workflow of app does what app/README.md says, and those that deploy do what cloud/README.md says.
    # Only in a whole run: no crate is in them.
    if [ $# -eq 0 ] && [ -f app/release_test.py ]; then
      python3 -B app/release_test.py || fail "app: app/release_test.py failed"
      python3 -B cloud/deploy_test.py || fail "cloud: cloud/deploy_test.py failed"
    fi
  fi
fi

package=$(bash ./compiler.sh)
out=${STACK_OUT:-$(mktemp -d)}
STACK_OUT=$out bash ./rattle.sh "$package" "$@" || fail "the Rattle build or a test (see above)"
# A program that was not built fails here too.
if [ -n "${specs:-}" ]; then
  "$out/asked/http_specs" || fail "http: grammar copies differ from rattle/examples/http"
fi
for program in "$out"/programs/*_main; do
  [ ! -f "$program" ] || ln -sf "programs/${program##*/}" "$out/$(basename "${program%_main}")"
done

# GUIDE.md is held to the programs of this run. A control builds neither.
if [ -f guide/test.py ] && [ -x "$out/guide" ] && [ -z "${STACK_BUILD_ONLY:-}${STACK_REUSE:-}" ] && command -v python3 > /dev/null; then
  STACK_RATTLE=$package python3 -B guide/test.py "$out" || fail "guide: guide/test.py failed"
fi

if [ ${#failures[@]} -gt 0 ]; then
  echo "test.sh: failures" >&2
  printf '  %s\n' "${failures[@]}" >&2
  exit 1
fi
