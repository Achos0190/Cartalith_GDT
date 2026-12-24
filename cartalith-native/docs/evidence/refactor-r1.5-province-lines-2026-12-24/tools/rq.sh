# rq.sh FORM THEME LINES [question|card]
cd C:/cw/t8/cartalith-native
N=rules_${4:-question}_drive
export RQ_SAVE=C:/cw/t8/cartalith-native/crates/cartalith-godot/tests/fixtures/project_384cap_512x328_2026-09-28.zip RQ_OUT=C:/cw/t8_pl/rq/$2 RQ_THEME=$2
python -I tools/fennara_drive.py C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --shell $1 res://tools/$N.gd --dll C:/cw/t8-target/debug/cartalith_godot.dll --out C:/cw/t8_pl/rq/art_$1_$2 --root C:/cw/t8_pl/shell --timeout 400 --fresh > C:/cw/t8_pl/rq_$N$1_$2.txt 2>&1
echo "$1 $2 $N exit $?"; grep -v "^ok" C:/cw/t8_pl/rq_$N$1_$2.txt | head -${3:-30} | cut -c1-400
