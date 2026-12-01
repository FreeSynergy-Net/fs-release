#!/usr/bin/env bash
# Fake `fs-release` for the tests: `check-approval` is green only when the "runner" left a proof file for exactly that sha.
echo "fs-release $*" >> "$FAKE_DIR/approval-calls.log"
[ "$1" = check-approval ] || exit 2
sha=""
while [ $# -gt 0 ]; do [ "$1" = --sha ] && sha="$2"; shift; done
[ -f "$FAKE_DIR/proof-$sha" ] && { echo "GREEN check-approval: JA am $sha has a runner proof"; exit 0; }
echo "RED check-approval: no cost-log row for the run"
exit 1
