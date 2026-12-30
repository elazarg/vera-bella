#!/bin/bash
# tools/shot.sh OUT.png 'QUERY' [WxH]: one headless screenshot of the viewer (tools/shot.mjs), for
# agents on the shared machine: never two browsers at once (refuses if a shot is running), a small
# viewport (default 1280x720), low quality unless HQ=1 (no 3D figures, no sun shadows, low tank
# detail, 30 % of the trees). The child browser has its own profile and debugging pipe.
#   ROOT=DIR  serve another copy of render/ (a baseline to compare with); WAIT=MS after the scene is built.
#   QUERY is the page's query string, e.g. 'replay=gallery/raid-1916-s1.json&t=300'.
set -o pipefail
cd "$(dirname "$0")/.." || exit 1
[ $# -ge 2 ] || { echo "usage: tools/shot.sh OUT.png 'QUERY' [WxH]"; exit 2; }
for i in 1 2 3 4 5 6 7 8 9 10; do pgrep -f "^node tools/shot.mjs" >/dev/null || break; sleep 1; done
pgrep -f "^node tools/shot.mjs" >/dev/null && { echo "another shot is running: wait for it"; exit 1; }
Q="$2"; [ -z "$HQ" ] && Q="$Q&fig3d=${FIG:-9999}&shadows=0&tanks=low&trees=${TREES:-0.3}"
timeout 330 node tools/shot.mjs ${ROOT:+--root "$ROOT"} --wait-ms "${WAIT:-2000}" --timeout-ms 300000 --size "${3:-1280x720}" "$1" "index.html?$Q" 2>&1 \
  | grep -v '^console: vehicle\|figure atlas\|scene build:\|3D figures' | tail -5
