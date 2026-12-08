#!/usr/bin/env bash
# Reference binaries, built once per commit and reused (docs/08-dev-loop.md).
#
#   tools/refbin.sh [REV] [--with PATH...]
#   tools/refbin.sh [REV] [--with PATH...] --test [-- tools/test.sh ARGS]
#
# Prints the path of an `rb` binary built from commit REV (default HEAD), from a clean copy of
# the commit: nobody's uncommitted changes are in it. With --with, the listed files are taken
# from the working tree instead (HEAD plus only *your* edits, while other agents edit the same
# tree); the cache key then includes their content. $RB_REF_WITH_ROOT (default: the repository)
# is the directory the --with files are read from (tools/rbq passes a snapshot taken at submit).
# --test runs tools/test.sh on the same clean copy, under the lock, and prints its report
# instead of a path (the copy must not change while the tests read data files from it).
#
# Cache: $RB_REF_CACHE (default ~/.cache/rb-ref)
#   bin/<key>/rb   the binaries (about 3 MB each; the newest $RB_REF_KEEP, default 16, are kept)
#   src/           one reused source copy; only files that changed are rewritten, so Cargo
#                  rebuilds only the crates a commit touches
#   target/        the shared target directory (about 0.6 GB)
# Builds are serialised with a lock, so concurrent agents can call this at the same time.
# Cleanup: rm -rf ~/.cache/rb-ref
set -euo pipefail

rev=HEAD
with=()
test=0
test_args=()
while [ $# -gt 0 ]; do
    case "$1" in
        --with) shift; while [ $# -gt 0 ] && [ "${1#--}" = "$1" ]; do with+=("$1"); shift; done ;;
        --test) test=1; shift ;;
        --) shift; test_args=("$@"); break ;;
        -h|--help) sed -n '2,23p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
        *) rev=$1; shift ;;
    esac
done

repo=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
sha=$(git -C "$repo" rev-parse --verify "$rev^{commit}")
root=${RB_REF_CACHE:-$HOME/.cache/rb-ref}
keep=${RB_REF_KEEP:-16}
wroot=${RB_REF_WITH_ROOT:-$repo}

key=$sha
if [ ${#with[@]} -gt 0 ]; then
    for f in "${with[@]}"; do [ -f "$wroot/$f" ] || { echo "refbin: no file $f in $wroot" >&2; exit 2; }; done
    key=$sha-$(cd "$wroot" && for f in "${with[@]}"; do printf '%s\0' "$f"; cat "$f"; done | sha256sum | cut -c1-12)
fi
out=$root/bin/$key/rb
[ $test = 0 ] && [ -x "$out" ] && { touch "$out"; echo "$out"; exit 0; }

mkdir -p "$root/bin" "$root/src"
exec 9>"$root/lock"
flock 9
[ $test = 0 ] && [ -x "$out" ] && { touch "$out"; echo "$out"; exit 0; }

stage=$root/stage
rm -rf "$stage"; mkdir -p "$stage"
git -C "$repo" archive "$sha" | tar -x -C "$stage"
for f in "${with[@]}"; do mkdir -p "$stage/$(dirname "$f")"; cp "$wroot/$f" "$stage/$f"; done
# Copy by checksum without times: unchanged files keep their old mtime (Cargo skips their
# crates), changed files get the current time (Cargo rebuilds them, even for an older commit).
rsync -r --checksum --delete "$stage/" "$root/src/"
rm -rf "$stage"

export RB_BUILD_ID="${sha:0:12}$([ ${#with[@]} -gt 0 ] && echo "+with-${key##*-}" || true)"
if [ $test = 1 ]; then
    echo "refbin: testing $key" >&2
    RB_TEST_ROOT="$root/src" CARGO_TARGET_DIR="$root/target" "$repo/tools/test.sh" "${test_args[@]}"
    exit $?
fi
echo "refbin: building $key" >&2
CARGO_TARGET_DIR="$root/target" cargo build --release --quiet --manifest-path "$root/src/Cargo.toml" -p rb-harness --bin rb >&2
mkdir -p "$(dirname "$out")"
cp "$root/target/release/rb" "$out.tmp"
mv "$out.tmp" "$out"

# Keep the newest $keep binaries.
ls -1dt "$root"/bin/*/ 2>/dev/null | tail -n +$((keep + 1)) | xargs -r rm -rf
echo "$out"
