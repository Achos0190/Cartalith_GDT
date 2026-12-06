#!/bin/bash
# cs0.sh ARM: `town_river_census::cs0_hazard_census` (#[ignore]d, dev profile, one thread) over an arm's two 2 048 dumps:
# B-FK1 and the towns set back without a reason. Output in C:/cw/hreach/runs/cs0/.
mkdir -p C:/cw/hreach/runs/cs0; cd C:/cw/wt_hreach/cartalith-native
export CARGO_TARGET_DIR=C:/cw/target_hreach
CS0_DUMP=C:/cw/hreach/runs/$1/w483920_2048.jsonl cargo test -p cartalith-godot --lib -j 4 cs0_hazard_census -- --ignored --nocapture --test-threads=1 > C:/cw/hreach/runs/cs0/cs0_$1_483920.txt 2>&1; echo "$1 483920 $?" >> C:/cw/hreach/runs/cs0/status.txt
P=C:/cw/owner_repro/seed532187_params.txt; [ -f C:/cw/hreach/runs/$1/owner_params.txt ] && P=C:/cw/hreach/runs/$1/owner_params.txt
CS0_DUMP=C:/cw/hreach/runs/$1/w532187_2048.jsonl CS0_PARAMS=$P cargo test -p cartalith-godot --lib -j 4 cs0_hazard_census -- --ignored --nocapture --test-threads=1 > C:/cw/hreach/runs/cs0/cs0_$1_532187.txt 2>&1; echo "$1 532187 $?" >> C:/cw/hreach/runs/cs0/status.txt
