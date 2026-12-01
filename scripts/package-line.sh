#!/usr/bin/env bash
# Pattern: none. Step `package-line` of scripts/gates.sh in LIBRARY MODE only (never lock/program): `cargo package --no-verify -p <all publishable packages> --allow-dirty --target-dir <own>` in ONE call, the call of
# crates/fs-crate-index/src/publish.rs (`package`), so "no matching package named X found" (a package without `publish = ["freesynergy"]`, fs-components v0.1.1) is red on the branch, not at the tag.
#   bash scripts/package-line.sh <repo root>
# Publishable = `publish` null (any registry; also red by gate 4) or naming `freesynergy` (cargo metadata --no-deps); `publish = false` is left out. All of them in one call = one line: the allow list of fs-crates
# (which packages form a line) is NOT read here, a repo is one line (honest limit: a repo with two lines is packaged as one; harmless, the call only needs the overlay). No publishable package = a line `gates-skipped:`, rc 0.
# --no-verify: no build (the pull job verifies); a package that cannot be listed (cargo metadata fails, jq missing) is red, never skipped.
set -uo pipefail
root="$(cd "${1:?usage: package-line.sh <repo root>}" && pwd)"
command -v jq >/dev/null 2>&1 || { echo "package-line FAILED: jq is missing, the packages cannot be listed" >&2; exit 1; }
meta="$(cd "$root" && cargo metadata --no-deps --format-version 1)" || { echo "package-line FAILED: cargo metadata failed" >&2; exit 1; }
mapfile -t pkgs < <(printf '%s' "$meta" | jq -r '.packages[] | select(.publish == null or (.publish | index("freesynergy"))) | .name') || { echo "package-line FAILED: the metadata could not be read" >&2; exit 1; }
if [ "${#pkgs[@]}" -eq 0 ]; then echo "gates-skipped: package-line (no publishable package)"; exit 0; fi
args=(); for p in "${pkgs[@]}"; do args+=(-p "$p"); done
td="$(mktemp -d "${TMPDIR:-/tmp}/package-line.XXXXXX")" || { echo "package-line FAILED: no target dir" >&2; exit 1; }
trap 'rm -rf "$td"' EXIT
echo "gates: package-line: cargo package --no-verify ${args[*]} --allow-dirty (one line: ${pkgs[*]})"
cd "$root" && cargo package --no-verify "${args[@]}" --allow-dirty --target-dir "$td"
