#!/bin/sh
# usage: run2.sh <base|new> <script.gd> <args...> : headless Godot with scratch settings, window lock held while it runs.
side=$1; script=$2; shift 2
i=0; until mkdir C:/cw/.win_lock 2>/dev/null; do sleep 0.3; i=$((i+1)); [ $i -gt 16000 ] && { echo "lock busy"; exit 3; }; done
echo dateline-verify > C:/cw/.win_lock/owner_dateline_verify
export APPDATA="C:/cw/dlv/appdata" LOCALAPPDATA="C:/cw/dlv/appdata" CARTALITH_CONFIG_PATH="C:/cw/dlv/appdata/config.toml"
"C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe" --headless --path C:/cw/dlv/$side/godot-project --script $script -- "$@"
rc=$?
rm C:/cw/.win_lock/owner_dateline_verify; rmdir C:/cw/.win_lock
sleep 3
exit $rc
