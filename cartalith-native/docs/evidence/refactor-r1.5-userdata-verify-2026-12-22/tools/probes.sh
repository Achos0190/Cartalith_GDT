#!/bin/bash
# every remaining headless probe on the merged library, one after another
cd C:/cw/fx08v; W=C:/cw/fx08/cartalith-native; T=$W/crates/cartalith-godot/tests/fixtures; R=C:/cw/fx08_run/cartalith-native
bash run.sh _v08_probe.gd C:/cw/fx08v/out roads,populate,coincide,coincide2,dangling,years2,clearedworld,parked,journey,flags,refuse > b6.log; echo "old steps done"
mkdir -p func resave keep cases
APPDATA=C:/cw/fx08v/appdata LOCALAPPDATA=C:/cw/fx08v/appdata C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path $R/godot-project _func_shape_probe.tscn -- --out C:/cw/fx08v/func/shapes.tsv --world $T/resave_gate/populated_2026-12-21.ctl > func/run.log 2>&1; tail -1 func/run.log
diff <(tr -d '\r' < $W/docs/evidence/refactor-r2-0-2026-12-21/lane-c/shapes/run5_after_fix_shapes.tsv) <(tr -d '\r' < func/shapes.tsv)
(cd $W && sh tools/has_func_join.sh | tail -1)
bash run.sh _resavefix_probe.gd --out C:/cw/fx08v/resave --resave $T/resave_gate/populated_2026-12-21.ctl populated --resave $T/project_pre_substrate_2026-09-24.zip presub --resave $W/crates/cartalith-io/tests/fixtures/legacy_records_seed24601.zip legacy | tail -1
bash keep.sh C:/cw/fx08v/keep; tail -1 keep/probe.log
bash run.sh _regenkeep_cases_probe.gd --out C:/cw/fx08v/cases --pack $W/crates/cartalith-assets/tests/fixtures/reference_pack.zip > cases.log; echo "checks $(grep -c '  OK' cases.log)"; grep "FAIL\|regenkeep cases" cases.log | head
echo PROBESDONE
