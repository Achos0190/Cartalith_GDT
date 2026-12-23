#!/bin/bash
# classes.sh <pic dir> <arm> <tags...>: the study's class table on whole-map pictures
D=$1; A=$2; shift 2; mkdir -p /c/cw/look_run/cls; for t in "$@"; do cp $D/${t}_x1_$A.png /c/cw/look_run/cls/${t}_whole_$A.png; done
WL_GRIDS=C:/cw/look_run/grids python -I C:/cw/exitc/cartalith-native/docs/evidence/world-look-study-2026-12-23/tools/own_classes.py C:/cw/look_run/cls $A C:/cw/look_run/cls/$A.json "$@"
