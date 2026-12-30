#!/usr/bin/env bash
# The workspace tests with every test binary running at once (docs/08-dev-loop.md).
#
#   tools/test.sh [cargo test selection flags, e.g. -p rb-senses] [-- test filter/flags]
#
# `cargo test` runs its test binaries one after another, so the wall time is the sum of the
# slowest test of each binary. This builds them as `cargo test --release` does, then runs all
# of them in parallel; each binary still runs its tests on all cores. Prints one line per binary
# (time, result) and output on failure or upon explicit --no-capture / --show-output.
# Exits non-zero when a test fails. Doc tests
# are not run (the workspace has none; `cargo test --release --doc` runs them).
# A build that fails prints the compiler's errors (rendered as rustc prints them, the first
# 40 lines per crate; cargo's own message when there is no compiler error, e.g. a manifest or
# build-script failure) and ends with the line `test.sh: BUILD FAILED ...`, exit status 2.
# RB_PROFILE=fast uses the incremental `fast` profile (rebuilds in seconds; Cargo.toml).
# RB_TEST_ROOT=DIR tests the source tree in DIR instead of this checkout (`tools/refbin.sh
# --test`, used by `tools/rbq test`).
set -uo pipefail

# Cross-compile on the queue's clean source copy. Native test executables
# and the browser runner use different targets.
# The browser host alone, for the published viewer (render/LIVE.md, "Any scenario"):
# --live-wasm DIR [cargo flags, e.g. --features zeroing] writes DIR/rb.wasm.
if [ "${1:-}" = --live-wasm ]; then
    set -e
    dest=${2:?absolute output directory required}
    [[ "$dest" == /* ]] || exit 2
    shift 2
    cd "${RB_TEST_ROOT:?use tools/rbq test}"
    cargo build -p rb-harness --example browser --release --target wasm32-unknown-unknown "$@"
    mkdir -p "$dest"
    cp "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/examples/browser.wasm" "$dest/rb.wasm"
    exit 0
fi
if [ "${1:-}" = --browser-wasm ]; then
    set -e
    dest=${2:?absolute output directory required}
    [[ "$dest" == /* ]] || exit 2
    cd "${RB_TEST_ROOT:?use tools/rbq test}"
    cargo build -p rb-harness --example browser --release --target wasm32-unknown-unknown
    mkdir -p "$dest"
    cp "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/examples/browser.wasm" "$dest/"
    python3 tools/wasm-packs "$dest"
    node tools/test-browser.mjs "$dest" "${3:-1904}" "${4:-90}"
    exit 0
fi

cargo_args=()
while [ $# -gt 0 ] && [ "$1" != "--" ]; do cargo_args+=("$1"); shift; done
[ "${1:-}" = "--" ] && shift
test_args=("$@")
show_output=0
for arg in "${test_args[@]}"; do
    case "$arg" in
        --nocapture|--no-capture|--show-output) show_output=1 ;;
    esac
done

cd "${RB_TEST_ROOT:-$(git -C "$(dirname "$0")" rev-parse --show-toplevel)}" || exit 2
out=$(mktemp -d "${TMPDIR:-/tmp}/rb-test.XXXXXX") || exit 2
trap 'rm -rf "$out"' EXIT

cargo test --profile "${RB_PROFILE:-release}" --no-run --message-format=json "${cargo_args[@]}" \
    > "$out/build.json" 2> "$out/build.err"
build_rc=$?
if [ $build_rc != 0 ]; then
    # The compiler's errors, once each (a crate's lib and its test target repeat them), grouped
    # by crate in the order they came, at most 40 lines per crate.
    python3 -I - "$out/build.json" <<'PY'
import json, sys
seen, per = set(), {}
for line in open(sys.argv[1], encoding="utf-8", errors="replace"):
    try:
        m = json.loads(line)
    except ValueError:
        continue
    if m.get("reason") != "compiler-message":
        continue
    msg = m.get("message") or {}
    if msg.get("level") not in ("error", "error: internal compiler error"):
        continue
    text = (msg.get("rendered") or msg.get("message") or "").rstrip("\n")
    if not text or text in seen:
        continue
    seen.add(text)
    crate = m.get("target", {}).get("name") or m.get("package_id", "?")
    per.setdefault(crate, []).extend(text.split("\n"))
for crate, lines in per.items():
    print(f"==== {crate}: compile errors ({len(lines)} lines{', first 40' if len(lines) > 40 else ''})")
    print("\n".join(lines[:40]))
if not per:
    sys.exit(1)
PY
    [ $? = 0 ] || { echo "==== cargo (no compiler error message; last 40 lines of its output)"; grep -v '^ *\(Compiling\|Checking\|Fresh\|Blocking\)' "$out/build.err" | tail -40; }
    echo "test.sh: BUILD FAILED (cargo exit $build_rc): no test was run"
    exit 2
fi
# Cargo also builds normal executables for integration tests (CARGO_BIN_EXE_*).
# Running those as test harnesses invokes the CLI with no command. Use Cargo's
# test flag and preserve paths containing whitespace or JSON escapes.
python3 -I - "$out/build.json" > "$out/bins" <<'PY' || exit 2
import json, os, sys
with open(sys.argv[1], encoding="utf-8") as lines:
    for line in lines:
        msg = json.loads(line)
        if (msg.get("reason") == "compiler-artifact" and msg.get("executable")
                and msg["profile"]["test"]):
            sys.stdout.buffer.write(os.fsencode(msg["executable"]) + b"\0")
PY
mapfile -d '' -t bins < "$out/bins"
[ "${#bins[@]}" -gt 0 ] || { echo "test.sh: no test binaries" >&2; exit 2; }

start=$(date +%s.%N)
i=0
for b in "${bins[@]}"; do
    i=$((i + 1))
    (
        s=$(date +%s.%N)
        "$b" "${test_args[@]}" > "$out/$i.log" 2>&1
        echo $? > "$out/$i.rc"
        awk -v start="$s" -v end="$(date +%s.%N)" -v name="$(basename "$b" | sed 's/-[0-9a-f]*$//')" \
            'BEGIN {printf "%6.1f s  %s\n", end - start, name}' > "$out/$i.line"
    ) &
done
wait
fail=0
for j in $(seq 1 $i); do
    rc=$(cat "$out/$j.rc")
    summary=$(grep -E '^test result:' "$out/$j.log" | tail -1 | sed 's/; finished in.*//')
    echo "$(cat "$out/$j.line")  ${summary:-no result (exit $rc)}"
    if [ "$rc" != 0 ]; then
        fail=1
        echo "---- output:"; cat "$out/$j.log"; echo "----"
    elif [ "$show_output" = 1 ]; then
        # Preserve requested output, including benchmark timings, without
        # duplicating the result line already reported above.
        sed '/^test result:/d' "$out/$j.log"
    fi
done
awk -v start="$start" -v end="$(date +%s.%N)" 'BEGIN {printf "all test binaries: %.1f s wall\n", end - start}'
[ $fail = 0 ] || echo "test.sh: TESTS FAILED"
exit $fail
