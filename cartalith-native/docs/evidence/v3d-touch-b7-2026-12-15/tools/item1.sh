#!/bin/sh
# v3g lane, item 1: the v3dtouch and v3d phases of sixt3_drive.gd, before (main's view3d.gd) and after, phone and tablet in
# the SubViewport host, desktop v3d through fennara_drive's shell. Scratch roots only.
G="C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
VP="python -I C:/cw/v3g/cartalith-native/tools/vp_drive.py"
S=/c/cw/v3g_s/godot-project
O=C:/cw/v3g_out/item1
cp /c/cw/v3g_tools/view3d_main.gd $S/shell/view3d.gd
$VP "$G" C:/cw/v3g_s res://tools/sixt3_drive.gd $O/before_ph v3dtouch 1080x2340 2.8125 SIX_PHASE=v3dtouch SIX_TAG=before
$VP "$G" C:/cw/v3g_s res://tools/sixt3_drive.gd $O/before_tab v3dtouch 1700x1000 1.0 SIX_PHASE=v3dtouch SIX_TAG=before
cp /c/cw/v3g/cartalith-native/godot-project/shell/view3d.gd $S/shell/view3d.gd
$VP "$G" C:/cw/v3g_s res://tools/sixt3_drive.gd $O/after_ph v3dtouch 1080x2340 2.8125 SIX_PHASE=v3dtouch SIX_TAG=after
$VP "$G" C:/cw/v3g_s res://tools/sixt3_drive.gd $O/after_tab v3dtouch 1700x1000 1.0 SIX_PHASE=v3dtouch SIX_TAG=after
$VP "$G" C:/cw/v3g_s res://tools/sixt3_drive.gd $O/after_ph_v3d v3d 1080x2340 2.8125 SIX_PHASE=v3d SIX_TAG=after
$VP "$G" C:/cw/v3g_s res://tools/sixt3_drive.gd $O/after_tab_v3d v3d 1700x1000 1.0 SIX_PHASE=v3d SIX_TAG=after
SIX_PHASE=v3d SIX_TAG=after python -I C:/cw/v3g/cartalith-native/tools/fennara_drive.py "$G" --shell desktop res://tools/sixt3_drive.gd --dll C:/cw/v3g_dll/fix.dll --out $O/after_desk_v3d --root C:/cw/v3g_fd --timeout 900 --fresh
echo "desktop v3d exit $?"
