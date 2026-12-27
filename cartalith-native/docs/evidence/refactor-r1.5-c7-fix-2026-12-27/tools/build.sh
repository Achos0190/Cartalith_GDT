#!/bin/bash
# build.sh <tag>: the gates' binaries with the quick profile, copied to C:/cw/c7f_run/bin_<tag>
export CARGO_TARGET_DIR=C:/cw/c4v2-target RAYON_NUM_THREADS=3
cd C:/cw/c5/cartalith-native; B=C:/cw/c7f_run/bin_$1; mkdir -p $B
Q=(--config 'profile.quick.inherits="release"' --config 'profile.quick.lto=false' --config 'profile.quick.codegen-units=16' --profile quick)
cargo test -j 3 "${Q[@]}" -p cartalith-godot --test coast_detail --lib --no-run > $B/build.txt 2>&1 || { tail -30 $B/build.txt; exit 1; }
for t in coast_detail cartalith_godot; do cp "$(grep -o "(.*$t-[0-9a-f]*\.exe)" $B/build.txt | tr -d '()' | tr '\\' '/')" $B/$t.exe; done
cargo test -j 3 "${Q[@]}" -p cartalith-engine --features stage-trace --test stage_reference --no-run > $B/build_ref.txt 2>&1 || { tail -30 $B/build_ref.txt; exit 1; }
cp "$(grep -o "(.*stage_reference-[0-9a-f]*\.exe)" $B/build_ref.txt | tr -d '()' | tr '\\' '/')" $B/stage_reference.exe
ls -la $B
