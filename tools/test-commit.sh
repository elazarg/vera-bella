#!/usr/bin/env bash
# Regression test of tools/commit.sh on a disposable repository (no queue, no cargo): a stand-in
# rbq "builds" a candidate by checking out its tree (fails when crates/req.rs is missing) and a
# stand-in rb checks a pack directory (every `needs = X` of a pack file must be defined by some
# `defines = X` in the same directory). Usage: tools/test-commit.sh (exit 0: every case passed).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
t=$(mktemp -d "${TMPDIR:-/tmp}/test-commit.XXXXXX")
trap 'rm -rf "$t"' EXIT
fail() { echo "FAIL: $*" >&2; exit 1; }

mkdir -p "$t/fake"
cat >"$t/fake/rb" <<'EOF'
#!/usr/bin/env bash
# rb check-pack DIR
[ "$1" = check-pack ] || exit 2
for need in $(cat "$2"/*.toml | sed -n 's/^needs = //p'); do
    grep -qx "defines = $need" "$2"/*.toml || { echo "check-pack: $need undefined" >&2; exit 1; }
done
EOF
cat >"$t/fake/rbq" <<'EOF'
#!/usr/bin/env bash
# rbq build --rev C
[ "$1 $2" = "build --rev" ] || exit 2
echo "$3" >>"$FAKE_LOG"
d=$(mktemp -d); git archive "$3" | tar -x -C "$d"
[ -f "$d/crates/req.rs" ] || { echo "build: crates/req.rs missing" >&2; rm -rf "$d"; exit 1; }
rm -rf "$d"
if [ -n "${FAKE_DURING_BUILD:-}" ] && [ ! -e "$FAKE_LOG.hooked" ]; then touch "$FAKE_LOG.hooked"; bash -c "$FAKE_DURING_BUILD"; fi
[ -z "${FAKE_BUILD_SLEEP:-}" ] || sleep "$FAKE_BUILD_SLEEP"
echo "$FAKE_BIN"
EOF
chmod +x "$t/fake/rb" "$t/fake/rbq"
export RB_COMMIT_RBQ=$t/fake/rbq FAKE_BIN=$t/fake/rb

setup() {
    r=$t/repo; rm -rf "$r" "$t/log" "$t/log.hooked"; mkdir -p "$r/tools" "$r/crates" "$r/data/eras/x" "$r/docs"
    cp "$here/commit.sh" "$r/tools/"
    cd "$r"; git init -q; git config user.email t@t; git config user.name t
    echo 'fn main() {}' >crates/req.rs; echo 'pub fn a() {}' >crates/a.rs
    printf 'defines = foo\n' >data/eras/x/base.toml; printf 'needs = foo\n' >data/eras/x/mine.toml
    echo doc >docs/d.md
    git add -A; git commit -qm init
    export FAKE_LOG=$t/log; unset FAKE_DURING_BUILD
}
head_msg() { git log -1 --format=%s; }

# 1. another agent's broken edit in the same pack does not block a valid commit
setup
printf 'needs = nowhere\n' >data/eras/x/other.toml          # unrelated, untracked, broken
printf 'needs = foo\n# mine\n' >data/eras/x/mine.toml
tools/commit.sh -m "c1" data/eras/x/mine.toml >/dev/null || fail "1: valid commit blocked by an unrelated pack edit"
[ "$(head_msg)" = c1 ] || fail "1: not committed"
git show HEAD --name-only --format= | grep -qx data/eras/x/mine.toml || fail "1: file not in the commit"
git show HEAD --name-only --format= | grep -q other.toml && fail "1: unrelated file committed"

# 2. ... nor supplies a definition the candidate lacks
setup
printf 'defines = bar\n' >data/eras/x/other.toml              # defines bar, not selected
printf 'needs = bar\n' >data/eras/x/mine.toml
tools/commit.sh -m "c2" data/eras/x/mine.toml >/dev/null 2>&1 && fail "2: candidate missing a definition was committed"
[ "$(head_msg)" = init ] || fail "2: HEAD moved"

# 3. a deleted required file is part of the build
setup
rm crates/req.rs
tools/commit.sh -m "c3" crates/req.rs >/dev/null 2>&1 && fail "3: deletion of a required file committed"
[ "$(head_msg)" = init ] || fail "3: HEAD moved"
# ... and a harmless deletion is committed as one
git checkout -q -- crates/req.rs; rm crates/a.rs
tools/commit.sh -m "c3b" crates/a.rs >/dev/null || fail "3b: deletion not committed"
git cat-file -e HEAD:crates/a.rs 2>/dev/null && fail "3b: deleted file still in HEAD"
git ls-files --error-unmatch crates/a.rs >/dev/null 2>&1 && fail "3b: deleted file still in the index"

# 4. a selected file edited while the build waits: checked again, the new contents committed
setup
echo 'pub fn a() { 1; }' >crates/a.rs
export FAKE_DURING_BUILD="echo 'pub fn a() { 2; }' >$t/repo/crates/a.rs"
tools/commit.sh -m "c4" crates/a.rs >/dev/null 2>"$t/err4" || fail "4: not committed"
grep -q "changed while being checked" "$t/err4" || fail "4: change not reported"
[ "$(wc -l <"$t/log")" = 2 ] || fail "4: not built twice"
[ "$(git show HEAD:crates/a.rs)" = 'pub fn a() { 2; }' ] || fail "4: committed contents not the last checked"
[ "$(tail -1 "$t/log")" = "$(git rev-parse HEAD)" ] || fail "4: committed commit is not the one built"

# 5. HEAD moved while the build waits, in a file outside the build's inputs (docs): the check
# holds, the candidate is rewritten on the new HEAD and not built again, the other commit kept
setup
echo 'pub fn a() { 5; }' >crates/a.rs; echo other >docs/d.md
export FAKE_DURING_BUILD="cd $t/repo && git commit -qm other -- docs/d.md"
tools/commit.sh -m "c5" crates/a.rs >/dev/null 2>"$t/err5" || fail "5: not committed"
grep -q "the check holds" "$t/err5" || fail "5: HEAD move not reported"
[ "$(git log --format=%s -3 | tr '\n' ' ')" = "c5 other init " ] || fail "5: history $(git log --format=%s -3 | tr '\n' ' ')"
[ "$(git show HEAD:docs/d.md)" = other ] || fail "5: the other commit's file lost"
[ "$(wc -l <"$t/log")" = 1 ] || fail "5: built again after a docs-only move"
[ "$(git show HEAD:crates/a.rs)" = 'pub fn a() { 5; }' ] || fail "5: committed contents"

# 5b. HEAD moved in a build input (crates/): checked again on the new HEAD, the commit built
setup
echo 'pub fn a() { 5; }' >crates/a.rs; echo 'pub fn b() {}' >crates/b.rs
export FAKE_DURING_BUILD="cd $t/repo && git add crates/b.rs && git commit -qm other -- crates/b.rs"
tools/commit.sh -m "c5b" crates/a.rs >/dev/null 2>"$t/err5b" || fail "5b: not committed"
grep -q "HEAD moved" "$t/err5b" || fail "5b: HEAD move not reported"
[ "$(git log --format=%s -3 | tr '\n' ' ')" = "c5b other init " ] || fail "5b: history $(git log --format=%s -3 | tr '\n' ' ')"
[ "$(wc -l <"$t/log")" = 2 ] || fail "5b: not built twice"
[ "$(tail -1 "$t/log")" = "$(git rev-parse HEAD)" ] || fail "5b: committed commit is not the one built"

# 5c. HEAD moved outside the build AND the file changed meanwhile: checked again
setup
echo 'pub fn a() { 5; }' >crates/a.rs; echo other >docs/d.md
export FAKE_DURING_BUILD="cd $t/repo && git commit -qm other -- docs/d.md && echo 'pub fn a() { 6; }' >crates/a.rs"
tools/commit.sh -m "c5c" crates/a.rs >/dev/null 2>"$t/err5c" || fail "5c: not committed"
[ "$(wc -l <"$t/log")" = 2 ] || fail "5c: changed contents not built"
[ "$(git show HEAD:crates/a.rs)" = 'pub fn a() { 6; }' ] || fail "5c: committed contents not the last checked"
[ "$(tail -1 "$t/log")" = "$(git rev-parse HEAD)" ] || fail "5c: committed commit is not the one built"

# 6. others' staged and unstaged changes are left alone; docs-only commits skip the build
setup
echo staged >crates/req.rs; git add crates/req.rs
echo unstaged >data/eras/x/base.toml
echo newdoc >docs/d.md
tools/commit.sh -m "c6" docs/d.md >/dev/null || fail "6: not committed"
[ -s "$t/log" ] && fail "6: docs-only commit built"
[ "$(git show HEAD --name-only --format=)" = docs/d.md ] || fail "6: commit holds more than docs/d.md"
[ "$(git diff --cached --name-only)" = crates/req.rs ] || fail "6: someone's staged change lost: $(git diff --cached --name-only)"
[ "$(git diff --name-only)" = data/eras/x/base.toml ] || fail "6: unstaged changes: $(git diff --name-only)"
tools/commit.sh -m "c6b" docs/d.md >/dev/null 2>&1 && fail "6b: empty commit made"

# 7. two checked commits at once: the second waits for the first, and each is built once
setup
echo 'pub fn a() { 7; }' >crates/a.rs; echo 'pub fn b() {}' >crates/b.rs
export FAKE_BUILD_SLEEP=1
tools/commit.sh -m "c7a" crates/a.rs >/dev/null 2>"$t/err7a" & p1=$!
sleep 0.4
tools/commit.sh -m "c7b" crates/b.rs >/dev/null 2>"$t/err7b" || fail "7: the second was not committed"
wait $p1 || fail "7: the first was not committed"
unset FAKE_BUILD_SLEEP
[ "$(git log --format=%s -3 | tr '\n' ' ')" = "c7b c7a init " ] || fail "7: history $(git log --format=%s -3 | tr '\n' ' ')"
[ "$(wc -l <"$t/log")" = 2 ] || fail "7: built $(wc -l <"$t/log") times, not once each"
grep -q "waiting for another commit" "$t/err7b" || fail "7: the second did not wait"
[ "$(tail -1 "$t/log")" = "$(git rev-parse HEAD)" ] || fail "7: the commit that landed last is not the one built last"

echo "test-commit: all cases passed"
