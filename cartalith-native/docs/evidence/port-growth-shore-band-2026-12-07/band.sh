#!/bin/bash
# band.sh ROOT TAG [extra args]: windowed _shoreband_probe in ROOT's godot-project, holding C:/cw/.win_lock only while Godot runs.
G="$LOCALAPPDATA/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
R=$1; T=$2; shift 2
mkdir -p C:/cw/rb6/band_ad_$T
export APPDATA=C:/cw/rb6/band_ad_$T LOCALAPPDATA=C:/cw/rb6/band_ad_$T CARTALITH_CONFIG_PATH=C:/cw/rb6/band_ad_$T/cfg.ini USERPROFILE=C:/cw/rb6/band_ad_$T
cd $R/godot-project && "$G" --headless --path . --check-only --script res://_shoreband_probe.gd 2>&1 | grep -q "Parse Error" && { echo "parse error" > C:/cw/rb6/band_$T.log; echo "exit 9" >> C:/cw/rb6/band_$T.log; exit 9; }
until mkdir C:/cw/.win_lock 2>/dev/null; do sleep 5; done
echo "rb6-agent $$ $(date)" > C:/cw/.win_lock/owner_rb6
cd $R/godot-project
"$G" --path . --resolution 1600x900 _shoreband_probe.tscn -- --shots C:/cw/rb6/shots --tag $T "$@" > C:/cw/rb6/band_$T.log 2>&1
echo "exit $?" >> C:/cw/rb6/band_$T.log
rm -f C:/cw/.win_lock/owner_rb6 && rmdir C:/cw/.win_lock
