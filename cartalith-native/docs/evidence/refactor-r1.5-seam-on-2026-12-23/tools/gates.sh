#!/bin/bash
# The switch-on's gates on the committed tree. gates.sh <workspace> <scratch dir>
export RAYON_NUM_THREADS=3; cd $1; O=$2; EV=docs/evidence; mkdir -p $O; rm -f $O/gates.txt
Q=(--config 'profile.lc32.inherits="release"' --config 'profile.lc32.lto=false' --config 'profile.lc32.codegen-units=16' --profile lc32)
say() { echo "$(date +%H:%M:%S) $*" | tee -a $O/gates.txt; }
sum() { grep "^test result" $1 | awk '{p+=$4;f+=$6;i+=$8} END {print p" passed, "f" failed, "i" ignored in "NR" binaries"}'; grep -h "FAILED$" $1 | sort -u | head; }
say "HEAD $(git rev-parse --short HEAD), uncommitted under crates: $(git status --short crates | grep -vc '^??')"
for c in hydrology terrain engine civ knowledge godot; do cargo test -j 3 -p cartalith-$c --no-fail-fast -- --test-threads 3 > $O/$c.txt 2>&1; say "cartalith-$c: $(sum $O/$c.txt)"; done
cargo test -j 3 -p cartalith-engine --features stage-trace --test stage_graph > $O/graph.txt 2>&1; say "stage graph with trace: $(sum $O/graph.txt)"
cargo test -j 3 "${Q[@]}" -p cartalith-engine --features stage-trace --test stage_reference -- --include-ignored > $O/refs.txt 2>&1; say "stage references, both orders: $(sum $O/refs.txt)"
cargo test -j 3 -p cartalith-godot --test switch_dump -- --ignored --nocapture --test-threads 1 > $O/switch.txt 2>&1
for t in A:app_defaults E:engine_defaults N:not_offered K:params_table_get; do grep -o "DUMP${t%%:*}|.*" $O/switch.txt | sed "s/^DUMP${t%%:*}|//" | tr -d '\r' > $O/dump_${t##*:}.txt; say "GT-switch ${t##*:} against R0: $(diff <(tr -d '\r' < $EV/refactor-r0-2026-12-21/baseline/6_dump_${t##*:}.txt) $O/dump_${t##*:}.txt | grep '^[<>]' | tr '\n' ' ' | cut -c1-900)"; done
cargo clippy -j 3 --workspace --all-targets --message-format short -- --cap-lints warn > $O/clippy.txt 2>&1; say "clippy exit $?, $(tr -d '\r' < $O/clippy.txt | grep -c ': warning: ') warnings, $(grep -c 'error' $O/clippy.txt) lines with error"
say done
