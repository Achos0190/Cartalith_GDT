# zoomcost run in je_root (its viewport_host.gd as left by the last je_run). $1 = tag. Takes C:/cw/.win_lock.
export APPDATA=C:/cw/je_root/appdata LOCALAPPDATA=C:/cw/je_root/localappdata CARTALITH_CONFIG_PATH=C:/cw/je_root/appdata/cartalith_settings.cfg
G="C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
until mkdir C:/cw/.win_lock 2>/dev/null; do sleep 0.2; done
echo "je_zc $1 pid $$ root C:/cw/je_root $(date)" > C:/cw/.win_lock/owner
cd C:/cw/je_root/godot-project && "$G" --path . _zoomcost_probe.tscn -- --out C:/cw/je_zc/$1 --tag $1 --notches 24 > C:/cw/je_zc_$1.log 2>&1
rm -f C:/cw/.win_lock/owner && rmdir C:/cw/.win_lock
grep -E "frames over|notch:|pan at|idle frame|PROBE-RESULT" C:/cw/je_zc_$1.log
