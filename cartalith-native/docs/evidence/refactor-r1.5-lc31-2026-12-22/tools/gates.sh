#!/bin/bash
# LC-31's gates with the switch off, off binaries of the quick profile (release without the whole-program pass; the digests do not depend on it).
export CARGO_TARGET_DIR=C:/cw/t8-target RAYON_NUM_THREADS=3; cd /c/cw/t8/cartalith-native; EV=docs/evidence; O=/c/cw/lc31/gate; OW=C:/cw/lc31/gate; mkdir -p $O
Q=(--config 'profile.lc31.inherits="release"' --config 'profile.lc31.lto=false' --config 'profile.lc31.codegen-units=16' --profile lc31)
say() { echo "$*" | tee -a $O/gates.txt; }
rm -f $O/gates.txt; say "HEAD $(git rev-parse --short HEAD), crates tree $(git rev-parse HEAD:cartalith-native/crates), uncommitted under crates: $(git status --short crates | wc -l)"
cargo test -j 3 "${Q[@]}" -p cartalith-godot --lib --test coast_detail --no-run > $O/build.txt 2>&1
L=$(grep -o '(.*cartalith_godot-[0-9a-f]*\.exe)' $O/build.txt | tr -d '()' | tr '\\' '/'); C=$(grep -o '(.*coast_detail-[0-9a-f]*\.exe)' $O/build.txt | tr -d '()' | tr '\\' '/')
cd crates/cartalith-godot; X="--ignored --nocapture --test-threads 1"
SNAP_REPS=1 $L device_stage_bench $X > $O/bench.txt 2>&1; say "GT-bench CPU: $(grep -o 'DIGEST.*' $O/bench.txt | sort -u)"
$L world_digest::world_digest --exact $X > $O/world.txt 2>&1; grep -o 'WDIG|.*' $O/world.txt | tr -d '\r' > $O/world_lines.txt
tr -d '\r' < ../../$EV/refactor-r1.5-c2-2026-12-22/world_lines.txt > $O/world_ref.txt; say "GT-world against C-2's record: $(cmp $O/world_ref.txt $O/world_lines.txt && echo identical, $(wc -l < $O/world_lines.txt) lines)"
COAST_ARMS="b1;c9;w1;k1;f1;c0" COAST_WORLDS="region800,region3200,world40k" $C $X > $O/coast.txt 2>&1
cd ../..; say "GT-coast: $(sh $EV/refactor-r2-0-2026-12-21/lane-a/gt_coast_cmp.sh $EV/refactor-r0-2026-12-21/baseline/3_coast_run1.log $O/coast.txt | tr '\n' ' ')"
say done
