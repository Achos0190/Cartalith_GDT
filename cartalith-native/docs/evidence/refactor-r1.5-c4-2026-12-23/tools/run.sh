#!/bin/bash
# run.sh <harness exe> <out file> <worlds> [NAME=value ...]: runs c4.rs, keeps its lines.
E=$1; O=$2; W=$3; shift 3; cd "$(dirname "$0")/../../../../crates/cartalith-godot"; export RAYON_NUM_THREADS=3
env "$@" C10_WORLDS=$W $E c4::c4 --ignored --nocapture --test-threads 1 > $O.log 2>&1; grep -o 'T|.*' $O.log > $O; grep -E 'panicked|test result' $O.log
