#!/usr/bin/env bash
# Self test of the finalize condition (release.yml) and of actions/draft-release/extra-targets.sh.
# 1. finalize of release.yml depends on signing-check and linux only (failure/cancelled of either stops it); no `contains(needs.*.result` any more;
#    it still waits for all additional targets (needs); the probe workflow carries the same condition tail; publish needs finalize success.
# 2. the notes section names the real result of each additional target. Mutant: the old condition must be seen as red.
#   bash scripts/test_finalize_condition.sh
set -uo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; root="$(cd "$here/.." && pwd)"
fails=0; ok() { echo "ok   $1"; }; bad() { echo "FAIL $1"; fails=$((fails + 1)); }
rel="$root/.github/workflows/release.yml"; probe="$root/.github/workflows/win-finalize-probe.yml"
block() { awk -v j="$2" '$0 ~ "^  "j":$" {f=1; next} f && /^  [a-z-]+:/ {exit} f' "$1"; }
cond() { block "$1" finalize | grep -m1 '^    if:' | sed 's/.*!contains(/!contains(/'; }
fin=$(block "$rel" finalize)
grep -q "contains(needs\.\*\.result" <<<"$fin" && bad "finalize still looks at ALL needs" || ok "finalize does not look at all needs"
grep -q "needs:.*signing-check, linux, windows, macos, flatpak, container, mobile" <<<"$fin" && ok "finalize still waits for every target" || bad "finalize needs changed"
grep -q "contains(fromJSON('\[\"failure\",\"cancelled\"\]'), needs.signing-check.result)" <<<"$fin" && ok "signing-check failure/cancelled stops finalize" || bad "signing-check not guarded"
grep -q "contains(fromJSON('\[\"failure\",\"cancelled\"\]'), needs.linux.result)" <<<"$fin" && ok "linux failure/cancelled stops finalize" || bad "linux not guarded"
for t in windows macos flatpak container mobile; do grep -q "needs\.$t\.result" <<<"$(grep -m1 '^    if:' <<<"$fin")" && bad "finalize condition names $t" || ok "finalize condition ignores $t"; done
[ -n "$(cond "$rel")" ] && [ "$(cond "$rel")" = "$(cond "$probe")" ] && ok "probe carries the same condition tail" || bad "probe condition differs from release.yml"
block "$rel" publish | grep -q "needs.finalize.result == 'success'" && ok "publish still needs finalize success" || bad "publish condition changed"
# notes
out=$(EXTRA_TARGETS="windows=failure macos=success flatpak=skipped container=cancelled mobile=success" GITHUB_SERVER_URL=https://x GITHUB_REPOSITORY=o/r GITHUB_RUN_ID=7 bash "$root/actions/draft-release/extra-targets.sh")
grep -qx -- "- Windows: NOT built - the job failed: https://x/o/r/actions/runs/7" <<<"$out" && ok "windows red is named with the run URL" || bad "windows failure line"
grep -qx -- "- macOS: package built, unsigned (no paid certificate; see below)" <<<"$out" && ok "macos green: built, unsigned" || bad "macos success line"
grep -qx -- "- Flatpak: not part of this release (job skipped)" <<<"$out" && ok "skipped is said" || bad "skipped line"
grep -qx -- "- Container: NOT built - the job was cancelled: https://x/o/r/actions/runs/7" <<<"$out" && ok "cancelled is named" || bad "cancelled line"
grep -qx -- "- Mobile: built" <<<"$out" && ok "mobile green: built" || bad "mobile line"
[ -z "$(EXTRA_TARGETS="" bash "$root/actions/draft-release/extra-targets.sh")" ] && ok "empty input: no section" || bad "empty input printed something"
# mutant: the old condition is detected
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
sed "s/!contains(fromJSON.*needs.linux.result) }}/!contains(needs.*.result, 'failure') }}/" "$rel" > "$tmp/release.yml"
block "$tmp/release.yml" finalize | grep -q "contains(needs\.\*\.result" && ok "mutant (old condition) is seen" || bad "mutant not seen"
[ "$fails" -eq 0 ] && echo "test_finalize_condition: all ok" || { echo "test_finalize_condition: $fails failed"; exit 1; }
