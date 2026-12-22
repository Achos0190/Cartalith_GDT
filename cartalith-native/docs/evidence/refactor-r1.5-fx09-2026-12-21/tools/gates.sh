#!/bin/bash
# FX-09 final gates, one after another, so no two compete for the CPU. Logs under C:/cw/fx09app/g.
cd C:/cw/fx09/cartalith-native; export CARGO_TARGET_DIR=C:/cw/fx09-target CARGO_BUILD_JOBS=4; G=C:/cw/fx09app/g; mkdir -p $G
python -I tools/par_test.py --out $G/par_logs --workers 3 > $G/par.log 2>&1; echo "par rc $?"; tail -2 $G/par.log
cargo test --workspace --no-fail-fast -- --list > $G/names.txt 2>&1
python -I docs/evidence/refactor-r2-0-2026-12-21/lane-c/tools/namediff.py docs/evidence/refactor-r0-2026-12-21/baseline/1b_test_names_by_binary.tsv $G/names.txt
cargo test --release -p cartalith-godot --lib world_digest::world_digest -- --exact --ignored --nocapture --test-threads 1 > $G/world.log 2>&1; echo "world rc $?"
cargo test --release -p cartalith-godot --lib export_digest -- --ignored --nocapture --test-threads 1 > $G/export.log 2>&1; echo "export rc $?"; grep digest-of $G/export.log
SNAP_REPS=5 cargo test --release -p cartalith-godot --lib device_stage_bench -- --ignored --nocapture --test-threads 1 > $G/bench.log 2>&1; echo "bench rc $?"; grep DIGEST $G/bench.log
cargo test -p cartalith-engine --test layering 2>&1 | grep "test result"
cargo clippy --workspace --all-targets > $G/clippy_plain.log 2>&1; echo "clippy rc $?"
cargo clippy --workspace --all-targets --keep-going --message-format=json -- --cap-lints warn > $G/clippy.json 2> $G/clippy.err; echo "clippy capped rc $?"
echo ALLDONE
