#!/usr/bin/env bash
# Pattern: none (test). Self test of `scripts/gates.sh --tuev` ([TUEV-DURCHGAENGIG]) with a STUB cargo (no real build): all stages run without a stop, the profiles quick security picture platform time are
# steps `test-<profile>` on the whole workspace, ONE block `tuev-maengel:` names every defect (stage, place, rc, art), a profile that is not defined is `nicht-gelaufen` (never green), rc 1 on any entry.
# Two mutants (stop at the first red, a missing profile counted as green) must each turn a case red.
TU="$T/tuev"; mkdir -p "$TU/scripts" "$TU/root/.config" "$TU/bin" "$TU/sysroot/lib/rustlib/x86_64-pc-windows-msvc" "$TU/configs"
cp "$ROOT/scripts/gates.sh" "$ROOT/scripts/lib_gates_guard.sh" "$ROOT/scripts/lib_gates_list.sh" "$ROOT/scripts/identity-check" "$ROOT/scripts/test-gate.sh" "$ROOT/scripts/nextest.pin" "$TU/scripts/"
printf '#!/usr/bin/env bash\nexit 0\n' > "$TU/scripts/gates-lock.sh"; cp "$TU/scripts/gates-lock.sh" "$TU/scripts/gates-files.sh"; cp "$TU/scripts/gates-lock.sh" "$TU/scripts/licence-gate.sh"
mkdir -p "$TU/root/src"; printf "#[cfg(windows)]\nfn w() {}\n" > "$TU/root/src/lib.rs"
: > "$TU/scripts/check_rust_rules.py"; echo 1.0.0 > "$TU/RUST_VERSION"; cp "$ROOT/configs/nextest.toml" "$TU/configs/"
printf '#!/usr/bin/env bash\n[ "$1" = nextest ] && [ "$2" = --version ] && { echo "cargo-nextest 0.9.151 (stub)"; exit 0; }\necho "cargo $*" >> "%s/cargo.log"\n[ -n "${RED_FMT:-}" ] && [ "$1" = fmt ] && { echo "Diff in src/lib.rs:1:"; exit 1; }\n[ -n "${RED_CLIPPY:-}" ] && [ "$1" = clippy ] && { echo "error: a lint"; echo " --> crates/fs-demo/src/lib.rs:3:1"; exit 101; }\nexit 0\n' "$TU" > "$TU/bin/cargo"
printf '#!/usr/bin/env bash\n[ "$1" = --print ] && { echo "%s"; exit 0; }\necho rustc-stub\n' "${TU_SYSROOT:-$TU/sysroot}" > "$TU/bin/rustc"
printf '#!/usr/bin/env bash\nexit 0\n' > "$TU/bin/shellcheck"; chmod +x "$TU/bin/"*
printf '[profile.quick]\n[profile.security]\n[profile.picture]\n[profile.platform]\n[profile.time]\n' > "$TU/root/.config/nextest.toml"
git init -q "$TU/root"; git -C "$TU/root" add -A; git -C "$TU/root" -c user.name=t -c user.email=t@t commit -q -m x; git -C "$TU/root" config --local freesynergy.identity-test-base HEAD
tuev_run() { # <gates.sh> [env...]: output in $TU/out, cargo calls in $TU/cargo.log; the rc is printed
  local g="$1" rc=0; shift
  : > "$TU/cargo.log"
  env "$@" PATH="$TU/bin:$PATH" CI=true GITHUB_ACTIONS= FS_GATES_FEHLERLISTE_DIR="$TU/list" GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t bash "$g" --tuev "$TU/root" > "$TU/out" 2>&1 || rc=$?
  echo "$rc"
}
G="$TU/scripts/gates.sh"
# 1. green case: all five profiles defined, windows target installed, shellcheck there
rc=$(tuev_run "$G")
if [ "$rc" = 0 ] && grep -q '^tuev-maengel: keine$' "$TU/out" && [ "$(grep -c '^gate test-[a-z]*: rc=0' "$TU/out")" = 5 ] && grep -q '^gate clippy-windows: rc=0' "$TU/out"; then pass "tuev: green case: five test-<profile> steps rc=0, clippy-windows ran, block says keine, rc 0"; else fail "tuev: green case (rc $rc)"; fi
if [ "$(grep -c 'cargo nextest run .*--profile' "$TU/cargo.log")" = 5 ] && ! grep 'cargo nextest run' "$TU/cargo.log" | grep -q -- '-p '; then pass "tuev: the profile steps run on the whole workspace (no -p)"; else fail "tuev: the profile steps must run on the whole workspace"; fi
# 2. a red step shows in the list and the later steps still run
rc=$(tuev_run "$G" RED_FMT=1)
if [ "$rc" = 1 ] && grep -q '^tuev-maengel:$' "$TU/out" && grep -q '^  - stufe=fmt ort=src/lib.rs:1 rc=1 art=rot$' "$TU/out"; then pass "tuev: red fmt is in the block with place, rc and art, exit code 1"; else fail "tuev: red fmt in the block (rc $rc)"; fi
if grep -q '^gate test-time: rc=0' "$TU/out" && grep -q '^gate rust-rules: rc=0' "$TU/out" && grep -q '^gate clippy-windows: rc=0' "$TU/out"; then pass "tuev: the steps after the red one still ran"; else fail "tuev: steps after the red one did not run"; fi
rc=$(tuev_run "$G" RED_CLIPPY=1)
if [ "$rc" = 1 ] && grep -q '^  - stufe=clippy ort=crates/fs-demo/src/lib.rs:3 rc=101 art=rot$' "$TU/out"; then pass "tuev: clippy place file:line is read from the output"; else fail "tuev: clippy place (rc $rc)"; fi
# 3. a profile the repo does not define: nicht-gelaufen, never a step, never green
sed -i '/^\[profile.time\]$/d' "$TU/root/.config/nextest.toml"; git -C "$TU/root" -c user.name=t -c user.email=t@t commit -qam nop
rc=$(tuev_run "$G")
if [ "$rc" = 1 ] && grep -q '^  - stufe=test-time ort=.config/nextest.toml rc=- art=nicht-gelaufen$' "$TU/out" && ! grep -q '^gate test-time: rc=' "$TU/out" && grep -q '^gate test-picture: rc=0' "$TU/out"; then pass "tuev: an undefined profile is nicht-gelaufen in the block, no rc line, exit code 1, the others ran"; else fail "tuev: undefined profile (rc $rc)"; fi
# 4. no windows target installed: nicht-gelaufen, listed
mkdir -p "$TU/sysroot-none"; sed "s|$TU/sysroot|$TU/sysroot-none|" "$TU/bin/rustc" > "$TU/bin/rustc.new"; mv "$TU/bin/rustc.new" "$TU/bin/rustc"; chmod +x "$TU/bin/rustc"
rc=$(tuev_run "$G")
if grep -q '^  - stufe=clippy-windows ort=- rc=- art=nicht-gelaufen$' "$TU/out" && grep -q '^tuev-hinweis: CI-Job windows' "$TU/out"; then pass "tuev: no windows target = nicht-gelaufen, plus the CI hint line"; else fail "tuev: windows target missing (rc $rc)"; fi
# 5. mutants
sed 's|^    finding_names+=("\$name")$|&; exit 1|' "$G" > "$TU/scripts/gates-mut1.sh"
rc=$(tuev_run "$TU/scripts/gates-mut1.sh" RED_FMT=1)
if grep -q '^gate test-time: rc=0' "$TU/out"; then fail "tuev: MUTANT (stop at the first red) SURVIVED"; else pass "tuev: mutant (stop at the first red) turns the follow-up case red"; fi
grep -q 'exit 1' "$TU/scripts/gates-mut1.sh" || fail "tuev: mutant 1 did not change the file"
sed "s|$TU/sysroot-none|$TU/sysroot|" "$TU/bin/rustc" > "$TU/bin/rustc.new"; mv "$TU/bin/rustc.new" "$TU/bin/rustc"; chmod +x "$TU/bin/rustc"; sed -i "/profile.time/d" "$TU/root/.config/nextest.toml"
cp "$TU/scripts/lib_gates_list.sh" "$TU/scripts/lib.orig"; sed -i '/tuev_notrun+=("test-\$p|/d' "$TU/scripts/lib_gates_list.sh"
rc=$(tuev_run "$G")
if [ "$rc" = 0 ] && ! grep -q 'stufe=test-time' "$TU/out"; then pass "tuev: mutant (undefined profile not listed) is green, so the undefined-profile case would turn red"; else fail "tuev: mutant 2 had no effect (rc $rc)"; fi
mv "$TU/scripts/lib.orig" "$TU/scripts/lib_gates_list.sh"
