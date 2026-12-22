# FX-08b's gates, one after another; a gate named in done.txt is not run again. The full suite is the verifier's.
cd C:/cw/fx08/cartalith-native; export CARGO_TARGET_DIR=C:/cw/fx08-target CARGO_BUILD_JOBS=4
G=C:/cw/fx08_scr/final; mkdir -p $G; touch $G/done.txt; EV=docs/evidence; R=C:/cw/fx08_run/cartalith-native
FX=crates/cartalith-godot/tests/fixtures; BASE=r1.5-userdata-verify
GD="C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path $R/godot-project"
need() { ! grep -q "^$1 " $G/done.txt; }
ok() { echo "$1 | $2" | tee -a $G/done.txt; }
scratch() { mkdir -p $G/appdata; export APPDATA=$G/appdata LOCALAPPDATA=$G/appdata CARTALITH_CONFIG_PATH=$G/appdata/cfg; }
if need check; then ok check "$(bash C:/cw/fx08_sync.sh | tr '\n' ' ')"; fi
if need keep; then bash C:/cw/fx08_b.sh && { a=$(bash C:/cw/fx08_cases.sh final); b=$(bash C:/cw/fx08_gate.sh final); ok keep "$(echo "$a" | tail -1) ($(grep -c '^  OK' C:/cw/fx08_scr/c_final/run.log) checks); $(echo "$b" | tr '\n' ' ')"; }; fi
if need save; then ( scratch; rm -rf $G/save; mkdir -p $G/save
    cp godot-project/_resavefix_probe.gd $R/godot-project/
    for x in "resave_gate/populated_2026-12-21.ctl populated" "project_pre_substrate_2026-09-24.zip presub" "../../../cartalith-io/tests/fixtures/legacy_records_seed24601.zip legacy"; do set -- $x
      $GD --script _resavefix_probe.gd -- --out $G/save --resave $PWD/$FX/$1 $2; done ) > $G/save.log 2>&1
  RESAVE_APP_OUT=$G/save cargo test -p cartalith-godot --test resave_gate -- --ignored > $G/save_app.log 2>&1
  cargo test -p cartalith-godot --test resave_gate > $G/save_io.log 2>&1
  ok save "io: $(grep 'test result' $G/save_io.log); app: $(grep 'test result' $G/save_app.log)"; fi
if need func; then ( scratch; cp godot-project/_func_shape* $R/godot-project/; $GD _func_shape_probe.tscn -- --out $G/func.tsv --world $PWD/$FX/resave_gate/populated_2026-12-21.ctl ) > $G/func.log 2>&1
  tr -d '\r' < $G/func.tsv | sort > $G/func.sorted; tr -d '\r' < $EV/refactor-r2-0-2026-12-21/lane-c/shapes/run5_after_fix_shapes.tsv | sort | diff - $G/func.sorted > $G/func.diff
  ok func "$(tr '\n' ' ' < $G/func.diff)"; fi
if need has; then ok has "$(sh tools/has_func_join.sh 2>&1 | tail -4 | tr '\n' ' ')"; fi
if need damaged; then ok damaged "$(bash C:/cw/fx08_dam.sh | tr '\n' ' ')"; fi
if need lakes; then ok lakes "$(sed 's/C:\/cw\/fx08_scr\/lakes/C:\/cw\/fx08_scr\/lakes/' $EV/refactor-r1.5-fx08a-fix-2026-12-22/tools/lakes.sh | bash | tail -1)"; fi
if need sync; then for f in desktop phone tablet; do python -I tools/run_probe.py newworld_sync $f --tag final --proj $R/godot-project --out-root C:/cw/fx08_scr/gui --scratch C:/cw/fx08_scr/gui_app --timeout 900; done > $G/sync.log 2>&1; ok sync "$(tr '\n' ' ' < $G/sync.log)"; fi
if need frames; then
  run() { for p in factionhub declutter; do for f in desktop phone; do python -I tools/run_probe.py $p $f --proj $R/godot-project --out-root $1 --scratch C:/cw/fx08_scr/gui_app --timeout 900; done; done; }
  rm -rf C:/cw/fx08_scr/fr_base C:/cw/fx08_scr/fr_mine; mkdir -p C:/cw/fx08_scr/fr_base C:/cw/fx08_scr/fr_mine
  mv $R/godot-project/shell/regenerate_cards.gd $G/; git archive $BASE godot-project/shell | tar -x -C $R
  run C:/cw/fx08_scr/fr_base > $G/frames_base.log 2>&1
  bash C:/cw/fx08_sync.sh shell/app.gd > /dev/null; run C:/cw/fx08_scr/fr_mine > $G/frames_mine.log 2>&1
  python -I tools/frame_gate.py --masks $EV/refactor-r2-0-2026-12-21/lane-d/masks --ref C:/cw/fx08_scr/fr_base --run C:/cw/fx08_scr/fr_mine --probe factionhub --probe declutter --report $G/frames.txt > $G/frames.out 2>&1
  ok frames "rc $? $(tail -3 $G/frames.out | tr '\n' ' ')"; fi
if need crates; then cargo test -p cartalith-vault -p cartalith-godot -p cartalith-llm --no-fail-fast > $G/crates.log 2>&1; ok crates "rc $? $(grep 'test result' $G/crates.log | awk '{p+=$4; f+=$6; i+=$8} END {print p" passed "f" failed "i" ignored in "NR" programs"}')"; fi
if need clippy; then cargo clippy --workspace --all-targets --keep-going --message-format=json -- --cap-lints warn > $G/clippy.json 2> $G/clippy.err; ok clippy "rc $?"; fi
if need world; then cargo test --release -p cartalith-godot --lib world_digest::world_digest -- --exact --ignored --nocapture --test-threads 1 > $G/world.log 2>&1
  tr -d '\r' < $G/world.log | grep '^WDIG|' > $G/wdig.txt; ok world "$(wc -l < $G/wdig.txt) lines $(sha256sum < $G/wdig.txt)"; fi
echo ALLDONE | tee -a $G/done.txt
