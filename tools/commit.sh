#!/usr/bin/env bash
# Commit your own files only, after checking that HEAD plus them builds (docs/08-dev-loop.md).
#
#   tools/commit.sh -m MSG [--no-build] FILE...
#
# Several agents edit this one checkout: `git add -A`, `git add .` and `git commit -a` would
# commit their half-done work. This refuses when anything is already staged, builds HEAD plus
# exactly FILE... through the queue (`tools/rbq build --with FILE...`: a clean copy, so other
# agents' edits neither break nor rescue your build) when a file can affect the build
# (crates/, data/, Cargo.*), then stages and commits only those paths (`git commit -- FILE...`).
# Deleted files are committed as deletions but cannot be part of the build check.
# --no-build skips the check (docs-only commits skip it by themselves).
set -euo pipefail

msg=; build=1; files=()
while [ $# -gt 0 ]; do
    case "$1" in
        -m) msg=$2; shift 2 ;;
        --no-build) build=0; shift ;;
        -h|--help) sed -n '2,13p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
        --) shift; files+=("$@"); break ;;
        *) files+=("$1"); shift ;;
    esac
done
[ -n "$msg" ] || { echo "commit.sh: -m MSG is required" >&2; exit 2; }
[ ${#files[@]} -gt 0 ] || { echo "commit.sh: name the files to commit" >&2; exit 2; }
repo=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
cd "$repo"

staged=$(git diff --cached --name-only)
if [ -n "$staged" ]; then
    echo "commit.sh: other changes are already staged (someone's git add?); not committing:" >&2
    echo "$staged" | sed 's/^/  /' >&2
    echo "commit.sh: unstage them (git restore --staged PATH) only if they are yours" >&2
    exit 1
fi

present=(); needs_build=0
for f in "${files[@]}"; do
    if [ -f "$f" ]; then present+=("$f")
    elif ! git ls-files --error-unmatch -- "$f" >/dev/null 2>&1; then
        echo "commit.sh: $f: neither a file nor tracked" >&2; exit 2
    fi
    case "$f" in crates/*|data/*|Cargo.toml|Cargo.lock) needs_build=1 ;; esac
done
if [ $build = 1 ] && [ $needs_build = 1 ] && [ ${#present[@]} -gt 0 ]; then
    echo "commit.sh: building HEAD + ${#present[@]} file(s) through the queue" >&2
    out=$("$repo/tools/rbq" build --with "${present[@]}") || { echo "commit.sh: the build fails; not committing" >&2; exit 1; }
    bin=${out##*$'\n'}  # last line: the binary's path
    # pack data changed: check each touched pack without simulating (rb check-pack, ~0.1 s)
    packs=$(printf '%s\n' "${present[@]}" | sed -n 's|^data/eras/\([^/]*\)/.*|\1|p' | sort -u)
    for p in $packs; do
        "$bin" check-pack "$repo/data/eras/$p" >&2 || { echo "commit.sh: rb check-pack data/eras/$p fails; not committing" >&2; exit 1; }
    done
fi
git add -- "${files[@]}"
git commit -q -m "$msg" -- "${files[@]}"
git log --oneline -1
