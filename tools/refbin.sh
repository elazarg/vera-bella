#!/usr/bin/env bash
# Reference binaries, built once per state of the build's inputs and reused (docs/08-dev-loop.md).
#
#   tools/refbin.sh [REV] [--with PATH...]
#   tools/refbin.sh [REV] [--with PATH...] --test [-- tools/test.sh ARGS]
#   tools/refbin.sh [REV] [--with PATH...] --key     print the cache key only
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
#   bin/<key>/rb   the binaries (about 7 MB each; the newest $RB_REF_KEEP, default 32, are kept);
#                  <key> is the newest commit up to REV that changed crates/, data/ or Cargo.*
#                  (so every docs-only commit after it shares the binary), plus a hash of the
#                  --with files; the binary's build id is that commit
#   src/           one reused source copy; only files that changed are rewritten, so Cargo
#                  rebuilds only the crates a commit touches
#   target/        the shared target directory (about 0.6 GB)
# Builds are serialised with a lock, so concurrent agents can call this at the same time.
# Profile: $RB_REF_PROFILE (default `fast`: release with incremental compilation, Cargo.toml).
# Many agents send variants of one source through this one directory, so most of each build is
# the previous one: measured 2026-12-11 on this machine under load, an edit to rb-core rebuilt
# in 13 s and one to rb-doctrine in 5 s, against about 3 minutes with `release`. The results
# are the same bit for bit (checked at c7f1270 on six scenarios of five packs); the binary runs
# somewhat slower. `RB_REF_PROFILE=release` builds as before (for anything timed).
# Cleanup: rm -rf ~/.cache/rb-ref
set -euo pipefail

rev=HEAD
with=()
test=0
keyonly=0
test_args=()
while [ $# -gt 0 ]; do
    case "$1" in
        --with) shift; while [ $# -gt 0 ] && [ "${1#--}" = "$1" ]; do with+=("$1"); shift; done ;;
        --test) test=1; shift ;;
        --key) keyonly=1; shift ;;
        --) shift; test_args=("$@"); break ;;
        -h|--help) sed -n '2,23p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
        *) rev=$1; shift ;;
    esac
done

repo=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
sha=$(git -C "$repo" rev-parse --verify "$rev^{commit}")
root=${RB_REF_CACHE:-$HOME/.cache/rb-ref}
keep=${RB_REF_KEEP:-32}
profile=${RB_REF_PROFILE:-fast}
case "$profile" in
    release) pflag=(--release) ;;
    fast) pflag=(--profile fast) ;;
    *) echo "refbin: RB_REF_PROFILE must be fast or release" >&2; exit 2 ;;
esac
wroot=${RB_REF_WITH_ROOT:-$repo}

# The key is the newest commit, at or before REV, that changed something the build reads
# (BUILD_INPUTS below; the same list as tools/rbq and tools/commit.sh): commits that touch only
# docs, tools or the viewer share one binary, so a notes commit costs nobody a build.
inputs=(crates data Cargo.toml Cargo.lock tools/cache-key-fixture.tsv)
inputs_sig() { git -C "$repo" ls-tree "$1" -- "${inputs[@]}" | git hash-object --stdin; }
bsha=$(git -C "$repo" log -1 --format=%H "$sha" -- "${inputs[@]}" 2>/dev/null || true)
{ [ -n "$bsha" ] && [ "$(inputs_sig "$bsha")" = "$(inputs_sig "$sha")" ]; } || bsha=$sha

key=$bsha
if [ ${#with[@]} -gt 0 ]; then
    for f in "${with[@]}"; do [ -f "$wroot/$f" ] || { echo "refbin: no file $f in $wroot" >&2; exit 2; }; done
    key=$bsha-$(cd "$wroot" && for f in "${with[@]}"; do printf '%s\0' "$f"; cat "$f"; done | sha256sum | cut -c1-12)
fi
[ $keyonly = 1 ] && { echo "$key"; exit 0; }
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

export RB_BUILD_ID="${bsha:0:12}$([ ${#with[@]} -gt 0 ] && echo "+with-${key##*-}" || true)"
if [ $test = 1 ]; then
    echo "refbin: testing $key" >&2
    RB_PROFILE="$profile" RB_TEST_ROOT="$root/src" CARGO_TARGET_DIR="$root/target" "$repo/tools/test.sh" "${test_args[@]}"
    exit $?
fi
echo "refbin: building $key" >&2
if ! CARGO_TARGET_DIR="$root/target" cargo build "${pflag[@]}" --quiet --manifest-path "$root/src/Cargo.toml" -p rb-harness --bin rb >&2; then
    [ "$profile" != release ] || exit 1
    # A real compile error fails again within seconds; a fault of the incremental cache does not.
    echo "refbin: the $profile build failed; building with release" >&2
    profile=release
    CARGO_TARGET_DIR="$root/target" cargo build --release --quiet --manifest-path "$root/src/Cargo.toml" -p rb-harness --bin rb >&2
fi
mkdir -p "$(dirname "$out")"
cp "$root/target/$profile/rb" "$out.tmp"
mv "$out.tmp" "$out"

# Keep the newest $keep binaries.
ls -1dt "$root"/bin/*/ 2>/dev/null | tail -n +$((keep + 1)) | xargs -r rm -rf
echo "$out"
