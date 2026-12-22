# headless debugging run of the flow probe (no frames): fx08_hl.sh <tag> <legs> [form args...]
S=C:/cw/fx08_scr/hl_$1; rm -rf $S; mkdir -p $S/appdata $S/out; L=$2; T=$1; shift 2
cp C:/cw/fx08/cartalith-native/godot-project/_regenflow_probe.gd C:/cw/fx08_run/cartalith-native/godot-project/
export APPDATA=$S/appdata LOCALAPPDATA=$S/appdata TEMP=$S/appdata TMP=$S/appdata CARTALITH_CONFIG_PATH=$S/appdata/cfg
C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path C:/cw/fx08_run/cartalith-native/godot-project _regenflow_probe.tscn -- --out $S/out --fixtures C:/cw/fx08/cartalith-native/crates --damaged C:/cw/fx08_scr/dam/out/no_height.ctl --legs $L ${@:---vp 1600x900} 2>&1 | tr -d '\r' > $S/run.log
grep -E "^===|FLOW FAIL|FLOW RESULT|FLOW form|SCRIPT ERROR|WATCHDOG" -A2 $S/run.log | grep -vE "^--|FLOW ok" | cut -c1-700
