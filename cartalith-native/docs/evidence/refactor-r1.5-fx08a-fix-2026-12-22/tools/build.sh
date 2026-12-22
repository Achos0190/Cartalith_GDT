cd C:/cw/fx08/cartalith-native; export CARGO_TARGET_DIR=C:/cw/fx08-target
cargo build -p cartalith-godot -j 5 > C:/cw/fx08_dll.log 2>&1 || { grep -E "^error" -A9 C:/cw/fx08_dll.log | head -70; echo BUILD_ERROR; exit 1; }
cp C:/cw/fx08-target/debug/cartalith_godot.dll C:/cw/fx08_run/cartalith-native/target/debug/cartalith_godot.dll
