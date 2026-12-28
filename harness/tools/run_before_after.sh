#!/bin/sh
# Runs the model on the `security` suite twice: on draft 0.30 (commit 415326f, before
# `http.redirect`, `http.with_cookie` and `http.json` changed) and on the working tree, with
# the same tasks, the same frozen held-out sets and the same harness. Then the core and hard
# suites on the working tree. Needs ANTHROPIC_API_KEY. About 135 task runs, a few dollars.
#
#     sh harness/tools/run_before_after.sh [repetitions of the security suite, default 5]
set -eu
REPO=$(cd "$(dirname "$0")/../.." && pwd)
REPEAT=${1:-5}
BEFORE=${TESSERA_BEFORE_DIR:-$REPO/../Tessera-language-0.30}
SECURITY="sec-directory sec-files sec-greeting sec-login sec-profile sec-theme"
PYTHON=$REPO/harness/.venv/bin/python
[ -n "${ANTHROPIC_API_KEY:-}" ] || { echo "error: ANTHROPIC_API_KEY is not set" >&2; exit 2; }
export PATH="$HOME/.cargo/bin:$PATH"

if [ ! -x "$BEFORE/bin/tessera1" ]; then
    git -C "$REPO" worktree add --detach "$BEFORE" 415326f
    (cd "$BEFORE" && ./build.sh >/dev/null 2>&1)
fi
# The same tasks, held-out sets and harness; the compiler, the library and the reference of draft 0.30.
rm -rf "$BEFORE/harness/tasks"
cp -r "$REPO/harness/tasks" "$BEFORE/harness/tasks"
cp "$REPO/harness/harness.py" "$REPO/harness/heldout.lock" "$BEFORE/harness/"

echo "== security suite, draft 0.30"
(cd "$BEFORE" && "$PYTHON" harness/harness.py run --tasks $SECURITY --repeat "$REPEAT")
for d in "$BEFORE"/harness/results/2*; do
    [ -d "$d" ] && cp -r "$d" "$REPO/harness/results/$(basename "$d")-draft-0.30"
done
echo "== security suite, working tree"
(cd "$REPO" && "$PYTHON" harness/harness.py run --tasks $SECURITY --repeat "$REPEAT")
echo "== core and hard suites, working tree"
CORE_HARD=$(cd "$REPO/harness/tasks" && ls | grep -v '^sec-' | tr '\n' ' ')
(cd "$REPO" && "$PYTHON" harness/harness.py run --tasks $CORE_HARD --repeat 3)
