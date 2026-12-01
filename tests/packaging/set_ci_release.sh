#!/usr/bin/env bash
# Pattern: none (test). scripts/set-ci-release: inserts `[ci] release` at the canonical place, replaces an existing value, is idempotent, --dry-run writes nothing,
# a tag or 39 digits are refused (rc 2), only scaffold.toml is touched, a repo without a manifest is rc 2 while the others are still done; two mutants of the script change a result.
SC="$ROOT/scripts/set-ci-release"; SD="$T/scr"; rm -rf "$SD"; mkdir -p "$SD"
A=0123456789abcdef0123456789abcdef01234567
B=fedcba9876543210fedcba9876543210fedcba98
mk() { mkdir -p "$SD/$1"; printf '# header\nschema = 2\n\n[program]\nname = "demo"\n\n[contract]\nversion = "0.1"\n\n[[contract.provides]]\ncontract = "x"\n\n[[module]]\nname = "m"\n\n[[frontend]]\nstandard = "s"\n' > "$SD/$1/scaffold.toml"; printf 'fn main() {}\n' > "$SD/$1/main.rs"; }
rc_of() { local o; o=$("$@" 2>&1) && echo "rc=0" || echo "rc=$?"; printf '%s\n' "$o" > "$SD/last.out"; }
mk ins; r=$(rc_of bash "$SC" "$A" "$SD/ins"); check_has "set-ci-release: insert is rc 0" "$r" "rc=0"
check_in "set-ci-release: [ci] stands before the first [[module]], after [[contract.provides]]" "$(tr '\n' '|' < "$SD/ins/scaffold.toml")" 'contract = "x"||[ci]|release = "'$A'"||[[module]]'
check_in "set-ci-release: the comment line of the manifest stays" "$(cat "$SD/ins/scaffold.toml")" "# header"
check_has "set-ci-release: no other file is touched" "$(cat "$SD/ins/main.rs")" 'fn main() {}'
cp "$SD/ins/scaffold.toml" "$SD/before.toml"; r=$(rc_of bash "$SC" "$A" "$SD/ins"); check_has "set-ci-release: the same value again is rc 0" "$r" "rc=0"
check_in "set-ci-release: ... and says unchanged" "$(cat "$SD/last.out")" "unchanged"
if cmp -s "$SD/before.toml" "$SD/ins/scaffold.toml"; then pass "set-ci-release: idempotent (file identical)"; else fail "set-ci-release: second run changed the file"; fi
r=$(rc_of bash "$SC" "$B" "$SD/ins"); check_in "set-ci-release: a new value replaces the old one" "$(cat "$SD/ins/scaffold.toml")" "release = \"$B\""
check_lacks "set-ci-release: ... and the old value is gone" "$(cat "$SD/ins/scaffold.toml")" "$A"
check_has "set-ci-release: exactly one [ci] table" "$(grep -c '^\[ci\]' "$SD/ins/scaffold.toml")" "1"
mk dry; cp "$SD/dry/scaffold.toml" "$SD/dry.before"; r=$(rc_of bash "$SC" --dry-run "$A" "$SD/dry"); check_has "set-ci-release: --dry-run is rc 0" "$r" "rc=0"
check_in "set-ci-release: --dry-run shows the diff" "$(cat "$SD/last.out")" "+release = \"$A\""
if cmp -s "$SD/dry.before" "$SD/dry/scaffold.toml"; then pass "set-ci-release: --dry-run writes nothing"; else fail "set-ci-release: --dry-run changed the file"; fi
for bad in v0.0.18 main 0123456789abcdef0123456789abcdef0123456 0123456789ABCDEF0123456789abcdef01234567; do
  r=$(rc_of bash "$SC" "$bad" "$SD/dry"); check_has "set-ci-release: '$bad' is refused with rc 2" "$r" "rc=2"
done
mkdir -p "$SD/none"; mk two; r=$(rc_of bash "$SC" "$A" "$SD/none" "$SD/two"); check_has "set-ci-release: a repo without manifest is rc 2" "$r" "rc=2"
check_in "set-ci-release: ... and the other repo is still done" "$(cat "$SD/two/scaffold.toml")" "release = \"$A\""
mk last2; printf '\n[[exception]]\nwhat = "w"\n' > /dev/null; printf '[program]\nname = "x"\n' > "$SD/last2/scaffold.toml"; r=$(rc_of bash "$SC" "$A" "$SD/last2"); check_has "set-ci-release: a manifest without any array table gets [ci] at the end" "$r" "rc=0"
check_in "set-ci-release: ... at the end" "$(tail -n 2 "$SD/last2/scaffold.toml" | tr '\n' '|')" "[ci]|release = \"$A\"|"
# mutants: replace not done / insert not done must turn a result
sed 's/ci == 1 \&\& \/^release\[ \\t\]\*=\/ { print "release = \\"" sha "\\""; next }//' "$SC" > "$SD/m1.sh"; cmp -s "$SD/m1.sh" "$SC" && fail "set-ci-release: mutant 1 changed nothing"
mk m1; bash "$SC" "$A" "$SD/m1" >/dev/null; bash "$SD/m1.sh" "$B" "$SD/m1" >/dev/null 2>&1 || true
check_lacks "set-ci-release: mutant (replace removed) keeps the OLD value, the real script does not" "$(cat "$SD/m1/scaffold.toml")" "release = \"$B\""
sed 's/print "\[ci\]"; print "release = \\"" sha "\\""; print ""; done = 1/done = 1/' "$SC" > "$SD/m2.sh"; cmp -s "$SD/m2.sh" "$SC" && fail "set-ci-release: mutant 2 changed nothing"
mk m2; bash "$SD/m2.sh" "$A" "$SD/m2" >/dev/null 2>&1 || true
check_lacks "set-ci-release: mutant (insert removed) leaves no [ci] before [[module]]" "$(tr '\n' '|' < "$SD/m2/scaffold.toml")" "[ci]|release"
