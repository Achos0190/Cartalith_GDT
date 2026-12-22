cd C:/cw/fx08/cartalith-native; export CARGO_TARGET_DIR=C:/cw/fx08-target
cargo test "$@" > C:/cw/fx08_test.log 2>&1
grep -E "^error|panicked at|test result|FAILED|^failures" -A4 C:/cw/fx08_test.log | grep -v "0 passed; 0 failed; 0 ignored" | head -70
