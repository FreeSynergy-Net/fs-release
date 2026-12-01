#!/usr/bin/env bash
# Pattern: none. THE one place of the lock rule (decision 8e): `library` or `locked <reason>`; rc 2 = git failed (the caller treats it as locked, never as a library).
# library = Cargo.toml in the root, NO Cargo.lock tracked by git (`git ls-files`, a file that merely exists does not count) and NO binary target (`cargo metadata --no-deps`: target kind bin, any
# workspace member, any spelling of the manifest). Any other state, also a failed `cargo metadata`, keeps --locked. Used by scripts/gates.sh (gates_lock_mode) and run directly: bash scripts/lock-mode.sh <root>.
# A reusable workflow cannot call a script of fs-release: _windows-check.yml and ci.yml carry a COPY of the function below (same lines between the markers); scripts/test_gates_library_mode.sh compares them.
set -uo pipefail
# lock-mode-begin
fs_lock_mode() {
  local root="${1:-.}" tracked meta
  [ -f "$root/Cargo.toml" ] || { echo "locked no-manifest"; return 0; }
  tracked="$(git -C "$root" ls-files -- Cargo.lock)" || return 2
  [ -z "$tracked" ] || { echo "locked committed-lock"; return 0; }
  meta="$(cd "$root" && command cargo metadata --no-deps --format-version 1 2>/dev/null)" || { echo "locked metadata-failed"; return 0; }
  case "$meta" in *'"kind":["bin"]'*) echo "locked program-without-lock"; return 0 ;; esac
  echo library
}
# lock-mode-end
fs_lock_mode "${1:?usage: lock-mode.sh <root>}"
