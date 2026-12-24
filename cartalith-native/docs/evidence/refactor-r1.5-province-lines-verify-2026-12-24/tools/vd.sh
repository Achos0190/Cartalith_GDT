# vd.sh FORM THEME CASE SAVE TAG [timeout]
cd C:/cw/t8/cartalith-native
export VD_SAVE=$4 VD_OUT=C:/cw/t8v/out/$5 VD_THEME=$2 VD_CASE=$3
python -I tools/fennara_drive.py C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --shell $1 res://tools/v_drive.gd --dll C:/cw/t8-target/debug/cartalith_godot.dll --out C:/cw/t8v/out/art_$5 --root C:/cw/t8v/shell_$1 --timeout ${6:-900} --fresh > C:/cw/t8v/out/$5.txt 2>&1
echo "$5 exit $?"
