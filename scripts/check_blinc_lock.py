#!/usr/bin/env python3
"""Central Blinc lock: Cargo.lock may carry Blinc ONLY from an approved fs-blinc tag (exit 1 otherwise).

    python3 -I scripts/check_blinc_lock.py [--approved FILE] <Cargo.lock | repo root | ->     (`-` reads the lock from stdin)

Pattern: Specification - one rule per class (CORE, EXTRA), each answering "is this package allowed from this source?"; the gate
ANDs them plus "one source per key" (CORE: one source per lock; EXTRA: one source per name). Deviation: two functions, no trait object.
(checker; called by check_rust_rules.py, so every repo's `check` gate runs it.)
A package counts as Blinc when its name starts with `blinc` or its source mentions blinc (any case, any fork such as
blinc-app-fix / blinc-layout-fix). Each one must have exactly
`source = "git+https://github.com/FreeSynergy/Blinc?tag=<tag>#<sha>"` with `<tag> <sha>` a line of scripts/blinc-approved.txt
(full sha, so a moved tag is caught). crates.io, path, rev/branch sources and forks are errors, and so is a lock that
mixes two Blinc sources, even when both are approved (during a transition two tags are approved, a lock still holds ONE).
Class EXTRA: exactly the four names in EXTRA_NAMES (fixed in this file, a fifth needs a code change with review) may instead
come from `git+https://github.com/FreeSynergy-Net/<name>?tag=fs-<name>-<version>-<n>#<sha>` (no `.git`, `<version>` = the version
in the lock, one source per name). Approved by a line `extra <name> <tag> <40-hex sha> # base <40-hex upstream sha> [expires YYYY-MM-DD]`.
A lock with EXTRA packages but without a matching approval is red. An approval without a package in the lock is fine.
A lock without Blinc packages passes. Missing Cargo.lock = nothing to check.
Approved file: one entry per line `<tag> <40-hex sha>`, optionally followed by a comment; a comment containing
`expires YYYY-MM-DD` makes the entry expire: from the day AFTER that date it is an error (red for every repo) and no longer
approves anything, so a transition cannot stay forever. Whole-line comments are ignored. `BLINC_TODAY=YYYY-MM-DD` replaces
today's date (tests only).
"""
import datetime, os, re, sys, tomllib
from pathlib import Path

APPROVED = Path(__file__).resolve().parent / "blinc-approved.txt"
URL = "https://github.com/FreeSynergy/Blinc"
FIX = ("programs take Blinc only through fs-components (tag as approved in scripts/blinc-approved.txt; bump with "
       "scripts/bump-components.sh, then `cargo update`). scripts/approve-blinc.sh <tag> is for maintainers approving a NEW tag")
TAG_RE = r"fs-blinc-[0-9]+(?:\.[0-9]+)?"          # the same shape approve-blinc.sh accepts
EXTRA_NAMES = ("blinc_noise", "blinc_canvas_kit", "blinc_portal_ui", "blinc_node_editor")     # class EXTRA, fixed in code
EXTRA_URL = "https://github.com/FreeSynergy-Net"      # + "/<name>"
EXTRA_TAG_RE = r"fs-({names})-([0-9]+\.[0-9]+\.[0-9]+)-[0-9]+".format(names="|".join(EXTRA_NAMES))

def today() -> datetime.date:
    return datetime.date.fromisoformat(os.environ["BLINC_TODAY"]) if os.environ.get("BLINC_TODAY") else datetime.date.today()

def _expiry(f: Path, n: int, comment: str):
    e = re.search(r"\bexpires\s+(\d{4}-\d{2}-\d{2})\b", comment)
    try: return datetime.date.fromisoformat(e.group(1)) if e else None
    except ValueError: raise ValueError(f"{f}:{n}: bad expiry date {e.group(1)!r}") from None

def load_approved(f: Path):
    """(core, extra) from the approved file. core = {tag: (sha, expires or None)}; extra = {(name, tag): (sha, base, expires or None)}.
    ValueError on a malformed line, a name outside EXTRA_NAMES or a duplicate."""
    core, extra = {}, {}
    for n, line in enumerate(f.read_text(encoding="utf-8").splitlines(), 1):
        entry, _, comment = line.partition("#")
        entry = entry.strip()
        if not entry: continue
        if entry.split()[0] == "extra":
            m = re.fullmatch(rf"extra\s+(\w+)\s+({EXTRA_TAG_RE})\s+([0-9a-f]{{40}})", entry)
            b = re.search(r"\bbase\s+([0-9a-f]{40})\b", comment)
            if not m or not b or m.group(1) not in EXTRA_NAMES or m.group(3) != m.group(1):
                raise ValueError(f"{f}:{n}: expected `extra <{'|'.join(EXTRA_NAMES)}> fs-<name>-<x.y.z>-<n> <40-hex sha> # base <40-hex sha> [expires YYYY-MM-DD]`, got {line.strip()!r}")
            key = (m.group(1), m.group(2))
            if key in extra: raise ValueError(f"{f}:{n}: extra {key[0]} {key[1]} listed twice")
            extra[key] = (m.group(5), b.group(1), _expiry(f, n, comment))
            continue
        m = re.fullmatch(rf"({TAG_RE})\s+([0-9a-f]{{40}})", entry)
        if not m: raise ValueError(f"{f}:{n}: expected `<tag> <40-hex sha> [# expires YYYY-MM-DD ...]`, got {entry!r}")
        exp = _expiry(f, n, comment)
        if m.group(1) in core: raise ValueError(f"{f}:{n}: tag {m.group(1)} listed twice")
        core[m.group(1)] = (m.group(2), exp)
    return core, extra

def is_blinc(pkg: dict) -> bool:
    return pkg.get("name", "").lower().startswith("blinc") or "blinc" in str(pkg.get("source", "")).lower()

def lock_has_blinc(text: str) -> bool:
    try: return any(is_blinc(p) for p in tomllib.loads(text).get("package", []))
    except tomllib.TOMLDecodeError: return False

def extra_ok(pkg: dict, extra: dict):
    """Class EXTRA: (ok, source). ok only for the fixed URL of this name, a tag of this name whose version is the lock's version,
    and an approved (name, tag) with exactly this full sha."""
    name, src = pkg.get("name", "?"), pkg.get("source") or ""
    m = re.fullmatch(re.escape(f"git+{EXTRA_URL}/{name}") + r"\?tag=([^#&]+)#([0-9a-f]{40})", src)
    if not m: return False
    t = re.fullmatch(EXTRA_TAG_RE, m.group(1))
    return bool(t and t.group(1) == name and t.group(2) == pkg.get("version") and extra.get((name, m.group(1)), ("",))[0] == m.group(2))

def core_ok(pkg: dict, core: dict):
    """Class CORE: the FreeSynergy/Blinc tag URL with an approved `<tag> <sha>`."""
    m = re.fullmatch(re.escape("git+" + URL) + r"\?tag=([^#&]+)#([0-9a-f]{40})", pkg.get("source") or "")
    return bool(m and core.get(m.group(1)) == m.group(2))

def lock_errors(text: str, approved, label: str = "Cargo.lock"):
    try: doc = tomllib.loads(text)
    except tomllib.TOMLDecodeError as e: return [f"{label}: not valid TOML ({e})"]
    core, extra = approved
    errors, used, used_extra, bad = [], set(), {}, 0
    now = today()
    for t, (_, exp) in sorted(core.items()):
        if exp is not None and exp < now:
            errors.append(f"{label}: approval of {t} expired on {exp}: finish the transition and run scripts/approve-blinc.sh remove {t} (or renew with add --expires)")
    for (nm, t), (_, _, exp) in sorted(extra.items()):
        if exp is not None and exp < now:
            errors.append(f"{label}: approval of extra {nm} {t} expired on {exp}: finish the transition and run scripts/approve-blinc.sh remove-extra {nm} {t} (or renew with add-extra --expires)")
    core = {t: s for t, (s, exp) in core.items() if exp is None or exp >= now}              # expired entries approve nothing
    extra = {k: (s, b) for k, (s, b, exp) in extra.items() if exp is None or exp >= now}
    want = ", ".join(f"{t} ({s[:12]})" for t, s in sorted(core.items())) or "none"
    want_x = ", ".join(f"{n} {t} ({s[0][:12]})" for (n, t), s in sorted(extra.items())) or "none"
    for pkg in doc.get("package", []):
        if not is_blinc(pkg): continue
        name, src = pkg.get("name", "?"), pkg.get("source")
        if name in EXTRA_NAMES:
            if extra_ok(pkg, extra): used_extra.setdefault(name, set()).add(src); continue
            errors.append(f"{label}: package `{name}` {pkg.get('version', '')}: class EXTRA allows only git+{EXTRA_URL}/{name}?tag=fs-{name}-{pkg.get('version', '<version>')}-<n>#<sha>, "
                          f"approved: {want_x}; source is {src or 'none (a path dependency)'}")
            bad += 1
            continue
        if core_ok(pkg, core): used.add(src); continue
        m = re.fullmatch(re.escape("git+" + URL) + r"\?tag=([^#&]+)#([0-9a-f]{40})", src or "")
        why = ("no source (a path dependency)" if src is None else
               f"tag {m.group(1)} is at {m.group(2)[:12]}, approved is {core.get(m.group(1), 'not approved')}" if m else
               f"source {src}")
        errors.append(f"{label}: package `{name}` {pkg.get('version', '')}: {why}")
        bad += 1
    if bad:
        errors.append(f"{label}: {bad} Blinc package(s) not from the approved source; allowed only as git+{URL}?tag=<approved>#<sha>, "
                      f"approved: {want} (class EXTRA, only {', '.join(EXTRA_NAMES)}: approved: {want_x}). Fix: {FIX}")
    if len(used) > 1:
        errors.append(f"{label}: two Blinc sources in one lock: {', '.join(sorted(used))}")
    for nm, srcs in sorted(used_extra.items()):
        if len(srcs) > 1: errors.append(f"{label}: two sources for {nm} in one lock: {', '.join(sorted(srcs))}")
    return errors

def check_repo_lock(repo: Path, approved_file: Path = APPROVED):
    """Errors for `<repo>/Cargo.lock` (none when it does not exist)."""
    lock = repo / "Cargo.lock"
    if not lock.is_file(): return []
    try: approved = load_approved(approved_file)
    except (OSError, ValueError) as e: return [f"blinc-approved: {e}"]
    return lock_errors(lock.read_text(encoding="utf-8"), approved)

def main(argv):
    args, approved_file = argv[1:], APPROVED
    if args[:1] == ["--approved"] and len(args) >= 2: approved_file, args = Path(args[1]), args[2:]
    if len(args) != 1: print(__doc__, file=sys.stderr); return 2
    try: approved = load_approved(approved_file)
    except (OSError, ValueError) as e: print(f"ERROR blinc-approved: {e}", file=sys.stderr); return 1
    a = args[0]
    if a == "-": text, label = sys.stdin.read(), "Cargo.lock"
    else:
        p = Path(a)
        if p.is_dir():
            p = p / "Cargo.lock"
            if not p.is_file(): print(f"blinc lock ok (no Cargo.lock in {a}: nothing to check)"); return 0
        try: text, label = p.read_text(encoding="utf-8"), str(p)
        except OSError as e: print(f"ERROR cannot read {p}: {e.strerror or e}", file=sys.stderr); return 1
    errors = lock_errors(text, approved, label)
    for e in errors: print("ERROR", e)
    if not errors: print(f"blinc lock ok ({label})")
    return 1 if errors else 0

if __name__ == "__main__":
    sys.exit(main(sys.argv))
