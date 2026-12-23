cd C:/cw/fx08c; export CARGO_TARGET_DIR=C:/cw/fx08c-target; K=cartalith-native/crates/cartalith-godot/src; L=cartalith-native/crates/cartalith-engine/tests/layering.rs; O=C:/cw/f8c_scr
run() { (cd cartalith-native; cargo clippy -p cartalith-godot -p cartalith-engine --all-targets -j 3 --message-format=json > $O/clip_$1.json 2> $O/clip_$1.err; tail -1 $O/clip_$1.err); python -I $O/clip.py $O/clip_$1.json > $O/clip_$1.txt; }
run new
for f in $K/regen_bridge.rs $K/regen_keep.rs $K/regen_keep_tests.rs $L; do cp $f $O/$(basename $f).keep; git show 4277df83a:$f > $f; done
run base
for f in $K/regen_bridge.rs $K/regen_keep.rs $K/regen_keep_tests.rs $L; do cp $O/$(basename $f).keep $f; done
diff $O/clip_base.txt $O/clip_new.txt && echo SAME; tail -1 $O/clip_new.txt; git status --short | grep -v '??'; git diff --stat
