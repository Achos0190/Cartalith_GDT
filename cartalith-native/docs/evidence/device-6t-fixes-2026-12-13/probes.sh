#!/bin/sh
# Re-run the affected probes and drives. Usage: probes.sh <tag> <root> <tree> <dll>
G="/c/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
tag=$1; root=$2; tree=$3; dll=$4
O=C:/cw/6t_out/probes_$tag; mkdir -p $O
P=$root/godot-project
for p in _storymenus_probe _ctxphone_probe _cardbtn_probe _backnav_probe; do cp $tree/cartalith-native/godot-project/$p.gd $tree/cartalith-native/godot-project/$p.tscn $P/; done
n=0; until mkdir /c/cw/.win_lock 2>/dev/null; do n=$((n+1)); [ $n -gt 480 ] && { echo "lock busy"; exit 3; }; sleep 5; done
echo "6tfix probes.sh pid $$ $(date)" > /c/cw/.win_lock/owner
run() { name=$1; shift; ad=$root/appdata_pr; rm -rf $ad; mkdir -p $ad
  APPDATA=$ad LOCALAPPDATA=$ad CARTALITH_CONFIG_PATH=$ad/c.cfg "$G" --path $P "$@" > $O/$name.log 2>&1 &
  pid=$!; k=0; while kill -0 $pid 2>/dev/null; do k=$((k+1)); [ $k -gt 120 ] && { kill $pid; echo "$name killed"; }; sleep 5; done
  wait $pid; echo "$tag $name exit=$? $(grep -E 'GREEN|RED|passed|FAIL' $O/$name.log | tail -1 | cut -c1-150)"; }
run storymenus_desktop --resolution 1366x768 res://_storymenus_probe.tscn -- --vp 1366x768 --out $O/sm_d
run storymenus_tablet --resolution 1280x800 res://_storymenus_probe.tscn -- --force-touch --vp 2560x1600 --out $O/sm_t
run storymenus_phone --resolution 540x1000 res://_storymenus_probe.tscn -- --force-touch --vp 1080x2340 --out $O/sm_p
run ctxphone --resolution 540x1000 res://_ctxphone_probe.tscn -- --vp 1080x2340 --force-touch
run cardbtn --resolution 540x1000 res://_cardbtn_probe.tscn -- --vp 1080x2340 --force-touch --density 2.625 --shot $O/cardbtn.png
run backnav_phone --resolution 393x852 res://_backnav_probe.tscn -- --force-touch
run backnav_desktop --resolution 1600x900 res://_backnav_probe.tscn
rm -f /c/cw/.win_lock/owner; rmdir /c/cw/.win_lock
F="python -I $tree/cartalith-native/tools/fennara_drive.py $G"
d() { name=$1; shift; env "$@" > /dev/null; }
for fm in desktop phone; do
  RAISED_SHOTS=$O/raised_$fm $F --shell $fm res://tools/raised_landmarks_drive.gd --dll $dll --out $O/raised_$fm --root $root --fresh --timeout 900 > $O/raised_$fm.log 2>&1; echo "$tag raised $fm exit=$?"
  LP_OUT=$O/lp_$fm $F --shell $fm res://tools/longship_party_drive.gd --dll $dll --out $O/lp_$fm --root $root --fresh --timeout 900 > $O/lp_$fm.log 2>&1; echo "$tag longship $fm exit=$?"
done
for fm in desktop tablet phone_393; do
  TLR_MODE=$tag DRIVE_SHOTS=$O/tlr_$fm $F --shell $fm res://tools/timeline_rfix_drive.gd --dll $dll --out $O/tlr_$fm --root $root --fresh --timeout 900 > $O/tlr_$fm.log 2>&1; echo "$tag timeline_rfix $fm exit=$?"
done
for fm in desktop tablet phone; do
  $F --shell $fm res://tools/ladder_drive.gd --dll $dll --out $O/ladder_$fm --root $root --fresh --timeout 600 > $O/ladder_$fm.log 2>&1; echo "$tag ladder $fm exit=$?"
done
for fm in tablet desktop phone; do
  PADLAG_VAULT=C:/cw/6t_padlag_vault $F --shell $fm res://tools/pad_lag_drive.gd --dll $dll --out $O/padlag_$fm --root $root --fresh --timeout 900 > $O/padlag_$fm.log 2>&1; echo "$tag padlag $fm exit=$?"
done
