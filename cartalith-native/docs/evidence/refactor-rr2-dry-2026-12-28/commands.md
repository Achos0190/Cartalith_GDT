# Commands for the real recording

Run in Git Bash. Each long command goes in the background; each window run takes `C:/cw/.win_lock` by itself.

```sh
export TREE=C:/cw/emb                          # the merged claude/codebase-refactor, clean, after the gate repairs
export COPY=C:/cw/rr2/copy OUT=C:/cw/rr2/rec   # frames stay out of git
export CARGO_TARGET_DIR=C:/cw/emb-target
EV=$TREE/cartalith-native/docs/evidence/refactor-rr2-dry-2026-12-28
GODOT=C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe
MAIN=C:/Users/Vincent/Cartalith_GDT/cartalith-native/godot-project

# 1. Build once, after the last checkout (a library older than a source file is refused).
(cd $TREE/cartalith-native && cargo build -p cartalith-godot -j 3)

# 2. A fresh project copy: tracked files, the untracked *.import files, its own name, two imports, the library.
rm -rf C:/cw/rr2/copy && mkdir -p $COPY/target/debug
cp -r $TREE/cartalith-native/godot-project $COPY/
(cd $MAIN && find . -name '*.import' -not -path './.godot/*') | while read f; do
  [ -e "$COPY/godot-project/${f%.import}" ] && [ ! -e "$COPY/godot-project/$f" ] && cp "$MAIN/$f" "$COPY/godot-project/$f"; done
sed -i 's/^config\/name=.*/config\/name="Cartalith rr2 record"/' $COPY/godot-project/project.godot
cp $CARGO_TARGET_DIR/debug/cartalith_godot.dll $COPY/target/debug/
mkdir -p C:/cw/rr2/impdata
for n in 1 2; do APPDATA=C:/cw/rr2/impdata LOCALAPPDATA=C:/cw/rr2/impdata $GODOT --headless --path $COPY/godot-project --import; done

# 3. Two full passes (40 cells, about 54 minutes of window time each, lock waits not counted).
sh $EV/record.sh A
sh $EV/record.sh B

# 4. New masks from A and B (the lane-d masks are not reused), then the control pass C against A.
python -I $EV/masks_from_runs.py $OUT/masks $OUT/A $OUT/B
sh $EV/record.sh C "declutter desktop" "declutter tablet" "declutter phone" "exportdialog desktop" \
  "exportdialog tablet" "exportdialog phone" "llmpanel desktop" "llmpanel tablet" "llmpanel phone" "townpins desktop" \
  "ctxphone phone" "lmglyph desktop" "plateframe desktop" "plateframe phone" "packclip desktop"   # about 8 minutes
python -I $TREE/cartalith-native/tools/frame_gate.py --ref $OUT/A --run $OUT/C --ref-tag "" --masks $OUT/masks --report $OUT/A_C.json

# 5. Leave-one-out for the cells that leaked (add a pass D of those cells only: sh $EV/record.sh D "declutter phone" ...).
python -I $TREE/cartalith-native/docs/evidence/refactor-r2-0-2026-12-21/lane-d/masks_tool.py holdout \
  --r0 $OUT/A/frames --runs $OUT/B/frames --runs $OUT/C/frames
```

A cell stays pixel-gated only with 0 leaks in at least 4 held-out runs (`frame_gate.py::INFO_CELLS`), so a cell meant to
gate needs a fourth pass D.
