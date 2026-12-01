#!/usr/bin/env bash
# Pattern: none (test). scripts/package-line.sh (step `package-line` of the library mode) with the REAL cargo on a two-package fixture workspace and a local registry index (a git repo with config.json):
# both packages with `publish = ["freesynergy"]` = green; one or both without = red (fs-components v0.1.1: "no matching package named ... found"); a repo with one package, a repo without a registry
# dependency and a repo of `publish = false` only must not be red. Two mutants of the script (call removed, `null` no longer listed) must change a result.
PL="$ROOT/scripts/package-line.sh"; PD="$T/pl"; mkdir -p "$PD"
if ! command -v jq >/dev/null; then pass "package-line: jq missing, skipped"; else
  git init -q -b main "$PD/idx" && printf '{"dl":"file:///nonexistent/{crate}","api":"http://127.0.0.1:9"}\n' > "$PD/idx/config.json"
  git -C "$PD/idx" add -A && git -C "$PD/idx" -c user.name=t -c user.email=t@t commit -qm i
  # fixture <name> <publish line of a> <publish line of b>: a depends on b (version + registry), the index is local
  fixture() { local d="$PD/$1"; rm -rf "$d"; mkdir -p "$d/.cargo" "$d/a/src" "$d/b/src"
    printf '[registries.freesynergy]\nindex = "file://%s"\n' "$PD/idx" > "$d/.cargo/config.toml"
    printf '[workspace]\nmembers = ["a", "b"]\nresolver = "2"\n' > "$d/Cargo.toml"
    printf '[package]\nname = "pl-a"\nversion = "0.1.0"\nedition = "2021"\n%s\n[dependencies]\npl-b = { version = "0.1.0", path = "../b", registry = "freesynergy" }\n' "$2" > "$d/a/Cargo.toml"
    printf '[package]\nname = "pl-b"\nversion = "0.1.0"\nedition = "2021"\n%s\n' "$3" > "$d/b/Cargo.toml"
    : > "$d/a/src/lib.rs"; : > "$d/b/src/lib.rs"; }
  line() { env -u CARGO_TARGET_DIR PATH="$(dirname "$REAL_CARGO"):$PATH" bash "${3:-$PL}" "$PD/$1" > "$PD/$1.out" 2>&1 && echo "$1: rc=0" || echo "$1: rc=$?"; }
  OK='publish = ["freesynergy"]'
  fixture good "$OK" "$OK"; r="$(line good)"; check_has "package-line: both packages publish = [freesynergy]: green" "$r" "good: rc=0"
  check_in "package-line: the one call names both packages" "$(cat "$PD/good.out")" "-p pl-a -p pl-b"
  fixture one "$OK" ""; r="$(line one)"; check_lacks "package-line: one package without the field is red" "$r" "one: rc=0"
  fixture both "" ""; r="$(line both)"; check_lacks "package-line: both without the field are red" "$r" "both: rc=0"
  check_in "package-line: ... with the v0.1.1 error" "$(cat "$PD/both.out")" "no matching package named"
  # a repo with ONE package and no registry dependency is not red (b removed from the workspace)
  fixture single "$OK" "$OK"; printf '[workspace]\nmembers = ["b"]\nresolver = "2"\n' > "$PD/single/Cargo.toml"; r="$(line single)"; check_has "package-line: one package, no registry dependency: green" "$r" "single: rc=0"
  fixture nopub "publish = false" "publish = false"; sed -i '/^pl-b/d' "$PD/nopub/a/Cargo.toml"; r="$(line nopub)"; check_has "package-line: only publish = false packages: skipped, green" "$r" "nopub: rc=0"
  check_in "package-line: ... with a gates-skipped line" "$(cat "$PD/nopub.out")" "gates-skipped: package-line"
  # metadata that cannot be read is RED, never `gates-skipped` (stub cargo: metadata answers `{}` / no JSON; a jq failure must not end as "no publishable package")
  mkdir -p "$PD/stub"; fixture bad "$OK" "$OK"
  for body in '{}' 'not json'; do
    printf '#!/usr/bin/env bash\nif [ "$1" = metadata ]; then printf "%%s" %q; exit 0; fi\nexit 0\n' "$body" > "$PD/stub/cargo"; chmod +x "$PD/stub/cargo"
    rc=0; out="$(env PATH="$PD/stub:$PATH" bash "$PL" "$PD/bad" 2>&1)" || rc=$?
    if [[ $rc -ne 0 ]]; then pass "package-line: metadata '$body' is red (rc $rc)"; else fail "package-line: metadata '$body' must be red"; fi
    check_lacks "package-line: metadata '$body' is not a skip" "$out" "gates-skipped"
  done
  # mutant: the jq error swallowed again (the old `mapfile < <(... | jq ...)` form) must turn the `{}` case green
  printf '#!/usr/bin/env bash\nif [ "$1" = metadata ]; then printf "%%s" "{}"; exit 0; fi\nexit 0\n' > "$PD/stub/cargo"
  sed 's/^names="\$(\(.*\))" || {.*$/mapfile -t pkgs < <(printf "%s" "$meta" | jq -r ".packages[] | .name") || true; names="${pkgs[*]:-}"/' "$PL" > "$PD/m3.sh"; cmp -s "$PD/m3.sh" "$PL" && fail "package-line: mutant 3 changed nothing"
  rc=0; env PATH="$PD/stub:$PATH" bash "$PD/m3.sh" "$PD/bad" >/dev/null 2>&1 || rc=$?
  if [[ $rc -eq 0 ]]; then pass "package-line: mutant (jq error swallowed) turns the bad-metadata case green = the test sees it"; else fail "package-line: mutant 3 stays red (the test would not see a swallowed error)"; fi
  # mutants: the call removed (the red case turns green), `null` not listed (no package left: skipped, green)
  sed '$d' "$PL" > "$PD/m1.sh"; echo 'true' >> "$PD/m1.sh"; cmp -s "$PD/m1.sh" "$PL" && fail "package-line: mutant 1 changed nothing"
  r="$(line both "" "$PD/m1.sh")"; check_has "package-line: mutant (cargo package not called) turns the red case green = the test sees it" "$r" "both: rc=0"
  sed 's/select(.publish == null or (/select((/' "$PL" > "$PD/m2.sh"; cmp -s "$PD/m2.sh" "$PL" && fail "package-line: mutant 2 changed nothing"
  r="$(line both "" "$PD/m2.sh")"; check_has "package-line: mutant (a missing field not listed) turns the red case green = the test sees it" "$r" "both: rc=0"
fi
