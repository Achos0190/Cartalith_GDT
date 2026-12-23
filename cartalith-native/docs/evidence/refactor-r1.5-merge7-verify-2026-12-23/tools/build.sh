cd /c/cw/t8/cartalith-native; export CARGO_TARGET_DIR=C:/cw/t8-target CARGO_BUILD_JOBS=3
cargo build -p cartalith-godot --message-format short 2>&1 | grep -E "error|Finished|warning: unused" | head -40; echo "BUILD1 done"
cargo test --workspace --no-run --message-format short 2>&1 | grep -E "error|Finished" | head -60; echo "BUILD2 done"
