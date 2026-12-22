# The old save, headless, in this tree's own library: a project copy beside the debug DLL, scratch home folders. Then GT-save's app route.
A=/c/cw/c6b_smv/app; OA=C:/cw/c6b_smv/app; T=/c/cw/c6b/cartalith-native; FX=C:/cw/c6b/cartalith-native/crates
mkdir -p $A/target/debug $A/out $A/ad $A/tmp; cp /c/cw/c6b-target/debug/cartalith_godot.dll $A/target/debug/
[ -d $A/godot-project ] || { cp -r $T/godot-project $A/godot-project; cp -r /c/Users/Vincent/Cartalith_GDT/cartalith-native/godot-project/.godot $A/godot-project/; }
cp /c/cw/c6b_smv/oldsave.gd $A/godot-project/_smv_oldsave.gd
export APPDATA=$OA/ad LOCALAPPDATA=$OA/ad TEMP=$OA/tmp TMP=$OA/tmp CARTALITH_CONFIG_PATH=$OA/ad/cfg
G=/c/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe
"$G" --headless --path $OA/godot-project --script _smv_oldsave.gd -- $FX/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl $OA/out/old_again.ctl > $A/old.log 2>&1; echo "old save exit $?"
"$G" --headless --path $OA/godot-project --script _smv_oldsave.gd -- $OA/out/old_again.ctl $OA/out/old_third.ctl > $A/old2.log 2>&1; echo "second opening exit $?"
"$G" --headless --path $OA/godot-project --script _resavefix_probe.gd -- --out $OA/out --resave $FX/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl populated --resave $FX/cartalith-godot/tests/fixtures/project_pre_substrate_2026-09-24.zip presub --resave $FX/cartalith-io/tests/fixtures/legacy_records_seed24601.zip legacy > $A/probe.log 2>&1; echo "resave probe exit $? $(grep -c '  OK' $A/probe.log) OK $(grep -c FAIL: $A/probe.log) FAIL"
