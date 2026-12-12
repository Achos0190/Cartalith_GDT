#!/system/bin/sh
# Pad 3 bench: 3 interleaved rounds, default threads and RAYON_NUM_THREADS=1, seed 483920, 2048 wide.
cd /data/local/tmp
BIN=./pad_bench
hot() { dumpsys thermalservice 2>/dev/null | grep -E "mValue=" | sed 's/.*mValue=\([0-9.]*\).*/\1/' | sort -n | tail -1; }
echo START > progress.txt
for r in 1 2 3; do
  for mode in def t1; do
    sleep 45
    echo "round=$r mode=$mode temp_before=$(hot) batt=$(cat /sys/class/power_supply/battery/temp)" >> thermal.txt
    if [ $mode = t1 ]; then export RAYON_NUM_THREADS=1; else unset RAYON_NUM_THREADS; fi
    SNAP_REPS=1 SNAP_WARM=0 SNAP_SEED=483920 $BIN device_stage_bench --ignored --nocapture --test-threads 1 > out_${mode}_$r.txt 2>&1
    echo "round=$r mode=$mode temp_after=$(hot) batt=$(cat /sys/class/power_supply/battery/temp)" >> thermal.txt
    echo "done $r $mode" >> progress.txt
  done
done
echo ALLDONE >> progress.txt
