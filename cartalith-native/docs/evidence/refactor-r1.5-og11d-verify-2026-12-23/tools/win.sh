#!/bin/sh
# og11dv_win.gd in the app's window, under the window lock. win.sh <root with godot-project/ and target/debug/>
W=$1; until mkdir C:/cw/.win_lock 2>/dev/null; do sleep 1; done; echo "og11dv-win $$" > C:/cw/.win_lock/owner
APPDATA="$W/appdata" LOCALAPPDATA="$W/appdata" CARTALITH_CONFIG_PATH="$W/appdata/config.toml" \
  C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --path "$W/godot-project" --resolution 1600x900 og11dv_win.tscn -- "$W/out" > "$W/out/win.log" 2>&1; echo "exit $?" >> "$W/out/win.log"
grep -q "og11dv-win $$" C:/cw/.win_lock/owner && rm -r C:/cw/.win_lock
