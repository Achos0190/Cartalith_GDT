# The gates of the FX-08b fix, one after another; a gate named in done.txt is not run again. The full suite is the verifier's.
cd C:/cw/fx08/cartalith-native; export CARGO_TARGET_DIR=C:/cw/fx08-target CARGO_BUILD_JOBS=3 RAYON_NUM_THREADS=3
G=C:/cw/fx08_scr/final; mkdir -p $G; touch $G/done.txt; EV=docs/evidence; MY=$EV/refactor-r1.5-fx08b-fix-2026-12-22; R=C:/cw/fx08_run/cartalith-native
FX=crates/cartalith-godot/tests/fixtures
GD="C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path $R/godot-project"
need() { ! grep -q "^$1 " $G/done.txt; }
ok() { echo "$1 | $2" | tee -a $G/done.txt; }
scratch() { mkdir -p $G/appdata; export APPDATA=$G/appdata LOCALAPPDATA=$G/appdata CARTALITH_CONFIG_PATH=$G/appdata/cfg; }
sumup() { tr -d '\r' < $1 | grep -E "RESULT|FAIL|SCRIPT ERROR|^exit|passed|failed" | cut -c1-160 | tail -${2:-4} | tr '\n' ' '; }
if need engmut; then rm -f $MY/logs/mutants_engine.txt; python -I $MY/tools/mutants.py engine $MY/logs/mutants_engine.txt > $G/engmut.log 2>&1; ok engmut "$(grep -c KILLED $MY/logs/mutants_engine.txt) killed, $(grep -c SURVIVED $MY/logs/mutants_engine.txt) survived; $(tail -1 $G/engmut.log); mutant code in the library: $(grep -ac FX08_MUT $R/target/debug/cartalith_godot.dll); sources changed: $(git status --short crates | wc -l)"; fi
if need winmut; then rm -f $MY/logs/mutants_win.txt; python -I $MY/tools/mutants.py win $MY/logs/mutants_win.txt; python -I $MY/tools/mutants.py shell $G/redo.txt three_sides_only open_draft_forgotten drafts_do_not_turn f6_nested_not_told f6_conflict_not_turned f6_line_not_drawn_again stops_dropped conflict_goes_to_another_world; ok winmut "$(cut -c1-90 $MY/logs/mutants_win.txt | tr '\n' ' ') redone: $(grep -c KILLED $G/redo.txt) killed $(grep -c SURVIVED $G/redo.txt) survived"; fi
if need check; then ok check "$(bash C:/cw/fx08_sync.sh 2>/dev/null | tr '\n' ' ')"; fi
for f in desktop tablet phone; do if need flow_$f; then bash C:/cw/fx08_flow.sh $f fix > $G/flow_$f.txt 2>&1; ok flow_$f "$(grep -E 'RESULT|FAIL|SCRIPT' $G/flow_$f.txt | cut -c1-200 | tr '\n' ' ')"; fi; done
if need keep; then a=$(bash C:/cw/fx08_cases.sh final); b=$(bash C:/cw/fx08_gate.sh final); ok keep "$(echo "$a" | tail -1) ($(grep -c '^  OK' C:/cw/fx08_scr/c_final/run.log) checks); $(echo "$b" | tr '\n' ' ')"; fi
if need save; then ( scratch; rm -rf $G/save; mkdir -p $G/save
    cp godot-project/_resavefix_probe.gd $R/godot-project/
    for x in "resave_gate/populated_2026-12-21.ctl populated" "project_pre_substrate_2026-09-24.zip presub" "../../../cartalith-io/tests/fixtures/legacy_records_seed24601.zip legacy"; do set -- $x
      $GD --script _resavefix_probe.gd -- --out $G/save --resave $PWD/$FX/$1 $2; done ) > $G/save.log 2>&1
  RESAVE_APP_OUT=$G/save cargo test -p cartalith-godot --test resave_gate -- --ignored --test-threads 3 > $G/save_app.log 2>&1
  cargo test -p cartalith-godot --test resave_gate -- --test-threads 3 > $G/save_io.log 2>&1
  ok save "io: $(grep 'test result' $G/save_io.log); app: $(grep 'test result' $G/save_app.log)"; fi
if need func; then ( scratch; cp godot-project/_func_shape* $R/godot-project/; $GD _func_shape_probe.tscn -- --out $G/func.tsv --world $PWD/$FX/resave_gate/populated_2026-12-21.ctl ) > $G/func.log 2>&1
  tr -d '\r' < $G/func.tsv | sort > $G/func.sorted; tr -d '\r' < $EV/refactor-r2-0-2026-12-21/lane-c/shapes/run5_after_fix_shapes.tsv | sort | diff - $G/func.sorted > $G/func.diff
  ok func "$(tr '\n' ' ' < $G/func.diff)"; fi
if need has; then ok has "$(sh tools/has_func_join.sh 2>&1 | tail -4 | tr '\n' ' ')"; fi
if need damaged; then ok damaged "$(bash C:/cw/fx08_dam.sh | tr '\n' ' ')"; fi
if need sync; then for f in desktop phone tablet; do python -I tools/run_probe.py newworld_sync $f --tag final --proj $R/godot-project --out-root C:/cw/fx08_scr/gui --scratch C:/cw/fx08_scr/gui_app --timeout 900; done > $G/sync.log 2>&1; ok sync "$(tr '\n' ' ' < $G/sync.log)"; fi
for f in desktop tablet phone; do for p in _shellc_probe.gd _shellf_probe _existonly_probe _factioncolour_probe _drawnriver_probe; do
  if need $p.$f; then python -I C:/cw/fx08_scr/win1.py $p $f > $G/$p.$f.txt 2>&1; ok $p.$f "$(sumup $G/$p.$f.txt)"; fi; done; done
for n in 2 3; do if need existonly_phone_$n; then python -I C:/cw/fx08_scr/win1.py _existonly_probe phone > $G/ex$n.txt 2>&1; ok existonly_phone_$n "$(sumup $G/ex$n.txt)"; fi; done
if need legacy; then python -I C:/cw/fx08_scr/win1.py _legacyimport_probe desktop > $G/legacy.txt 2>&1; ok legacy "$(sumup $G/legacy.txt)"; fi
if need crates; then cargo test -p cartalith-vault -p cartalith-godot --no-fail-fast -- --test-threads 3 > $G/crates.log 2>&1; ok crates "rc $? $(grep 'test result' $G/crates.log | awk '{p+=$4; f+=$6; i+=$8} END {print p" passed "f" failed "i" ignored in "NR" programs"}')"; fi
if need layering; then cargo test -p cartalith-engine --test layering -- --test-threads 3 > $G/layering.log 2>&1; ok layering "$(grep 'test result' $G/layering.log)"; fi
if need clippy; then cargo clippy -p cartalith-vault -p cartalith-godot -p cartalith-engine --all-targets --keep-going --message-format=json -- --cap-lints warn > $G/clippy.json 2> $G/clippy.err; ok clippy "rc $?"; fi
echo ALLDONE | tee -a $G/done.txt
