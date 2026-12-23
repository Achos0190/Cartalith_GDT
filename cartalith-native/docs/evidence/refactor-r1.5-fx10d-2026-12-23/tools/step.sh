# step.sh <label>: with the tree at one commit's state, builds the quick lib test and runs the records and pins that could move.
F=C:/cw/t8-target/fx10d; L=$1; Q=1 bash $F/build.sh $L || exit 1
bash $F/run.sh $L bench gtworld tiles base
cd C:/cw/t8/cartalith-native; export CARGO_TARGET_DIR=C:/cw/t8-target; . $F/wait.sh
cargo test --config 'profile.quick.inherits="release"' --config profile.quick.lto=false --config profile.quick.codegen-units=16 --profile quick -j 3 -p cartalith-godot --test params_mapping -- --nocapture > $F/$L/pm.log 2>&1; grep -a "^test result\|FAILED\|digest 0x\|left:\|right:" $F/$L/pm.log | sort -u
