# gates.sh: the gates cargo runs, on the final clean tree, then GT-save's app route headless in a project copy.
F=C:/cw/t8-target/fx10d; O=$F/gates; mkdir -p $O; cd C:/cw/t8/cartalith-native; export CARGO_TARGET_DIR=C:/cw/t8-target; . $F/wait.sh
say() { echo "$(date +%H:%M) $*"; }; say "HEAD $(git log --oneline -1) dirty $(git status --short --untracked-files=no | wc -l)"
bash $F/test.sh gates/tests cartalith-jsmath cartalith-terrain cartalith-erosion cartalith-engine cartalith-spatial cartalith-gpu cartalith-urban cartalith-civ cartalith-godot cartalith-knowledge cartalith-llm cartalith-climate cartalith-hydrology cartalith-assets; say tests
wait_() { until b=$(busy); [ "${b:-9}" -lt 3 ]; do sleep 20; done; }
wait_; cargo test -j 3 -p cartalith-engine --features stage-trace --test stage_reference --test stage_graph -- --include-ignored --test-threads 2 > $O/stage.txt 2>&1; say "stage trace: $(grep -a 'test result\|FAILED\|error' $O/stage.txt | tr '\n' ' ')"
wait_; cargo test -j 3 -p cartalith-godot --test resave_gate -- --nocapture > $O/save.txt 2>&1; say "GT-save io: $(grep -a 'test result' $O/save.txt)"
wait_; cargo test -j 3 -p cartalith-engine --test layering > $O/layer.txt 2>&1; say "layering: $(grep -a 'test result' $O/layer.txt)"
wait_; cargo build -j 3 -p cartalith-godot > $O/dll.txt 2>&1; tail -1 $O/dll.txt
A=$F/app; T=C:/cw/t8/cartalith-native; FX=$T/crates; mkdir -p $A/target/debug $A/out $A/ad $A/tmp; cp C:/cw/t8-target/debug/cartalith_godot.dll $A/target/debug/
rm -rf $A/out/*; [ -d $A/godot-project ] || { cp -r $T/godot-project $A/godot-project; [ -d $A/godot-project/.godot ] || cp -r C:/Users/Vincent/Cartalith_GDT/cartalith-native/godot-project/.godot $A/godot-project/; }
( export APPDATA=$A/ad LOCALAPPDATA=$A/ad TEMP=$A/tmp TMP=$A/tmp CARTALITH_CONFIG_PATH=$A/ad/cfg
 C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path $A/godot-project --script _resavefix_probe.gd -- --out $A/out --resave $FX/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl populated --resave $FX/cartalith-godot/tests/fixtures/project_pre_substrate_2026-09-24.zip presub --resave $FX/cartalith-io/tests/fixtures/legacy_records_seed24601.zip legacy > $O/probe.log 2>&1; say "resave probe exit $? $(grep -c '  OK' $O/probe.log) OK $(grep -c FAIL: $O/probe.log) FAIL" )
RESAVE_APP_OUT=$A/out cargo test -j 3 -p cartalith-godot --test resave_gate -- --ignored --nocapture > $O/saveapp.txt 2>&1; say "GT-save app: $(grep -a 'test result' $O/saveapp.txt)"
wait_; touch crates/*/src/lib.rs; cargo clippy -j 3 --workspace --all-targets --keep-going --message-format=json -- --cap-lints warn > $O/clippy.json 2> $O/clippy.err
python -I docs/evidence/refactor-merge-verify-2026-12-21/lint_compare.py C:/cw/sw1v/clippy.json $O/clippy.json > $O/lint.txt 2>&1; say "clippy: $(head -12 $O/lint.txt | cut -c1-300)"
say done
