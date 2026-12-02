#!/usr/bin/env bash
# Release-notes section "Additional targets": the real result of each additional target, from `needs.<job>.result` of the caller.
# Input: $EXTRA_TARGETS = "windows=success macos=failure flatpak=skipped container=success mobile=cancelled" (job=result, blank separated).
# Prints Markdown; prints nothing when $EXTRA_TARGETS is empty. An unknown result is said as it is, never turned into "ok".
set -euo pipefail
[[ -n "${EXTRA_TARGETS:-}" ]] || exit 0
url="${GITHUB_SERVER_URL:-https://github.com}/${GITHUB_REPOSITORY:-}/actions/runs/${GITHUB_RUN_ID:-}"
printf '## Additional targets\n\n'
for pair in $EXTRA_TARGETS; do
  job=${pair%%=*}; res=${pair#*=}
  case $job in windows) label=Windows ;; macos) label=macOS ;; flatpak) label=Flatpak ;; container) label=Container ;; mobile) label=Mobile ;; *) label=$job ;; esac
  case $res in
    success) case $job in windows | macos) what="package built, unsigned (no paid certificate; see below)" ;; *) what="built" ;; esac ;;
    failure) what="NOT built - the job failed: $url" ;;
    cancelled) what="NOT built - the job was cancelled: $url" ;;
    skipped) what="not part of this release (job skipped)" ;;
    *) what="result '$res' (unknown): $url" ;;
  esac
  printf -- '- %s: %s\n' "$label" "$what"
done
printf '\nThe Linux packages above do not depend on these targets; a target marked NOT built has no file in this release.\n\n'
