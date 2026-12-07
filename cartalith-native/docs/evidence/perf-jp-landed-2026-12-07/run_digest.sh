#!/bin/sh
cd /c/cw/jp-run
for frame in region world; do
  if [ "$frame" = world ]; then W=1; else W=0; fi
  for cfg in "seed777:SNAP_SEED=777" "seed4242:SNAP_SEED=4242" "app36:SNAP_APP_PEAK=1 SNAP_PLATES=36 SNAP_VILLAGES=0 SNAP_SEED=99"; do
    tag=${cfg%%:*}; envs=${cfg#*:}
    for v in base new; do
      env SNAP_WORLD=$W SNAP_REPS=1 SNAP_WARM=0 $envs ./bench_$v.exe device_stage_bench --ignored --nocapture --test-threads 1 > digest/${v}_${frame}_${tag}.log 2>&1
    done
  done
done
echo done > digest/DONE
