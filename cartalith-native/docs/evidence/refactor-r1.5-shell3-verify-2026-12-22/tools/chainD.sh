cd C:/cw/s3v_scr; R=C:/cw/s3v_run/cartalith-native; W=C:/cw/fx08/cartalith-native; G=C:/cw/s3v_scr/gates
(cd $W; rm -f $R/godot-project/shell/regenerate_cards.gd; git archive claude/codebase-refactor godot-project/shell godot-project/map_overlay.gd | tar -x -C $R)
for s in 1200 483920; do bash hl.sh fb _s3v_frames.tscn $s $G/frames_base_$s.txt; grep -a RESULT hl_fb/run.log; done
(cd $W; for f in $(git ls-files godot-project/shell godot-project/map_overlay.gd | grep '\.gd$'); do cmp -s $f $R/$f || { mkdir -p $(dirname $R/$f); cp $f $R/$f; }; done)
for s in 1200 483920; do bash hl.sh fm _s3v_frames.tscn $s $G/frames_merged_$s.txt; grep -a RESULT hl_fm/run.log; done
bash chainB.sh; python frames_cmp.py > frames_cmp.txt 2>&1
