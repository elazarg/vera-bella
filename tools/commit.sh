#!/usr/bin/env bash
# Commit your own files only, after checking exactly the tree that is committed (docs/08-dev-loop.md).
#
#   tools/commit.sh -m MSG [--no-build] FILE...
#
# Several agents edit this one checkout: `git add -A`, `git add .` and `git commit -a` would
# commit their half-done work. This writes a candidate commit from a private index: the parent
# (HEAD) plus the working-tree state of exactly FILE... (a tracked FILE that is gone is a
# deletion). One candidate is used throughout: the build (`tools/rbq build --rev CANDIDATE`, a
# clean copy of it, deletions included) when a file can affect it (crates/, data/, Cargo.*),
# `rb check-pack` on the candidate's own copy of each touched pack (other agents' edits in the
# same pack neither break nor rescue it), and the commit itself. HEAD then moves to the
# candidate only if it still is the checked parent and FILE... still hold the checked contents
# (`git update-ref HEAD NEW OLD`); if either moved, this says which and checks a new candidate
# (at most 8 times). A check that passed still holds when HEAD has since moved only in files that
# are no input of the build or the pack check (docs/, render/, tools/: anything but crates/,
# data/, Cargo.*) and FILE... are as checked: the candidate is rewritten on the new HEAD and not
# built again (eight agents commit to this checkout; a notes commit must not cost each of them
# a build). Afterwards the index entries of FILE... (only those) are set to the commit;
# nobody else's staged or unstaged changes are read or touched. No commit hooks are run.
# --no-build skips the check (docs-only commits skip it by themselves).
set -euo pipefail

msg=; build=1; files=()
while [ $# -gt 0 ]; do
    case "$1" in
        -m) msg=$2; shift 2 ;;
        --no-build) build=0; shift ;;
        -h|--help) sed -n '2,17p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
        --) shift; files+=("$@"); break ;;
        *) files+=("$1"); shift ;;
    esac
done
[ -n "$msg" ] || { echo "commit.sh: -m MSG is required" >&2; exit 2; }
[ ${#files[@]} -gt 0 ] || { echo "commit.sh: name the files to commit" >&2; exit 2; }
repo=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
cd "$repo"
rbq=${RB_COMMIT_RBQ:-$repo/tools/rbq}   # (a fixture's stand-in, tools/test-commit.sh)

work=$(mktemp -d "${TMPDIR:-/tmp}/commit-sh.XXXXXX")
trap 'rm -rf "$work"' EXIT
printf '%s\n' "$msg" | git stripspace >"$work/msg"
[ -s "$work/msg" ] || { echo "commit.sh: empty message" >&2; exit 2; }

needs_build=0
for f in "${files[@]}"; do
    case "$f" in crates/*|data/*|Cargo.toml|Cargo.lock) needs_build=1 ;; esac
done
packs=$(printf '%s\n' "${files[@]}" | sed -n 's|^data/eras/\([^/]*\)/.*|\1|p' | sort -u)

# The tree of PARENT with FILE... as they are now in the working tree (private index).
candidate_tree() {
    local parent=$1 idx="$work/index"
    rm -f "$idx"
    GIT_INDEX_FILE=$idx git read-tree "$parent"
    for f in "${files[@]}"; do
        if [ ! -f "$f" ] && [ ! -L "$f" ] && ! GIT_INDEX_FILE=$idx git ls-files --error-unmatch -- "$f" >/dev/null 2>&1; then
            echo "commit.sh: $f: neither a file nor tracked in $parent" >&2; return 2
        fi
    done
    GIT_INDEX_FILE=$idx git update-index --add --remove -- "${files[@]}"
    GIT_INDEX_FILE=$idx git write-tree
}

# Build the candidate and check its packs; 0 when it passes.
check() {
    local commit=$1 out bin p d
    [ $build = 1 ] && [ $needs_build = 1 ] || return 0
    echo "commit.sh: building candidate ${commit:0:12} through the queue" >&2
    out=$("$rbq" build --rev "$commit" --priority 2 7>&-) || { echo "commit.sh: the build fails; not committing" >&2; return 1; }
    bin=${out##*$'\n'}  # last line: the binary's path
    # pack data changed: check each touched pack of the candidate without simulating (~0.1 s)
    for p in $packs; do
        git cat-file -e "$commit:data/eras/$p" 2>/dev/null || continue  # the whole pack deleted: the build checked it
        d="$work/pack-$p"; rm -rf "$d"; mkdir -p "$d"
        git archive "$commit" "data/eras/$p" | tar -x -C "$d"
        "$bin" check-pack "$d/data/eras/$p" >&2 7>&- || { echo "commit.sh: rb check-pack data/eras/$p (candidate) fails; not committing" >&2; return 1; }
    done
}

# FILE... as they are in a tree: what a passed check was about, whatever the parent.
files_sig() { git ls-tree -r "$1" -- "${files[@]}" | git hash-object --stdin; }

# One checked commit at a time. A commit that lands while another's candidate is being built
# moves HEAD inside the build's inputs, so that candidate has to be built again: with four
# agents committing code at once, every landed commit cost each of the others a build
# (2026-12-11: candidates waiting 16 minutes). Under the lock each commit is built once, in the
# order of arrival, ahead of the queue's experiments (--priority). A commit that needs no build
# (docs, tools) takes no lock: it costs nothing and invalidates nothing. The children do not
# inherit the lock (7>&-): the queue's daemon, if this starts it, would hold it for good.
if [ $build = 1 ] && [ $needs_build = 1 ]; then
    exec 7>"$(git rev-parse --git-common-dir)/rb-commit.lock"
    flock -n 7 || { echo "commit.sh: waiting for another commit's check to finish" >&2; flock 7; }
fi

commit=; checked_parent=; checked_sig=
for attempt in 1 2 3 4 5 6 7 8; do
    parent=$(git rev-parse --verify HEAD)
    tree=$(candidate_tree "$parent")
    if [ "$tree" = "$(git rev-parse "$parent^{tree}")" ]; then
        echo "commit.sh: nothing to commit: ${files[*]} as in HEAD" >&2; exit 1
    fi
    cand=$(git commit-tree "$tree" -p "$parent" -F "$work/msg")
    if [ -n "$checked_parent" ] && [ "$(files_sig "$tree")" = "$checked_sig" ] \
        && ! git diff --name-only "$checked_parent" "$parent" | grep -qE '^(crates/|data/|Cargo\.(toml|lock)$)'; then
        echo "commit.sh: HEAD moved only outside the build's inputs (${checked_parent:0:12} -> ${parent:0:12}); the check holds" >&2
    else
        check "$cand" || exit 1
        checked_parent=$parent; checked_sig=$(files_sig "$tree")
    fi
    now_tree=$(candidate_tree "$parent")
    if [ "$now_tree" != "$tree" ]; then
        echo "commit.sh: changed while being checked, checking again: $(git diff-tree -r --name-only "$tree" "$now_tree" | tr '\n' ' ')" >&2
        continue
    fi
    if git update-ref -m "commit (commit.sh): $(head -n1 "$work/msg")" HEAD "$cand" "$parent" 2>/dev/null; then
        commit=$cand; break
    fi
    echo "commit.sh: HEAD moved (${parent:0:12} -> $(git rev-parse --short=12 HEAD)) while being checked; checking again on the new HEAD" >&2
done
[ -n "$commit" ] || { echo "commit.sh: inputs kept moving; not committed" >&2; exit 1; }

# The index entries of FILE... to the commit (git status agrees); retried while another git
# command holds the index lock.
for i in 1 2 3 4 5 6 7 8 9 10; do
    git reset -q "$commit" -- "${files[@]}" 2>/dev/null && break
    [ $i = 10 ] && echo "commit.sh: committed, but could not update the index; run: git reset -q $commit -- ${files[*]}" >&2
    sleep 0.5
done
git log --oneline -1 "$commit"
