#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
if ! command -v node >/dev/null 2>&1; then
  printf '%s\n' 'node is required to run scripts/setup-frida.mjs' >&2
  exit 1
fi
exec node "$root/scripts/setup-frida.mjs" "$@"
