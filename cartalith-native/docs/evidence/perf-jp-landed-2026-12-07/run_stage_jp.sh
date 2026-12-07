#!/bin/sh
# Ruling JP stage benchmark: base vs new, 5 rounds, both frames, order alternating per round, 5 s apart.
# Each run is its own process; a LOAD line (other cargo/rustc/godot/test-binary processes, CPU %) precedes it.
cd /c/cw/jp-run
OUT=${OUT:-stage}
mkdir -p $OUT
ROUNDS=${ROUNDS:-5}
load() {
  ps_n=$(tasklist 2>/dev/null | grep -ciE '^(cargo|rustc|link|Godot_v[^ ]*|cartalith_godot-[^ ]*|zz-perf[^ ]*)\.exe')
  cpu=$(powershell -NoProfile -Command "(Get-CimInstance Win32_Processor | Measure-Object -Property LoadPercentage -Average).Average" 2>/dev/null | tr -d '\r')
  echo "LOAD procs=$ps_n cpu_pct=$cpu"
}
for r in $(seq 1 $ROUNDS); do
  for frame in region world; do
    if [ "$frame" = world ]; then W=1; else W=0; fi
    if [ $((r % 2)) -eq 1 ]; then ORDER="base new"; else ORDER="new base"; fi
    for v in $ORDER; do
      f=$OUT/stage_${v}_${frame}_r$r.log
      load > $f
      SNAP_WORLD=$W SNAP_REPS=2 SNAP_WARM=1 ./bench_$v.exe device_stage_bench --ignored --nocapture --test-threads 1 >> $f 2>&1
      load >> $f
      sleep 5
    done
  done
done
echo all-done > $OUT/DONE
