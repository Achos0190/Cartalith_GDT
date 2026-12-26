#!/bin/bash
cd C:/cw/exitc
G="C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe"
D=C:/cw/exitc-target/debug/cartalith_godot.dll
FX=C:/cw/exitc/cartalith-native/crates/cartalith-godot/tests/fixtures/project_384cap_512x328_2026-09-28.zip
O=C:/cw/exitc_out
run() { # drive form theme
  mkdir -p $O/rq/$1_$2_$3
  RQ_SAVE=$FX RQ_OUT=C:/cw/exitc_check/rq_$1_$2_$3 RQ_THEME=$3 python -I cartalith-native/tools/fennara_drive.py "$G" --shell $2 res://tools/$1.gd --dll $D --out $O/rq/$1_$2_$3 --root C:/cw/exitc_drive --fresh --timeout 600 > $O/rq_$1_$2_$3.log 2>&1
  echo "exit $?" >> $O/rq_$1_$2_$3.log
}
run rules_question_drive desktop dark
run rules_card_drive desktop dark
run rules_question_drive phone light
run rules_card_drive phone dark
run rules_question_drive tablet dark
echo done > $O/all6.done
