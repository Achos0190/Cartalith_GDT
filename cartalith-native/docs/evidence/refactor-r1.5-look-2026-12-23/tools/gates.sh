#!/bin/bash
# gates.sh: the drawing gates at the base and after each of the four commits (one optimised build each), the world gates at the base and the tip.
cd C:/cw/exitc; R=C:/cw/look_run/g; mkdir -p $R; export CARGO_TARGET_DIR=C:/cw/exitc-target RAYON_NUM_THREADS=3
i=0; for c in 1b812d140 c0066d1ac bf052a163 b014115e4 d82391d87; do
  git checkout -q --detach $c || exit 3
  bash C:/cw/look_run/ct.sh test -p cartalith-godot --lib --no-run > $R/build$i.log 2>&1; x=$(grep -oE 'cartalith_godot-[0-9a-f]+\.exe' $R/build$i.log | tail -1); cp C:/cw/exitc-target/quick/deps/$x $R/t$i.exe; i=$((i+1))
done; git checkout -q r1.5-look; git status --short | head -5
cd cartalith-native/crates/cartalith-godot; X="--ignored --nocapture --test-threads 1"
for i in 0 1 2 3 4; do B=$R/t$i.exe
  TILE_REPS=1 TILE_DIGESTS=$R/lodd$i.txt $B lod_tile_bench $X > $R/lod$i.txt 2>&1; $B export_digest $X > $R/exp$i.txt 2>&1; $B info_tile_digest $X > $R/inf$i.txt 2>&1
done
for i in 0 4; do B=$R/t$i.exe; SNAP_REPS=1 $B device_stage_bench $X > $R/bench$i.txt 2>&1; $B world_digest::world_digest --exact $X > $R/world$i.txt 2>&1; grep -o 'WDIG|.*' $R/world$i.txt | tr -d '\r' > $R/wl$i.txt; done
echo gates-done
