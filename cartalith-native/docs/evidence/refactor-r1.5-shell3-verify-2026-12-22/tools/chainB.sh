# gates on the merged tree, one after another; a gate in done.txt is not run again
cd C:/cw/fx08/cartalith-native; export CARGO_TARGET_DIR=C:/cw/fx08-target CARGO_BUILD_JOBS=3 RAYON_NUM_THREADS=3 RUST_TEST_THREADS=3
G=C:/cw/s3v_scr/gates; touch $G/done.txt; EV=docs/evidence; R=C:/cw/s3v_run/cartalith-native; FX=$PWD/crates/cartalith-godot/tests/fixtures; IO=$PWD/crates/cartalith-io/tests/fixtures; PK=$PWD/crates/cartalith-assets/tests/fixtures/reference_pack.zip
GX=C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe; GD="$GX --headless --path $R/godot-project"
need() { ! grep -q "^$1 " $G/done.txt; }; ok() { echo "$1 | $2" | tee -a $G/done.txt; }
( export APPDATA=$G/appdata LOCALAPPDATA=$G/appdata TEMP=$G/appdata TMP=$G/appdata CARTALITH_CONFIG_PATH=$G/appdata/cfg; mkdir -p $APPDATA
if need check; then n=0; bad=; for f in $(git diff --name-only --relative 3d8e79bad HEAD -- godot-project | grep '\.gd$' | sed 's/^godot-project.//' | sort -u) shell/right_dock.gd shell/app.gd; do n=$((n+1)); cmp -s godot-project/$f $R/godot-project/$f || bad="$bad NOTSAME:$f"; o=$($GD --check-only --script $f 2>&1 | grep -E "Parse Error|SCRIPT ERROR|Failed to load|Compile Error"); [ -n "$o" ] && bad="$bad $f"; done; ok check "$n files; bad:$bad"; fi
if need shellc; then ok shellc "$($GD --script _shellc_probe.gd 2>&1 | grep -aE 'RESULT|PASS|FAIL' | tail -3 | tr '\n' ' ')"; fi
if need shellf; then ok shellf "$($GD _shellf_probe.tscn 2>&1 | grep -aE 'RESULT|FAIL' | tail -3 | tr '\n' ' ')"; fi
if need drawn; then a=; for s in 1200 483920; do a="$a $s: $($GD _drawnriver_probe.tscn -- --seed $s --out $G/drawn_$s.jsonl 2>&1 | grep -aE 'RESULT|FAIL' | tail -2 | tr '\n' ' ')"; done; ok drawn "$a"; fi
if need save; then rm -rf $G/save; mkdir -p $G/save; for x in "$FX/resave_gate/populated_2026-12-21.ctl populated" "$FX/project_pre_substrate_2026-09-24.zip presub" "$IO/legacy_records_seed24601.zip legacy"; do set -- $x; $GD --script _resavefix_probe.gd -- --out $G/save --resave $1 $2; done > $G/save.log 2>&1; fi
if need func; then $GD _func_shape_probe.tscn -- --out $G/func.tsv --world $FX/resave_gate/populated_2026-12-21.ctl > $G/func.log 2>&1; tr -d '\r' < $G/func.tsv | sort > $G/func.sorted; tr -d '\r' < $EV/refactor-r2-0-2026-12-21/lane-c/shapes/run5_after_fix_shapes.tsv | sort | diff - $G/func.sorted > $G/func.diff; ok func "$(tr '\n' ' ' < $G/func.diff)"; fi
if need cases; then mkdir -p $G/cases; $GD --script _regenkeep_cases_probe.gd -- --out $G/cases --pack $PK > $G/cases.log 2>&1; ok cases "$(grep -c '^  OK' $G/cases.log) checks; $(grep -aE 'FAIL|SCRIPT ERROR|regenkeep cases' $G/cases.log | tail -3 | tr '\n' ' ')"; fi
if need keepp; then rm -rf $G/keep; mkdir -p $G/keep/vault; $GD --script _regenkeep_probe.gd -- --out $G/keep --vault $G/keep/vault --pack $PK --old $FX/resave_gate/populated_2026-12-21.ctl --presub $FX/project_pre_substrate_2026-09-24.zip --legacy $IO/legacy_records_seed24601.zip > $G/keep.log 2>&1; ok keepp "$(grep -aE 'FAIL|ERROR|probe: ' $G/keep.log | tail -3 | tr '\n' ' ')"; fi
)
T() { grep "test result" $1 | tail -1; }
if need save; then RESAVE_APP_OUT=$G/save cargo test -p cartalith-godot --test resave_gate -- --ignored > $G/save_app.log 2>&1; cargo test -p cartalith-godot --test resave_gate > $G/save_io.log 2>&1; ok save "io $(T $G/save_io.log); app $(T $G/save_app.log)"; fi
if need keep; then REGEN_KEEP_OUT=$G/keep cargo test -p cartalith-godot --test regen_keep_gate -- --ignored > $G/keep_gate.log 2>&1; ok keep "$(T $G/keep_gate.log)"; fi
if need damaged; then rm -rf $G/dam; mkdir -p $G/dam/out/atlas; DAMAGED_OUT=$G/dam/out cargo test -p cartalith-godot --test damaged_saves -- --ignored > $G/dam.log 2>&1; ( export APPDATA=$G/dam LOCALAPPDATA=$G/dam CARTALITH_CONFIG_PATH=$G/dam/cfg; $GD --script _damagedsave_probe.gd -- --out $G/dam/out > $G/dam_probe.log 2>&1 ); ok damaged "$(T $G/dam.log); $(grep -aE 'FAIL|PASS|SCRIPT ERROR' $G/dam_probe.log | tail -2 | tr '\n' ' ')"; fi
if need has; then ok has "$(sh tools/has_func_join.sh 2>&1 | tail -2 | tr '\n' ' ')"; fi
if need layer; then cargo test -p cartalith-engine --test layering > $G/layer.log 2>&1; ok layer "$(T $G/layer.log)"; fi
if need clippy; then cargo clippy --workspace --all-targets --keep-going --message-format=json -- --cap-lints warn > $G/clippy.json 2> $G/clippy.err; ok clippy "rc $?"; fi
if need world; then cargo test --release -p cartalith-godot --lib world_digest::world_digest -- --exact --ignored --nocapture --test-threads 1 > $G/world.log 2>&1; tr -d '\r' < $G/world.log | grep '^WDIG|' > $G/wdig.txt; ok world "$(wc -l < $G/wdig.txt) lines $(sha256sum < $G/wdig.txt)"; fi
if need bench; then SNAP_REPS=1 cargo test --release -p cartalith-godot --lib device_stage_bench -- --ignored --nocapture --test-threads 1 > $G/bench.log 2>&1; ok bench "$(grep DIGEST $G/bench.log | sort | uniq -c | tr '\n' ' ')"; fi
if need coast; then COAST_ARMS="b1;c9" COAST_WORLDS="region800,region3200,world40k" cargo test --release -p cartalith-godot --test coast_detail -- --ignored --nocapture --test-threads 1 > $G/coast.log 2>&1; ok coast "rc $? $(T $G/coast.log)"; fi
echo ALLDONE | tee -a $G/done.txt
