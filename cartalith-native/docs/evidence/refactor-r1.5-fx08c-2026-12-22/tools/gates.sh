# FX-08c's gates, one after another; a gate named in done.txt is not run again. The full suite is the verifier's.
cd C:/cw/fx08c/cartalith-native; export CARGO_TARGET_DIR=C:/cw/fx08c-target RAYON_NUM_THREADS=3
G=C:/cw/f8c_scr/final; mkdir -p $G; touch $G/done.txt; EV=docs/evidence; R=C:/cw/f8c_run/cartalith-native; O=C:/cw/f8c_old/cartalith-native
FX=crates/cartalith-godot/tests/fixtures
need() { ! grep -q "^$1 " $G/done.txt; }
ok() { echo "$1 | $2" | tee -a $G/done.txt; }
sumup() { tr -d '\r' < $1 | grep -E "RESULT|FAIL|SCRIPT ERROR|^exit|passed|failed" | cut -c1-160 | tail -${2:-4} | tr '\n' ' '; }
for x in "run phone 10" "run phone 74" "run desktop 10"; do n=pic_${x// /_}; if need $n; then ok $n "$(bash C:/cw/f8c_scr/pics.sh $x | grep -E "FAIL|RESULT" | tr "\n" " ")"; fi; done
if need check; then ok check "$(bash C:/cw/f8c_scr/sync.sh 2>/dev/null | tr '\n' ' ')"; fi
for f in desktop tablet phone393; do if need flow_$f; then bash C:/cw/f8c_scr/flow.sh $f final same,ask,waiting,beside,fail,center,other,unsaid,shape,begun,words,old > $G/flow_$f.txt 2>&1; ok flow_$f "$(grep -E 'RESULT|FAIL|SCRIPT' $G/flow_$f.txt | cut -c1-200 | tr '\n' ' ')"; fi; done
if need func; then ( export APPDATA=$G/appdata LOCALAPPDATA=$G/appdata CARTALITH_CONFIG_PATH=$G/appdata/cfg; mkdir -p $APPDATA
  C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path $R/godot-project _func_shape_probe.tscn -- --out $G/func.tsv --world $PWD/$FX/resave_gate/populated_2026-12-21.ctl ) > $G/func.log 2>&1
  tr -d '\r' < $G/func.tsv | sort > $G/func.sorted; tr -d '\r' < $EV/refactor-r2-0-2026-12-21/lane-c/shapes/run5_after_fix_shapes.tsv | sort | diff - $G/func.sorted > $G/func.diff
  ok func "$(tr '\n' ' ' < $G/func.diff)"; fi
if need has; then ok has "$(sh tools/has_func_join.sh 2>&1 | tail -4 | tr '\n' ' ')"; fi
for f in desktop tablet phone; do for p in _shellc_probe.gd _shellf_probe; do
  if need $p.$f; then python -I C:/cw/f8c_scr/win1.py $p $f final > $G/$p.$f.txt 2>&1; ok $p.$f "$(sumup $G/$p.$f.txt)"; fi; done; done
if need frames; then rm -rf C:/cw/f8c_scr/fr_*; mkdir -p C:/cw/f8c_scr/fr_base C:/cw/f8c_scr/fr_mine
  for w in "base $O" "mine $R"; do set -- $w; for p in factionhub declutter; do for f in desktop phone; do python -I C:/cw/f8c_scr/win1.py run_probe $p $f $2/godot-project C:/cw/f8c_scr/fr_$1; done; done; done > $G/frames.log 2>&1
  python -I tools/frame_gate.py --masks $EV/refactor-r2-0-2026-12-21/lane-d/masks --ref C:/cw/f8c_scr/fr_base --run C:/cw/f8c_scr/fr_mine --probe factionhub --probe declutter --report $G/frames.txt > $G/frames.out 2>&1
  ok frames "rc $? $(tail -3 $G/frames.out | tr '\n' ' ')"; fi
if need layering; then cargo test -p cartalith-engine --test layering -j 3 -- --test-threads 3 > $G/layering.log 2>&1; ok layering "$(grep 'test result' $G/layering.log)"; fi
if need crate; then cargo test -p cartalith-godot -j 3 --no-fail-fast -- --test-threads 3 > $G/crate.log 2>&1; ok crate "rc $? $(grep 'test result' $G/crate.log | awk '{p+=$4; f+=$6; i+=$8} END {print p" passed "f" failed "i" ignored in "NR" programs"}')"; fi
echo ALLDONE | tee -a $G/done.txt
