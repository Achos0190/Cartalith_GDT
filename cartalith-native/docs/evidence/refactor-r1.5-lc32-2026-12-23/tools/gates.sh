#!/bin/bash
# LC-32's gates with the switch off, on the clean tree (the digests off binaries of the quick profile: release without the whole-program pass). gates.sh <workspace> <out dir>
export RAYON_NUM_THREADS=3; cd $1; O=$2; EV=docs/evidence; mkdir -p $O; rm -f $O/gates.txt
Q=(--config 'profile.lc32.inherits="release"' --config 'profile.lc32.lto=false' --config 'profile.lc32.codegen-units=16' --profile lc32)
say() { echo "$*" | tee -a $O/gates.txt; }
sum() { grep "^test result" $1 | awk '{p+=$4;f+=$6;i+=$8} END {print p" passed, "f" failed, "i" ignored in "NR" binaries"}'; }
say "HEAD $(git rev-parse --short HEAD), uncommitted under crates: $(git status --short crates | grep -vc '^??')"
for c in hydrology terrain engine godot; do cargo test -j 3 -p cartalith-$c --no-fail-fast -- --test-threads 3 > $O/$c.txt 2>&1; say "cartalith-$c (JS goldens, layering and stage graph inside): $(sum $O/$c.txt)"; done
cargo test -j 3 -p cartalith-gpu --no-run > $O/gpu.txt 2>&1; say "cartalith-gpu builds: $?"
cargo test -j 3 -p cartalith-civ --test civ_it -- --test-threads 3 > $O/civ.txt 2>&1; say "cartalith-civ, civ_it: $(sum $O/civ.txt)"
cargo test -j 3 -p cartalith-engine --features stage-trace --test stage_graph > $O/graph.txt 2>&1; say "stage graph with trace: $(sum $O/graph.txt)"
cargo test -j 3 "${Q[@]}" -p cartalith-engine --features stage-trace --test stage_reference -- --ignored > $O/refs.txt 2>&1; say "stage references, both orders: $(sum $O/refs.txt)"
cargo test -j 3 "${Q[@]}" -p cartalith-godot --lib --test coast_detail --test resave_gate --no-run > $O/build.txt 2>&1
exe() { grep -o "(.*$1-[0-9a-f]*\.exe)" $O/build.txt | tr -d '()' | tr '\\' '/'; }
L=$(exe cartalith_godot); C=$(exe coast_detail); R=$(exe resave_gate); cd crates/cartalith-godot; X="--ignored --nocapture --test-threads 1"
SNAP_REPS=1 $L device_stage_bench $X > $O/bench.txt 2>&1; say "GT-bench CPU: $(grep -o 'DIGEST.*' $O/bench.txt | sort -u)"
$L world_digest::world_digest --exact $X > $O/world.txt 2>&1; grep -o 'WDIG|.*' $O/world.txt | tr -d '\r' > $O/world_lines.txt
{ tr -d '\r' < ../../$EV/refactor-r1.5-seammaths-verify-2026-12-22/gt_world_lines.txt | grep -v 'params'; tr -d '\r' < ../../$EV/refactor-r1.5-lc31-verify-2026-12-22/gates/world_lines.txt | grep 'params\.'; } | sort > $O/world_ref.txt
sort $O/world_lines.txt > $O/world_new.txt; say "GT-world: $(wc -l < $O/world_lines.txt) lines, $(comm -23 $O/world_ref.txt $O/world_new.txt | wc -l) recorded lines missing or changed, $(comm -13 $O/world_ref.txt $O/world_new.txt | wc -l) extra: $(comm -13 $O/world_ref.txt $O/world_new.txt | cut -d'|' -f3 | sort | uniq -c | tr -s ' \n' ' ')"
COAST_ARMS="b1;c9;w1;k1;f1;c0" COAST_WORLDS="region800,region3200,world40k" $C $X > $O/coast.txt 2>&1; tr -d '\r' < $O/coast.txt | grep -o '0x[0-9a-f]\{16\}' | sort > $O/coast_new.txt
tr -d '\r' < ../../$EV/refactor-r1.5-seammaths-verify-2026-12-22/coast_digest_table.md | grep -o '0x[0-9a-f]\{16\}' | sort > $O/coast_ref.txt; say "GT-coast: $(wc -l < $O/coast_new.txt) digests, recorded $(wc -l < $O/coast_ref.txt), in both $(comm -12 $O/coast_ref.txt $O/coast_new.txt | wc -l)"
$R --nocapture > $O/save.txt 2>&1; say "GT-save, io route: $(sum $O/save.txt)"
say done
