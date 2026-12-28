#!/bin/sh
# RR-2's real recording (REFACTOR_PLAN.md 3.4): every cell of tools/run_probe.py, one pass per call.
# Usage: sh record.sh <pass-name> [cell ...]        cells as "<probe> <form>"; none = all 40.
# Set first: TREE (the merged checkout), COPY (a project copy laid out <COPY>/godot-project + <COPY>/target/debug/*.dll), OUT.
# run_probe.py takes and releases C:/cw/.win_lock for each windowed run. Each pass gets its own --scratch: run_probe.py
# empties <scratch>/<probe>_<form> before it takes the lock, so two passes must never share one.
: "${TREE:?}" "${COPY:?}" "${OUT:?}"
PASS="$1"; shift
[ $# -gt 0 ] || set -- "savereopen headless" "func_shape desktop" "civilcensus desktop" "civilcensus phone" "vault desktop" \
  "declutter desktop" "declutter tablet" "declutter phone" "exportdialog desktop" "exportdialog tablet" "exportdialog phone" \
  "llmpanel desktop" "llmpanel tablet" "llmpanel phone" "pc1roster desktop" "pc1roster tablet" "newproj desktop" \
  "lmglyph desktop" "townpins desktop" "townpins phone" "factionhub desktop" "factionhub tablet" "factionhub phone" \
  "ctxphone phone" "fgui2_walk desktop" "fgui2_walk tablet" "fgui2_walk phone" "viewerframe desktop" \
  "newworld_sync desktop" "newworld_sync tablet" "newworld_sync phone" \
  "packclip desktop" "viewkeep desktop" "plateframe desktop" "plateframe phone" "view3d_quadtree desktop" \
  "regenflow desktop" "regenflow tablet" "regenflow phone" "regenflow_shots phone"
mkdir -p "$OUT/$PASS"
for c in "$@"; do
  set -- $c
  python -I "$TREE/cartalith-native/tools/run_probe.py" "$1" "$2" --proj "$COPY/godot-project" --out-root "$OUT/$PASS" \
    --scratch "C:/cw/rr2_scratch/$PASS" --timeout 1500 >> "$OUT/$PASS.log" 2>&1
done
echo DONE >> "$OUT/$PASS.log"
