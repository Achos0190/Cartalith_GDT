cd /c/cw/t8/cartalith-native; export CARGO_TARGET_DIR=C:/cw/t8-target CARGO_BUILD_JOBS=3
cargo clippy --workspace --all-targets --keep-going --message-format=json -- --cap-lints warn > /c/cw/m7/clip.json 2> /c/cw/m7/clip.err; tail -2 /c/cw/m7/clip.err; echo CLIPDONE
