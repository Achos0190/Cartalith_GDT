#!/bin/sh
# One pass of the screen gate's cells (RR-2): `sh record.sh <out root> ["<probe> <form>" ...]`; no cell named = all 40.
# Set first: TREE (the checkout the library was built from), COPY (make_copy.sh), CARGO_TARGET_DIR, SCRATCH.
# One cell per window lock (run_probe.py takes it). While C:/cw/.quiet_wanted exists another lane is timing: wait
# between cells, at most 30 minutes, then go on and say so in <out root>.log.
: "${TREE:?}" "${COPY:?}" "${CARGO_TARGET_DIR:?}" "${SCRATCH:?}"
export CARGO_TARGET_DIR
OUT="$1"; shift
[ $# -gt 0 ] || set -- "savereopen headless" "func_shape desktop" "civilcensus desktop" "civilcensus phone" "vault desktop" \
  "declutter desktop" "declutter tablet" "declutter phone" "exportdialog desktop" "exportdialog tablet" "exportdialog phone" \
  "llmpanel desktop" "llmpanel tablet" "llmpanel phone" "pc1roster desktop" "pc1roster tablet" "newproj desktop" \
  "lmglyph desktop" "townpins desktop" "townpins phone" "factionhub desktop" "factionhub tablet" "factionhub phone" \
  "ctxphone phone" "fgui2_walk desktop" "fgui2_walk tablet" "fgui2_walk phone" "viewerframe desktop" \
  "newworld_sync desktop" "newworld_sync tablet" "newworld_sync phone" \
  "packclip desktop" "viewkeep desktop" "plateframe desktop" "plateframe phone" "view3d_quadtree desktop" \
  "regenflow desktop" "regenflow tablet" "regenflow phone" "regenflow_shots phone"
mkdir -p "$OUT"
for c in "$@"; do
  n=0
  while [ -e C:/cw/.quiet_wanted ] && [ $n -lt 180 ]; do sleep 10; n=$((n+1)); done
  if [ $n -gt 0 ]; then echo "waited $((n*10)) s for .quiet_wanted before $c, still there: $([ -e C:/cw/.quiet_wanted ] && echo yes || echo no)" >> "$OUT.log"; fi
  set -- $c
  python -I "$TREE/cartalith-native/tools/run_probe.py" "$1" "$2" --proj "$COPY/godot-project" --out-root "$OUT" \
    --scratch "$SCRATCH" --timeout 1500 >> "$OUT.log" 2>&1
  sleep 5  # the window lock is free between cells, so another lane waiting for it gets in
done
echo DONE >> "$OUT.log"
