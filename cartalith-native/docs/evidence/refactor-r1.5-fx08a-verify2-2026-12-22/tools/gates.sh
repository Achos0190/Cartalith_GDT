#!/bin/bash
# FX-08a verifier: gates on the merged tree, one after another. Logs in C:/cw/fx08v.
cd C:/cw/fx08/cartalith-native; export CARGO_TARGET_DIR=C:/cw/fx08-target CARGO_BUILD_JOBS=5; G=C:/cw/fx08v
python -I tools/par_test.py --out $G/par_logs --workers 4 > $G/par.log 2>&1; echo "par rc $?"; grep -E "par_test:|PROBLEM" $G/par.log
cargo test --workspace --no-fail-fast -- --list > $G/names.txt 2>/dev/null
python -I docs/evidence/refactor-r2-0-2026-12-21/lane-c/tools/namediff.py docs/evidence/refactor-r0-2026-12-21/baseline/1b_test_names_by_binary.tsv $G/names.txt > $G/namediff.txt; head -3 $G/namediff.txt
cargo test -p cartalith-godot --test switch_dump -- --ignored --nocapture --test-threads 1 > $G/switch.log 2>&1; echo "switch rc $?"; grep -E "sha256|test result" $G/switch.log | head
cargo clippy --workspace --all-targets --keep-going --message-format=json -- --cap-lints warn > $G/clippy.json 2> $G/clippy.err; echo "clippy capped rc $?"
cargo test --release -p cartalith-godot --lib world_digest::world_digest -- --exact --ignored --nocapture --test-threads 1 > $G/world.log 2>&1; echo "world rc $?"; tr -d '\r' < $G/world.log | grep -c '^WDIG|'; tr -d '\r' < $G/world.log | grep '^WDIG|' | sha256sum
SNAP_REPS=5 cargo test --release -p cartalith-godot --lib device_stage_bench -- --ignored --nocapture --test-threads 1 > $G/bench.log 2>&1; echo "bench rc $?"; grep DIGEST $G/bench.log | sort | uniq -c
COAST_ARMS="b1;c9" COAST_WORLDS="region800,region3200,world40k" cargo test --release -p cartalith-godot --test coast_detail -- --ignored --nocapture --test-threads 1 > $G/coast.log 2>&1; echo "coast rc $?"

cargo test --workspace --no-fail-fast -- --list > $G/names.txt 2>&1
python -I docs/evidence/refactor-r2-0-2026-12-21/lane-c/tools/namediff.py docs/evidence/refactor-r0-2026-12-21/baseline/1b_test_names_by_binary.tsv $G/names.txt > $G/namediff.txt; head -1 $G/namediff.txt
echo ALLDONE
