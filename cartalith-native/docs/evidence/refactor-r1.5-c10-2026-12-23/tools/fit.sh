#!/bin/bash
# fit.sh <harness exe> <out file> <worlds, comma separated> [NAME=value ...]: runs c10.rs and prints its shares.
E=$1; O=$2; W=$3; shift 3; H=$(cd "$(dirname "$0")" && pwd); cd $H/../../../../crates/cartalith-godot; export RAYON_NUM_THREADS=3
env "$@" C10_WORLDS=$W $E c10::c10 --ignored --nocapture --test-threads 1 > $O 2>&1; python -I $H/shares.py $O
