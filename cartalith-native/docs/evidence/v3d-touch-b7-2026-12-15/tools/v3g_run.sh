#!/bin/sh
# v3g lane: run one windowed probe scene in the scratch copy under C:/cw/.win_lock. Usage: v3g_run.sh <tag> <res> <scene> [-- args]
G="/c/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
tag=$1; res=$2; scene=$3; shift 3
mkdir -p /c/cw/v3g_out
n=0
until mkdir /c/cw/.win_lock 2>/dev/null; do n=$((n+1)); [ $n -gt 720 ] && { echo "lock busy"; exit 3; }; sleep 5; done
echo "v3g lane pid $$ $tag $(date)" > /c/cw/.win_lock/owner
rm -rf /c/cw/v3g_ad; mkdir -p /c/cw/v3g_ad
APPDATA=C:/cw/v3g_ad LOCALAPPDATA=C:/cw/v3g_ad CARTALITH_CONFIG_PATH=C:/cw/v3g_ad/c.cfg "$G" --path C:/cw/v3g_s/godot-project --resolution $res $scene "$@" > /c/cw/v3g_out/$tag.log 2>&1 &
pid=$!; k=0
while kill -0 $pid 2>/dev/null; do k=$((k+1)); [ $k -gt 240 ] && { kill $pid; echo "$tag killed after 1200 s"; }; sleep 5; done
wait $pid; rc=$?
rm -f /c/cw/.win_lock/owner; rmdir /c/cw/.win_lock
echo "$tag exit=$rc fails=$(grep -c '^FAIL' /c/cw/v3g_out/$tag.log) $(grep -m1 'RESULT\|checks=' /c/cw/v3g_out/$tag.log)"
