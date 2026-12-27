cd /c/cw/emb/cartalith-native; export CARGO_TARGET_DIR=C:/cw/emb-target RAYON_NUM_THREADS=3
. /c/cw/embv_run/env.sh
Q=(--config 'profile.quick.inherits="release"' --config profile.quick.lto=false --config profile.quick.codegen-units=16 --profile quick)
cargo clean "${Q[@]}" -p cartalith-godot -p cartalith-terrain -p cartalith-engine 2>&1 | tail -1
cargo build -j 3 "${Q[@]}" -p cartalith-godot > /c/cw/embv_run/build_head.log 2>&1; echo "build $?"
cargo test --no-run -j 3 "${Q[@]}" -p cartalith-godot > /c/cw/embv_run/buildt_head.log 2>&1; echo "testbuild $?"; grep Executable /c/cw/embv_run/buildt_head.log
