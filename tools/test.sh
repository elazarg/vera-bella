#!/usr/bin/env bash
# The workspace tests with every test binary running at once (docs/08-dev-loop.md).
#
#   tools/test.sh [cargo test selection flags, e.g. -p rb-senses] [-- test filter/flags]
#
# `cargo test` runs its test binaries one after another, so the wall time is the sum of the
# slowest test of each binary. This builds them as `cargo test --release` does, then runs all
# of them in parallel; each binary still runs its tests on all cores. Prints one line per binary
# (time, result) and the output of the failing ones; exits non-zero when a test fails. Doc tests
# are not run (the workspace has none; `cargo test --release --doc` runs them).
# RB_PROFILE=fast uses the incremental `fast` profile (rebuilds in seconds; Cargo.toml).
# RB_TEST_ROOT=DIR tests the source tree in DIR instead of this checkout (`tools/refbin.sh
# --test`, used by `tools/rbq test`).
set -uo pipefail

cargo_args=()
while [ $# -gt 0 ] && [ "$1" != "--" ]; do cargo_args+=("$1"); shift; done
[ "${1:-}" = "--" ] && shift
test_args=("$@")

cd "${RB_TEST_ROOT:-$(git -C "$(dirname "$0")" rev-parse --show-toplevel)}" || exit 2
bins=$(cargo test --profile "${RB_PROFILE:-release}" --no-run --message-format=json "${cargo_args[@]}" | sed -n 's/.*"executable":"\([^"]*\)".*/\1/p') || exit 2
[ -n "$bins" ] || { echo "test.sh: no test binaries" >&2; exit 2; }

out=$(mktemp -d "${XDG_CACHE_HOME:-$HOME/.cache}/rb-test.XXXXXX")
trap 'rm -rf "$out"' EXIT
start=$(date +%s.%N)
i=0
for b in $bins; do
    i=$((i + 1))
    (
        s=$(date +%s.%N)
        "$b" "${test_args[@]}" > "$out/$i.log" 2>&1
        echo $? > "$out/$i.rc"
        printf '%6.1f s  %s\n' "$(echo "$(date +%s.%N) - $s" | bc)" "$(basename "$b" | sed 's/-[0-9a-f]*$//')" > "$out/$i.line"
    ) &
done
wait
fail=0
for j in $(seq 1 $i); do
    rc=$(cat "$out/$j.rc")
    summary=$(grep -E '^test result:' "$out/$j.log" | tail -1 | sed 's/; finished in.*//')
    echo "$(cat "$out/$j.line")  ${summary:-no result (exit $rc)}"
    if [ "$rc" != 0 ]; then fail=1; echo "---- output:"; cat "$out/$j.log"; echo "----"; fi
done
printf 'all test binaries: %.1f s wall\n' "$(echo "$(date +%s.%N) - $start" | bc)"
exit $fail
