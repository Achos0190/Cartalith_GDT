#!/bin/bash
# The final gates of the FX-08a fixes, one after another, each finished one appended to $G/done.txt. A gate named in
# done.txt is not run again, so a stop costs one gate. usage: gates.sh
cd C:/cw/fx08/cartalith-native; export CARGO_TARGET_DIR=C:/cw/fx08-target CARGO_BUILD_JOBS=5
G=C:/cw/fx08_scr/final; mkdir -p $G; touch $G/done.txt; EV=docs/evidence; R=C:/cw/fx08_run/cartalith-native
FX=crates/cartalith-godot/tests/fixtures
GD="C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path $R/godot-project"
need() { ! grep -q "^$1 " $G/done.txt; }
ok() { echo "$1 | $2" | tee -a $G/done.txt; }
scratch() { mkdir -p $G/appdata; export APPDATA=$G/appdata LOCALAPPDATA=$G/appdata CARTALITH_CONFIG_PATH=$G/appdata/cfg; }
if need keep; then bash C:/cw/fx08_b.sh && { a=$(bash C:/cw/fx08_cases.sh final); b=$(bash C:/cw/fx08_gate.sh final); ok keep "$(echo "$a" | tail -1) ($(grep -c '^  OK' C:/cw/fx08_scr/c_final/run.log) checks); $(echo "$b" | tr '\n' ' ')"; }; fi
if need save; then cp C:/cw/fx08-target/debug/cartalith_godot.dll $R/target/debug/; ( scratch; rm -rf $G/save; mkdir -p $G/save
    cp godot-project/_resavefix_probe.gd $R/godot-project/
    for x in "resave_gate/populated_2026-12-21.ctl populated" "project_pre_substrate_2026-09-24.zip presub" "../../../cartalith-io/tests/fixtures/legacy_records_seed24601.zip legacy"; do set -- $x
      $GD --script _resavefix_probe.gd -- --out $G/save --resave $PWD/$FX/$1 $2; done ) > $G/save.log 2>&1
  RESAVE_APP_OUT=$G/save cargo test -p cartalith-godot --test resave_gate -- --ignored > $G/save_app.log 2>&1
  cargo test -p cartalith-godot --test resave_gate > $G/save_io.log 2>&1
  ok save "io: $(grep 'test result' $G/save_io.log); app: $(grep 'test result' $G/save_app.log)"; fi
if need func; then ( scratch; cp godot-project/_func_shape* $R/godot-project/; $GD _func_shape_probe.tscn -- --out $G/func.tsv --world $PWD/$FX/resave_gate/populated_2026-12-21.ctl ) > $G/func.log 2>&1
  tr -d '\r' < $G/func.tsv | sort > $G/func.sorted; tr -d '\r' < $EV/refactor-r2-0-2026-12-21/lane-c/shapes/run5_after_fix_shapes.tsv | sort | diff - $G/func.sorted > $G/func.diff
  ok func "$(tr '\n' ' ' < $G/func.diff)"; fi
if need has; then ok has "$(sh tools/has_func_join.sh 2>&1 | tail -1)"; fi
if need par; then python -I tools/par_test.py --out $G/par_logs --workers 4 > $G/par.log 2>&1; ok par "$(grep -E 'par_test:|PROBLEM' $G/par.log | tr '\n' ' ')"; fi
if need names; then cargo test --workspace --no-fail-fast -- --list > $G/names.txt 2>&1
  python -I $EV/refactor-r2-0-2026-12-21/lane-c/tools/namediff.py $EV/refactor-r0-2026-12-21/baseline/1b_test_names_by_binary.tsv $G/names.txt > $G/namediff.txt; ok names "$(head -1 $G/namediff.txt)"; fi
if need switch; then cargo test -p cartalith-godot --test switch_dump -- --ignored --nocapture --test-threads 1 > $G/switch.log 2>&1; ok switch "$(grep -E 'sha256|test result' $G/switch.log | tr '\n' ' ')"; fi
if need clippy; then cargo clippy --workspace --all-targets --keep-going --message-format=json -- --cap-lints warn > $G/clippy.json 2> $G/clippy.err; ok clippy "rc $?"; fi
if need world; then cargo test --release -p cartalith-godot --lib world_digest::world_digest -- --exact --ignored --nocapture --test-threads 1 > $G/world.log 2>&1
  tr -d '\r' < $G/world.log | grep '^WDIG|' > $G/wdig.txt; ok world "$(wc -l < $G/wdig.txt) lines $(sha256sum < $G/wdig.txt)"; fi
if need bench; then SNAP_REPS=5 cargo test --release -p cartalith-godot --lib device_stage_bench -- --ignored --nocapture --test-threads 1 > $G/bench.log 2>&1; ok bench "$(grep DIGEST $G/bench.log | sort | uniq -c)"; fi
if need coast; then COAST_ARMS="b1;c9" COAST_WORLDS="region800,region3200,world40k" cargo test --release -p cartalith-godot --test coast_detail -- --ignored --nocapture --test-threads 1 > $G/coast.log 2>&1; ok coast "$(grep 'test result' $G/coast.log)"; fi
echo ALLDONE | tee -a $G/done.txt
