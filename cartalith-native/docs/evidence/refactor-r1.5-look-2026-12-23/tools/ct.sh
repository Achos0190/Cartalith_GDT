#!/bin/bash
# ct.sh <build|test> args... : quick profile (release without LTO), -j 3, waits while three cargo runs are busy
export CARGO_TARGET_DIR=C:/cw/exitc-target; cd /c/cw/exitc/cartalith-native
while [ $(tasklist | grep -c "^cargo.exe") -ge 5 ]; do sleep 5; done
S=$1; shift
cargo $S -j 3 --profile quick --config 'profile.quick.inherits="release"' --config 'profile.quick.lto=false' --config 'profile.quick.codegen-units=16' --config 'profile.quick.incremental=false' "$@"
