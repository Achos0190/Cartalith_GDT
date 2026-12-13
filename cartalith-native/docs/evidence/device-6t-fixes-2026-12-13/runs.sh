#!/bin/sh
# Run sixt_fix_drive.gd phases on forms through fennara_drive.py. Usage: runs.sh <tag> <tree> <dll> <root> "<phases>" "<forms>"
G="/c/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
tag=$1; tree=$2; dll=$3; root=$4
for ph in $5; do for fm in $6; do
  out=C:/cw/6t_out/$tag/${ph}_$fm
  mkdir -p $out
  SIX_PHASE=$ph SIX_TAG=$tag DRIVE_SHOTS=$out/full python -I $tree/cartalith-native/tools/fennara_drive.py "$G" --shell $fm res://tools/sixt_fix_drive.gd --dll $dll --out $out --root $root --fresh --timeout 600 > C:/cw/6t_out/$tag/${ph}_$fm.log 2>&1
  echo "$tag $ph $fm exit=$? $(grep -c '^FAIL\|FAIL ' C:/cw/6t_out/$tag/${ph}_$fm.log) fails"
done; done
