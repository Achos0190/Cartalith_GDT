#!/bin/sh
# Run sixt_fix_drive.gd phases at 1080x2340 / density 2.8125 through drive_vp_host.tscn. Takes C:/cw/.win_lock (mkdir + owner
# file), waits up to 40 min for it, releases only its own. Usage: vprun.sh <tag> <scratch root> "<phases>"
G="/c/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
tag=$1; root=$2
n=0
until mkdir /c/cw/.win_lock 2>/dev/null; do n=$((n+1)); [ $n -gt 480 ] && { echo "lock busy"; exit 3; }; sleep 5; done
echo "6tfix vprun.sh pid $$ root $root $(date)" > /c/cw/.win_lock/owner
for ph in $3; do
  out=C:/cw/6t_out/$tag/${ph}_vp; mkdir -p $out/full
  rm -rf $root/appdata_vp; mkdir -p $root/appdata_vp
  SIX_PHASE=$ph SIX_TAG=$tag DRIVE_SHOTS=$out/full APPDATA=$root/appdata_vp LOCALAPPDATA=$root/appdata_vp CARTALITH_CONFIG_PATH=$root/appdata_vp/c.cfg \
    "$G" --path $root/godot-project --resolution 540x1000 res://tools/drive_vp_host.tscn -- --vp 1080x2340 --force-touch --density 2.8125 \
    --drive res://tools/sixt_fix_drive.gd --out $out > C:/cw/6t_out/$tag/${ph}_vp.log 2>&1 &
  pid=$!; k=0
  while kill -0 $pid 2>/dev/null; do k=$((k+1)); [ $k -gt 180 ] && { kill $pid; echo "$ph killed after 900 s"; }; sleep 5; done
  wait $pid; echo "$tag $ph vp exit=$? $(grep -c '^FAIL\|FAIL ' C:/cw/6t_out/$tag/${ph}_vp.log) fails"
done
rm -f /c/cw/.win_lock/owner; rmdir /c/cw/.win_lock
