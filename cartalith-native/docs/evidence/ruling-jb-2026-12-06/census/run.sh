#!/bin/bash
# run.sh OUT args... : the town census probe headless in C:/cw/jb_root with a scratch APPDATA.
G="C:/Users/<user>/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
O=$1; shift
mkdir -p C:/cw/jb_appdata
export APPDATA=C:/cw/jb_appdata LOCALAPPDATA=C:/cw/jb_appdata CARTALITH_CONFIG_PATH=C:/cw/jb_appdata/cfg.ini
cd C:/cw/jb_root/godot-project
"$G" --headless --path . --script res://_towncensus_probe.gd -- "$@" > $O 2>&1
echo "exit $?" >> $O
