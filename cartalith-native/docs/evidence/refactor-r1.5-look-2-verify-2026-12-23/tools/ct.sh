#!/bin/bash
# ct.sh <build|test> args: quick profile, -j 3, own target dir; waits until fewer than three cargo runs are busy (each run = 2 cargo.exe)
export CARGO_TARGET_DIR=C:/cw/exitc-target; cd /c/cw/exitc/cartalith-native
while [ $(tasklist | grep -c "^cargo.exe") -ge 5 ]; do sleep 10; done
S=$1; shift
cargo $S -j 3 --profile quick --config 'profile.quick.inherits="release"' --config 'profile.quick.lto=false' --config 'profile.quick.codegen-units=16' --config 'profile.quick.incremental=false' "$@"
