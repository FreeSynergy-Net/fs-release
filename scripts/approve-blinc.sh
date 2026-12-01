#!/usr/bin/env bash
# Maintain the approved fs-blinc tags (scripts/blinc-approved.txt, read by the lock gate scripts/check_blinc_lock.py).
#   scripts/approve-blinc.sh list
#   scripts/approve-blinc.sh add <fs-blinc-N[.M]> [--expires YYYY-MM-DD]   approve one more tag (transition: two tags at once)
#   scripts/approve-blinc.sh remove <tag>                                  take a tag out again
#   scripts/approve-blinc.sh replace <tag>   (also: approve-blinc.sh <tag>)  exactly this one tag is approved afterwards
#   scripts/approve-blinc.sh add-extra <name> <tag> <sha> <base-sha> [--expires YYYY-MM-DD]   class EXTRA (one of the four fixed fork names)
#   scripts/approve-blinc.sh remove-extra <name> <tag>
# add-extra checks against the fork ($FS_BLINC_EXTRA_URL/<name>, default https://github.com/FreeSynergy-Net): tag <tag> peels to <sha>,
# and <sha> is <base-sha> or has <base-sha> as its ONLY parent; the new file must load with the gate (names, shapes, duplicates).
# Only after the owner (Opus) approved the tag. The full sha is the commit the tag peels to (annotated tag ^{}), read with
# `git ls-remote` from $FS_BLINC_URL (default https://github.com/FreeSynergy-Net/Blinc, the unchanged mirror); a missing tag is an error.
# The sha must also be reachable from upstream main ($FS_UPSTREAM_URL, default https://github.com/project-blinc/Blinc): an own commit is refused. The file
# is rewritten atomically (temp file + mv); comment lines stay. An entry with `--expires` gets `# expires YYYY-MM-DD`;
# the gate is red for everyone once that day has passed. Programs then move with scripts/bump-components.sh and `cargo update`.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
file="$here/blinc-approved.txt"
usage() { echo "usage: approve-blinc.sh list | add <tag> [--expires YYYY-MM-DD] | remove <tag> | replace <tag> | add-extra <name> <tag> <sha> <base-sha> [--expires YYYY-MM-DD] | remove-extra <name> <tag>" >&2; exit 2; }
check_tag() { [[ "$1" =~ ^fs-blinc-[0-9]+(\.[0-9]+)?$ ]] || { echo "not an fs-blinc tag: $1" >&2; exit 2; }; }
sha_of() {
  local url="${FS_BLINC_URL:-https://github.com/FreeSynergy-Net/Blinc}" sha
  sha="$(git ls-remote --tags "$url" "refs/tags/$1^{}" | awk '{print $1}')"
  [ -n "$sha" ] || sha="$(git ls-remote --tags "$url" "refs/tags/$1" | awk '{print $1}')"   # lightweight tag
  [[ "$sha" =~ ^[0-9a-f]{40}$ ]] || { echo "tag $1 not found in $url" >&2; exit 1; }
  upstream_has "$1" "$sha"
  printf '%s' "$sha"
}
# upstream_has TAG SHA: Pattern: Guard - proves SHA (fetched through TAG) is an ancestor of (or is) upstream main, else exit 1 (only the unchanged mirror may be approved)
upstream_has() {
  local up="${FS_UPSTREAM_URL:-https://github.com/project-blinc/Blinc}" t
  t="$(mktemp -d)"
  git init -q --bare "$t/r"
  git -C "$t/r" fetch -q --filter=blob:none "$up" "refs/heads/main:refs/heads/up" 2>/dev/null \
    || { rm -rf "$t"; echo "cannot read main of upstream $up" >&2; exit 1; }
  git -C "$t/r" fetch -q --filter=blob:none "${FS_BLINC_URL:-https://github.com/FreeSynergy-Net/Blinc}" "refs/tags/$1:refs/tags/m" 2>/dev/null || true
  git -C "$t/r" merge-base --is-ancestor "$2" refs/heads/up 2>/dev/null \
    || { rm -rf "$t"; echo "refused: $2 is not reachable from upstream main ($up): own commit, not an unchanged mirror" >&2; exit 1; }
  rm -rf "$t"
}
# entries_without TAG: the file without the entry of TAG (comments and other entries stay)
entries_without() { awk -v t="$1" '$1 != t' "$file"; }
write() { cat > "$file.new"; mv "$file.new" "$file"; }
# write_checked: like write, but the new file must load with the gate (one definition of names and shapes); otherwise the old file stays
write_checked() { cat > "$file.new"; python3 -I "$here/check_blinc_lock.py" --approved "$file.new" - </dev/null >/dev/null || { rm -f "$file.new"; echo "refused: the new approved file would not load" >&2; exit 1; }; mv "$file.new" "$file"; }
full_sha() { [[ "$1" =~ ^[0-9a-f]{40}$ ]] || { echo "not a full 40-hex sha: $1" >&2; exit 2; }; }
cmd="${1:-}"; [ -n "$cmd" ] || usage
case "$cmd" in
  list) grep -v '^[[:space:]]*\(#\|$\)' "$file" || true ;;
  add)
    tag="${2:-}"; [ -n "$tag" ] || usage; check_tag "$tag"; shift 2
    exp=""
    if [ "${1:-}" = "--expires" ]; then
      exp="${2:-}"
      [[ "$exp" =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}$ ]] && date -d "$exp" >/dev/null 2>&1 || { echo "bad date for --expires: $exp (YYYY-MM-DD)" >&2; exit 2; }
      shift 2
    fi
    [ $# -eq 0 ] || usage
    sha="$(sha_of "$tag")"
    { entries_without "$tag"; echo "$tag $sha${exp:+  # expires $exp}"; } | write
    echo "approved: $tag $sha${exp:+ (expires $exp)}" ;;
  remove)
    tag="${2:-}"; [ -n "$tag" ] || usage; check_tag "$tag"
    grep -q "^${tag}[[:space:]]" "$file" || { echo "tag $tag is not approved" >&2; exit 1; }
    entries_without "$tag" | write
    echo "removed: $tag" ;;
  add-extra)
    name="${2:-}"; tag="${3:-}"; sha="${4:-}"; base="${5:-}"; [ -n "$base" ] || usage; shift 5
    [[ "$name" =~ ^blinc_[a-z_]+$ ]] || { echo "not an EXTRA name: $name" >&2; exit 2; }
    [[ "$tag" == "fs-$name-"* ]] || { echo "tag must start with fs-$name-: $tag" >&2; exit 2; }
    full_sha "$sha"; full_sha "$base"
    exp=""
    if [ "${1:-}" = "--expires" ]; then
      exp="${2:-}"
      [[ "$exp" =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}$ ]] && date -d "$exp" >/dev/null 2>&1 || { echo "bad date for --expires: $exp (YYYY-MM-DD)" >&2; exit 2; }
      shift 2
    fi
    [ $# -eq 0 ] || usage
    url="${FS_BLINC_EXTRA_URL:-https://github.com/FreeSynergy-Net}/$name"
    got="$(git ls-remote --tags "$url" "refs/tags/$tag^{}" | awk '{print $1}')"
    [ -n "$got" ] || got="$(git ls-remote --tags "$url" "refs/tags/$tag" | awk '{print $1}')"
    [ "$got" = "$sha" ] || { echo "tag $tag in $url is at '${got:-nothing}', not $sha" >&2; exit 1; }
    tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
    git init -q --bare "$tmp/r"; git -C "$tmp/r" fetch -q "$url" "refs/tags/$tag:refs/tags/x" || { echo "cannot fetch $tag from $url" >&2; exit 1; }
    if [ "$sha" != "$base" ]; then
      parents="$(git -C "$tmp/r" rev-list --parents -n1 "$sha" | cut -d' ' -f2-)"
      [ "$parents" = "$base" ] || { echo "$sha is not $base and its parent(s) are '$parents': one fork commit on the upstream sha only" >&2; exit 1; }
    fi
    { awk -v n="$name" -v t="$tag" '!($1 == "extra" && $2 == n && $3 == t)' "$file"
      echo "extra $name $tag $sha  # base $base${exp:+ expires $exp}"; } | write_checked
    echo "approved: extra $name $tag $sha (base $base)${exp:+ (expires $exp)}" ;;
  remove-extra)
    name="${2:-}"; tag="${3:-}"; [ -n "$tag" ] || usage
    awk -v n="$name" -v t="$tag" '$1 == "extra" && $2 == n && $3 == t {f=1} END {exit !f}' "$file" || { echo "extra $name $tag is not approved" >&2; exit 1; }
    awk -v n="$name" -v t="$tag" '!($1 == "extra" && $2 == n && $3 == t)' "$file" | write
    echo "removed: extra $name $tag" ;;
  replace|fs-blinc-*)
    if [ "$cmd" = replace ]; then tag="${2:-}"; else tag="$cmd"; fi
    [ -n "$tag" ] || usage; check_tag "$tag"
    sha="$(sha_of "$tag")"
    { grep -E '^(#|extra[[:space:]])' "$file" || true; echo "$tag $sha"; } | write
    echo "approved (only): $tag $sha" ;;
  *) usage ;;
esac
