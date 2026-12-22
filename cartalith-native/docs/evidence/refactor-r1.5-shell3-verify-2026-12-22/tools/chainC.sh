cd C:/cw/s3v_scr; R=C:/cw/s3v_run/cartalith-native; W=C:/cw/fx08/cartalith-native; O=C.txt; : > $O; export RAYON_NUM_THREADS=3
mine() { (cd $W; for f in $(git ls-files godot-project/shell godot-project/map_overlay.gd | grep '\.gd$'); do cmp -s $f $R/$f || { mkdir -p $(dirname $R/$f); cp $f $R/$f; }; done); echo "shell: merged" >> C:/cw/s3v_scr/$O; }
from() { (cd $W; rm -f $R/godot-project/shell/regenerate_cards.gd; git archive $1 godot-project/shell godot-project/map_overlay.gd | tar -x -C $R); echo "shell: $1" >> C:/cw/s3v_scr/$O; }
r() { python win.py $1 $2 $3 $4 >> $O; grep -aE "FAIL|RESULT|S3V|SCRIPT ERROR|----" w_$1/run.log | cut -c1-1300 >> $O; }
mine; for i in 1 2 3 4 5; do r exo_m$i _s3v_exo phone 600; done
r legacy2 _s3v_legacy none 600
from r1.5-shell-bugs; for i in 1 2 3 4 5; do r exo_b$i _s3v_exo phone 600; done
from claude/codebase-refactor; r legacy_base _legacyimport_probe none 600
G() { for p in factionhub declutter; do for f in desktop phone; do python -I $W/tools/run_probe.py $p $f --proj $R/godot-project --out-root $1 --scratch C:/cw/s3v_scr/gui_app --timeout 900 >> $O 2>&1; done; done; }
mkdir -p fr_base fr_mine; G C:/cw/s3v_scr/fr_base; python -I $W/tools/run_probe.py factionhub phone --proj $R/godot-project --tag b --out-root C:/cw/s3v_scr/fr_base --scratch C:/cw/s3v_scr/gui_app --timeout 900 >> $O 2>&1
mine; G C:/cw/s3v_scr/fr_mine
python -I $W/tools/frame_gate.py --masks $W/docs/evidence/refactor-r2-0-2026-12-21/lane-d/masks --ref C:/cw/s3v_scr/fr_base --run C:/cw/s3v_scr/fr_mine --probe factionhub --probe declutter --report C:/cw/s3v_scr/frames.txt 2>&1 | tail -60 >> $O
echo CHAINC >> $O
