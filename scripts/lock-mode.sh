#!/usr/bin/env bash
# Pattern: none. THE one place of the lock rule (decision 8e): `library` or `locked <reason>`; rc 2 = git failed (the caller treats it as locked, never as a library).
# library = Cargo.toml in the root, NO Cargo.lock tracked by git (`git ls-files`, a file that merely exists does not count) and NO binary target (`cargo metadata --no-deps`: target kind bin, any
# workspace member, any spelling of the manifest). Any other state, also a failed `cargo metadata`, keeps --locked. Used by scripts/gates.sh (gates_lock_mode) and run directly: bash scripts/lock-mode.sh <root>.
# The binary test reads the COMPACT json of `cargo metadata --format-version 1` (stable by cargo's contract for version 1) and looks for either `"kind":["bin"]` or `"crate_types":["bin"]`, so one changed field alone
# cannot turn a program into a library; a json that looks different in both fields is the one remaining way to a false `library` (the self test runs the real cargo on programs and fails then).
# A reusable workflow cannot call a script of fs-release: _windows-check.yml and ci.yml carry a COPY of everything between the markers (the rule AND the flag it turns into); scripts/test_gates_library_mode.sh
# compares the copies, runs them (library -> no flag, program or committed lock -> --locked) and checks that every cargo check/clippy/test call of the workflow carries $LOCK_FLAG.
set -uo pipefail
# lock-mode-begin
fs_lock_mode() {
  local root="${1:-.}" tracked meta
  [ -f "$root/Cargo.toml" ] || { echo "locked no-manifest"; return 0; }
  tracked="$(git -C "$root" ls-files -- Cargo.lock)" || return 2
  [ -z "$tracked" ] || { echo "locked committed-lock"; return 0; }
  meta="$(cd "$root" && command cargo metadata --no-deps --format-version 1 2>/dev/null)" || { echo "locked metadata-failed"; return 0; }
  case "$meta" in *'"kind":["bin"]'*|*'"crate_types":["bin"]'*) echo "locked program-without-lock"; return 0 ;; esac
  echo library
}
fs_lock_flag() {
  local mode
  mode="$(fs_lock_mode "${1:-.}")" || mode="locked git-failed"
  echo "lock rule: $mode" >&2
  if [ "$mode" = library ]; then echo "LOCK_FLAG="; else echo "LOCK_FLAG=--locked"; fi
}
# lock-mode-end
if [ "${1:-}" = --flag ]; then fs_lock_flag "${2:?usage: lock-mode.sh --flag <root>}"; else fs_lock_mode "${1:?usage: lock-mode.sh <root>}"; fi
