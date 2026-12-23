#!/bin/bash
# usage: ak1_gates.sh <tag> [cost]  -- GT-world, GT-bench CPU (and the digest cost) on the current tree, release
cd C:/cw/exitc/cartalith-native; export CARGO_TARGET_DIR=C:/cw/exitc-target
L=docs/evidence/refactor-r1.5-ak1-2026-12-23/logs; T=$1
if [ "$2" = cost ]; then
  cargo test -j 3 --release -p cartalith-godot --lib the_land_digest_cost -- --ignored --nocapture --test-threads 1 > $L/${T}_cost.log 2>&1
  tr -d '\r' < $L/${T}_cost.log | grep '^AK1|' > $L/${T}_cost.txt
fi
cargo test -j 3 --release -p cartalith-godot --lib world_digest::world_digest -- --exact --ignored --nocapture --test-threads 1 > $L/${T}_world.log 2>&1
tr -d '\r' < $L/${T}_world.log | grep '^WDIG|' > $L/${T}_wdig.txt
echo "world $(wc -l < $L/${T}_wdig.txt) $(sha256sum < $L/${T}_wdig.txt)" > $L/${T}_done.txt
cmp <(tr -d '\r' < $L/base_wdig.txt) $L/${T}_wdig.txt && echo "GT-world lines identical to base" >> $L/${T}_done.txt || echo "GT-world DIFFERS" >> $L/${T}_done.txt
SNAP_REPS=5 cargo test -j 3 --release -p cartalith-godot --lib device_stage_bench -- --ignored --nocapture --test-threads 1 > $L/${T}_bench.log 2>&1
grep DIGEST $L/${T}_bench.log | sort | uniq -c >> $L/${T}_done.txt
echo GATESDONE >> $L/${T}_done.txt
