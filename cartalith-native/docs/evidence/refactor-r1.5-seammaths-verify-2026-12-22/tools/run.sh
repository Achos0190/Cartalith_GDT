# run.sh <label> <gate>...: runs gates from the kept programs.
. C:/cw/c6b_smv/env.sh; L=$1; shift; O=$V/$L; cd $N/crates/cartalith-godot
for g in "$@"; do case $g in
 worlds) mkdir -p $O/dump; SMV_DUMP=${DUMP-} ; [ -z "$SMV_DUMP" ] && unset SMV_DUMP || export SMV_DUMP; $O/lib.exe smv_worlds $X > $O/worlds.log 2>&1; tr -d '\r' < $O/worlds.log | grep -o 'SMV|.*' > $O/worlds.txt; echo "$L worlds $(grep -a 'test result' $O/worlds.log) lines $(wc -l < $O/worlds.txt)";;
 towns) $O/lib.exe smv_town_lines $X > $O/towns.log 2>&1; tr -d '\r' < $O/towns.log | grep -o 'LAY|.*' > $O/towns.txt; echo "$L towns $(grep -a 'test result' $O/towns.log) lines $(wc -l < $O/towns.txt)";;
 coast) COAST_ARMS="b1;c9;w1;k1;f1;c0" COAST_WORLDS="region800,region3200,world40k" $O/coast.exe $X > $O/coast.log 2>&1; echo "$L coast $(grep -a 'test result' $O/coast.log)"; sh $EV/refactor-r2-0-2026-12-21/lane-a/gt_coast_cmp.sh $EV/refactor-r0-2026-12-21/baseline/3_coast_run1.log $O/coast.log | head -3;;
 seam) $O/lib.exe smv_seam $X > $O/seam.log 2>&1; echo "$L seam $(grep -a 'test result' $O/seam.log)";;
 esac; date +%H:%M; done
