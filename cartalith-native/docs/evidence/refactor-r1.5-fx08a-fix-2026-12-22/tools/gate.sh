# main keep probe on the DLL in the project copy, then its gate
S=C:/cw/fx08_scr/g_$1; rm -rf $S; mkdir -p $S/appdata $S/out $S/vault
W=C:/cw/fx08/cartalith-native; R=C:/cw/fx08_run/cartalith-native; F=$W/crates/cartalith-godot/tests/fixtures
cp $W/godot-project/_regenkeep_probe.gd $R/godot-project/
( export APPDATA=$S/appdata LOCALAPPDATA=$S/appdata TEMP=$S/appdata TMP=$S/appdata CARTALITH_CONFIG_PATH=$S/appdata/cfg
C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path $R/godot-project --script _regenkeep_probe.gd -- --out $S/out --vault $S/vault --pack $W/crates/cartalith-assets/tests/fixtures/reference_pack.zip --old $F/resave_gate/populated_2026-12-21.ctl --presub $F/project_pre_substrate_2026-09-24.zip --legacy $W/crates/cartalith-io/tests/fixtures/legacy_records_seed24601.zip > $S/run.log 2>&1; echo "probe exit $?" )
grep "FAIL\|ERROR" $S/run.log | cut -c1-250
REGEN_KEEP_OUT=$S/out bash C:/cw/fx08_t.sh -p cartalith-godot --test regen_keep_gate -j 5 -- --ignored | cut -c1-700
