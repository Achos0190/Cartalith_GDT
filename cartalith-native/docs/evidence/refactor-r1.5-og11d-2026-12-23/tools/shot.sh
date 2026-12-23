#!/bin/sh
# og11d_shot.gd in a window, under the window lock. shot.sh <root> <dll> <seed> <out png>
cp "$2" "$1/target/debug/cartalith_godot.dll"; mkdir -p "$1/appdata"
until mkdir C:/cw/.win_lock 2>/dev/null; do sleep 0.3; done; echo "og11d-shot $$" > C:/cw/.win_lock/owner
APPDATA="$1/appdata" LOCALAPPDATA="$1/appdata" CARTALITH_CONFIG_PATH="$1/appdata/config.toml" \
  C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --path "$1/godot-project" --resolution 1600x900 og11d_shot.tscn -- --out "$4" --seed "$3" > "$4.log" 2>&1; echo "exit $?" >> "$4.log"
grep -q "og11d-shot $$" C:/cw/.win_lock/owner && rm -r C:/cw/.win_lock
