#!/bin/bash
# The wrapper (a pass-through rustc at this lane's own path) gives this lane's crates their own names in the shared target.
# Clippy sets that variable itself, so it gets its own target.
# The seam fixes' gates, one after another, in C:/cw/seamx with the shared C:/cw/merge-target. Output in C:/cw/seam_run/g.
O=/c/cw/seam_run/g; OW=C:/cw/seam_run/g; mkdir -p $O; cd /c/cw/seamx/cartalith-native; export CARGO_TARGET_DIR=C:/cw/merge-target RUSTC_WORKSPACE_WRAPPER=C:/cw/seamx_run/wrap/seamwrap.exe; EV=docs/evidence
R0=$EV/refactor-r0-2026-12-21; A=$EV/refactor-r2-0-2026-12-21/lane-a; B=$EV/refactor-r2-0-2026-12-21/lane-b; MV=$EV/refactor-merge-verify-2026-12-21
G="cargo test --release -j 3 -p cartalith-godot"; X="-- --ignored --nocapture --test-threads 1"
say() { echo "$(date +%H:%M) $*" | tee -a $O/gates.txt; }
say "HEAD $(git rev-parse --short HEAD), tracked files changed: $(git status --short | grep -vc '^??')"
SNAP_REPS=2 $G --lib device_stage_bench $X > $O/bench_cpu.txt 2>&1; say "GT-bench CPU $(grep -o 'DIGEST.*' $O/bench_cpu.txt | sort -u)"
$G --lib world_digest::world_digest -- --exact --ignored --nocapture --test-threads 1 > $O/world.txt 2>&1
grep -o 'WDIG|.*' $O/world.txt | tr -d '\r' > $O/world_lines.txt; say "GT-world lines $(wc -l < $O/world_lines.txt) sha256 $(sha256sum < $O/world_lines.txt | cut -d' ' -f1); against the C-2 preparation's: $(cmp $O/world_lines.txt <(tr -d '\r' < $EV/refactor-r1.5-c2-prep-2026-12-22/world_lines.txt) && echo IDENTICAL)"
for i in 1 2 3; do TILE_REPS=2 TILE_DIGESTS=$OW/lod_$i.txt $G --lib lod_tile_bench $X > $O/lod_run$i.txt 2>&1; done; say "GT-lod $(grep -oh 'digest-of-digests [0-9a-f]*' $O/lod_run?.txt | sort | uniq -c | tr '\n' ' ')"
$G --lib export_digest $X > $O/export.txt 2>&1; say "GT-export lines that differ from lane B's record: $(diff <(grep -oh 'EXPORT .*' $O/export.txt | tr -d '\r') <(grep -oh 'EXPORT .*' $B/export_digest_run1.txt | tr -d '\r') | grep -c '^[<>]') of $(grep -c 'EXPORT ' $O/export.txt)"
$G --lib info_tile_digest $X > $O/info.txt 2>&1; say "GT-info lines that differ from lane B's record: $(diff <(grep -oh 'INFO .*' $O/info.txt | tr -d '\r') <(grep -oh 'INFO .*' $B/info_tile_digest_run1.txt | tr -d '\r') | grep -c '^[<>]') of $(grep -c 'INFO ' $O/info.txt)"
COAST_ARMS="b1;c9;w1;k1;f1;c0" COAST_WORLDS="region800,region3200,world40k" $G --test coast_detail $X > $O/coast.txt 2>&1; say "GT-coast $(sh $A/gt_coast_cmp.sh $R0/baseline/3_coast_run1.log $O/coast.txt | tr '\n' ' ')"
python -I tools/par_test.py --workers 3 --out $OW/par_logs > $O/par.txt 2>&1; say "GT-par $(grep 'par_test:' $O/par.txt | tail -1)"
cargo test -j 3 -p cartalith-godot --test switch_dump $X > $O/switch.txt 2>&1; sh $A/gt_switch_hashes.sh $O/switch.txt > $O/switch.sha256; say "GT-switch $(cut -c1-10 $O/switch.sha256 | tr '\n' ' ')"
cargo test -j 3 -p cartalith-engine --test layering > $O/layer.txt 2>&1; say "GT-layer $(grep 'test result' $O/layer.txt)"
cargo clippy --target-dir C:/cw/seamx_run/clippy -j 3 --workspace --all-targets --keep-going --message-format=json -- --cap-lints warn > $O/clippy.json 2> $O/clippy.err; python -I $MV/lint_compare.py C:/Users/Vincent/Cartalith_GDT/cartalith-native/$R0/baseline/7_clippy_capped.json $OW/clippy.json > $O/lint.txt 2>&1; say "GT-lint $(head -3 $O/lint.txt | tr '\n' ' ')"
cargo clippy --target-dir C:/cw/seamx_run/clippy -j 3 --workspace --all-targets > $O/clippy_cfg.txt 2>&1; say "clippy as configured exit $?"
say done
