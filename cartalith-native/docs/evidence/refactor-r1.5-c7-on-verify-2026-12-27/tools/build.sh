#!/bin/bash
# build.sh <tag>: quick-profile gate binaries of C:/cw/c5 as it stands, copied to C:/cw/c7on_v/bin_<tag>
export CARGO_TARGET_DIR=C:/cw/c4v2-target RAYON_NUM_THREADS=3
cd C:/cw/c5/cartalith-native; B=C:/cw/c7on_v/bin_$1; mkdir -p $B
Q=(--config 'profile.quick.inherits="release"' --config 'profile.quick.lto=false' --config 'profile.quick.codegen-units=16' --profile quick)
cargo test -j 3 "${Q[@]}" -p cartalith-godot --lib --no-run > $B/build.txt 2>&1 || { tail -30 $B/build.txt; exit 1; }
cp "$(grep -o "(.*cartalith_godot-[0-9a-f]*\.exe)" $B/build.txt | tr -d '()' | tr '\\' '/')" $B/cartalith_godot.exe
tail -3 $B/build.txt; ls -la $B
