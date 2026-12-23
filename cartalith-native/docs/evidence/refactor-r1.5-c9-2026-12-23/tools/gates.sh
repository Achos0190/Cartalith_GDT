#!/bin/bash
# C-9, switch off: everything as in merge8. gates.sh <workspace> <scratch dir>
export RAYON_NUM_THREADS=3; cd $1; O=$2; EV=docs/evidence; mkdir -p $O; rm -f $O/gates.txt
Q=(--config 'profile.quick.inherits="release"' --config 'profile.quick.lto=false' --config 'profile.quick.codegen-units=16' --profile quick)
say() { echo "$(date +%H:%M:%S) $*" | tee -a $O/gates.txt; }
sum() { grep "^test result" $1 | awk '{p+=$4;f+=$6;i+=$8} END {print p" passed, "f" failed, "i" ignored in "NR" binaries"}'; grep -h "FAILED$" $1 | sort -u | head; }
say "HEAD $(git rev-parse --short HEAD), uncommitted under crates: $(git status --short crates | grep -vc '^??')"
for c in hydrology terrain engine civ knowledge godot; do cargo test -j 3 -p cartalith-$c --no-fail-fast -- --test-threads 3 > $O/$c.txt 2>&1; say "cartalith-$c: $(sum $O/$c.txt)"; done
cargo test -j 3 -p cartalith-engine --features stage-trace --test stage_graph > $O/graph.txt 2>&1; say "stage graph with trace: $(sum $O/graph.txt)"
cargo test -j 3 "${Q[@]}" -p cartalith-engine --features stage-trace --test stage_reference -- --include-ignored > $O/refs.txt 2>&1; say "stage references, both orders: $(sum $O/refs.txt)"
cargo test -j 3 -p cartalith-godot --test switch_dump -- --ignored --nocapture --test-threads 1 > $O/switch.txt 2>&1
E2=$EV/refactor-r1.5-seam-on-2026-12-23
say "GT-switch, lines that are not merge8's: $(for t in A:app_defaults E:engine_defaults N:not_offered K:params_table_get; do grep -o "DUMP${t%%:*}|.*" $O/switch.txt | sed "s/^DUMP${t%%:*}|//" | tr -d '\r' | diff <(tr -d '\r' < $EV/refactor-r0-2026-12-21/baseline/6_dump_${t##*:}.txt) - | grep '^[<>]' | grep -v 'causal_tail\|own_age\|age_weathering\|seam_fit\|largest_sea_open\|rebound_lifts_beds\|rock_column'; done | tr '\n' ' ')"
cargo test -j 3 "${Q[@]}" -p cartalith-godot --lib --test coast_detail --no-run > $O/build.txt 2>&1
exe() { grep -o "(.*$1-[0-9a-f]*\.exe)" $O/build.txt | tr -d '()' | tr '\\' '/'; }
L=$(exe cartalith_godot); C=$(exe coast_detail); cd crates/cartalith-godot; X="--ignored --nocapture --test-threads 1"
SNAP_REPS=1 $L device_stage_bench $X > $O/bench.txt 2>&1; say "GT-bench CPU: $(grep -o 'DIGEST.*' $O/bench.txt | sort -u)"
SNAP_WORLD=1 SNAP_REPS=1 $L device_stage_bench $X > $O/planet.txt 2>&1; say "GT-bench planet: $(grep -o 'DIGEST.*' $O/planet.txt | sort -u)"
SNAP_GPU=1 SNAP_REPS=1 $L device_stage_bench $X > $O/gpu.txt 2>&1; say "GT-bench GPU: $(grep -o 'DIGEST.*' $O/gpu.txt | sort -u)"
TILE_REPS=1 TILE_DIGESTS=$O/lodd.txt $L lod_tile_bench $X > $O/lod.txt 2>&1; $L export_digest $X > $O/export.txt 2>&1; $L info_tile_digest $X > $O/info.txt 2>&1
say "GT-lod, export, info: $(grep -ohE 'digest-of-digests [0-9a-f]*' $O/lod.txt $O/export.txt $O/info.txt | tr '\n' ' ')"
$L world_digest::world_digest --exact $X > $O/world.txt 2>&1; grep -o 'WDIG|.*' $O/world.txt | tr -d '\r' | sort > $O/world_lines.txt
say "GT-world: $(wc -l < $O/world_lines.txt) lines; against merge8's: $(diff <(tr -d '\r' < ../../$E2/world_lines.txt | sort) $O/world_lines.txt | grep '^[<>]' | cut -d'|' -f1,3 | sort | uniq -c | tr -s ' \n' ' ')"
$L fh_r2_baseline $X > $O/fh.txt 2>&1; $L g1_baseline $X > $O/g1.txt 2>&1; say "GT-base: $(sum $O/fh.txt) $(sum $O/g1.txt)"
COAST_ARMS="b1;c9;w1;k1;f1;c0" COAST_WORLDS="region800,region3200,world40k" $C $X > $O/coast.txt 2>&1
say "GT-coast: $(tr -d '\r' < $O/coast.txt | grep -o 'COAST [a-z0-9]* s[0-9]* [a-z0-9]*: land [0-9.]*, height digest 0x[0-9a-f]*' | sort | diff <(tr -d '\r' < ../../$E2/coast_digests.txt | sort) - | grep -c '^[<>]') of 90 differ"
cd ../..
cargo clippy -j 3 --workspace --all-targets --message-format short -- --cap-lints warn > $O/clippy.txt 2>&1; say "clippy exit $?, $(tr -d '\r' < $O/clippy.txt | grep -c ': warning: ') warnings, $(grep -c 'error' $O/clippy.txt) lines with error"
say done
