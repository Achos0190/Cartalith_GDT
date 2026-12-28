#!/bin/bash
# build.sh <tag> [root]: the gates' binary, stage references and the library, from <root>, copied to C:/cw/glv_run/bin_<tag>
export CARGO_TARGET_DIR=C:/cw/pile-target RAYON_NUM_THREADS=3
cd ${2:-C:/cw/pile}/cartalith-native || exit 1; B=C:/cw/glv_run/bin_$1; mkdir -p $B; git rev-parse HEAD > $B/head.txt; git status --short -uno >> $B/head.txt
Q=(--config 'profile.quick.inherits="release"' --config 'profile.quick.lto=false' --config 'profile.quick.codegen-units=16' --profile quick)
one() { cp "$(grep -o "(.*$2-[0-9a-f]*\.exe)" $1 | tr -d '()' | tr '\\' '/')" $B/$2.exe; }
if [ "$3" != dll ]; then
cargo test -j 3 "${Q[@]}" -p cartalith-godot --lib --no-run > $B/build.txt 2>&1 || { tail -30 $B/build.txt; exit 1; }; one $B/build.txt cartalith_godot
fi
if [ "$3" != lib ]; then
cargo build -j ${J:-3} "${Q[@]}" -p cartalith-godot > $B/build_dll.txt 2>&1 || { tail -30 $B/build_dll.txt; exit 1; }; cp C:/cw/pile-target/quick/cartalith_godot.dll $B/
fi
ls -la $B
