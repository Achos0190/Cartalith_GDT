cd /c/cw/embv_base/cartalith-native; export CARGO_TARGET_DIR=C:/cw/embv_base-target RAYON_NUM_THREADS=3
Q=(--config 'profile.quick.inherits="release"' --config profile.quick.lto=false --config profile.quick.codegen-units=16 --profile quick)
cargo build -j 3 "${Q[@]}" -p cartalith-godot > /c/cw/embv_run/build_base.log 2>&1; echo "build $?"
cp /c/cw/embv_base-target/quick/cartalith_godot.dll /c/cw/embv_run/base.dll && echo copied
