#!/bin/sh
# Interleaved stage benchmark: for each round, each variant once per frame, in its own process,
# 5 s apart. Run alone. Logs: stage_<variant>_<frame>_r<round>.log
cd /c/cw/perf-tech-scratch
ROUNDS=${ROUNDS:-3}
for r in $(seq 1 $ROUNDS); do
  for frame in region world; do
    for v in base v1 v4 x86v3 mi; do
      if [ "$frame" = world ]; then W=1; else W=0; fi
      SNAP_WORLD=$W SNAP_REPS=2 SNAP_WARM=1 ./bench_$v.exe device_stage_bench --ignored --nocapture --test-threads 1 > stage_${v}_${frame}_r$r.log 2>&1
      sleep 5
    done
  done
done
echo all-done
