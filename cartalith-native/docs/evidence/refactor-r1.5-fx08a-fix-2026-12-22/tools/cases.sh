# usage: fx08_cases.sh <tag> [cases]   headless run of the cases probe on the DLL in the project copy
S=C:/cw/fx08_scr/c_$1; rm -rf $S; mkdir -p $S/appdata $S/out
R=C:/cw/fx08_run/cartalith-native; cp C:/cw/fx08/cartalith-native/godot-project/_regenkeep_cases_probe.gd $R/godot-project/
export APPDATA=$S/appdata LOCALAPPDATA=$S/appdata TEMP=$S/appdata TMP=$S/appdata CARTALITH_CONFIG_PATH=$S/appdata/cfg
A=; [ -n "$2" ] && A="--cases $2"
C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path $R/godot-project --script _regenkeep_cases_probe.gd -- --out $S/out --pack C:/cw/fx08/cartalith-native/crates/cartalith-assets/tests/fixtures/reference_pack.zip $A 2>&1 | tr -d '\r' > $S/run.log
grep -E "^===|FAIL:|SCRIPT ERROR|PASS|FAILURE|Parse Error" -A0 $S/run.log | cut -c1-330
# a script error ends its case early, which is no pass
if grep -q "SCRIPT ERROR" $S/run.log; then echo "  FAIL: a script error"; fi
