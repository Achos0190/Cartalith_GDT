# NQ-5 probe: writes the damaged files, then opens them in the library in the project copy
S=C:/cw/fx08_scr/dam; rm -rf $S; mkdir -p $S/appdata $S/out/atlas; W=C:/cw/fx08/cartalith-native; R=C:/cw/fx08_run/cartalith-native
DAMAGED_OUT=$S/out bash C:/cw/fx08_t.sh -p cartalith-godot --test damaged_saves -j 5 -- --ignored
cp $W/godot-project/_damagedsave_probe.gd $R/godot-project/
export APPDATA=$S/appdata LOCALAPPDATA=$S/appdata TEMP=$S/appdata TMP=$S/appdata CARTALITH_CONFIG_PATH=$S/appdata/cfg
C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path $R/godot-project --script _damagedsave_probe.gd -- --out $S/out 2>&1 | tr -d '\r' > $S/run.log
grep -E "FAIL:|SCRIPT ERROR|PASS|FAILURE|panic" $S/run.log | cut -c1-500
