#!/bin/bash
# on_tests.sh: every test program of the dry run, the ordinary (not ignored) tests; names of what failed.
cd C:/cw/pile/cartalith-native/crates/cartalith-godot; export RAYON_NUM_THREADS=3; O=C:/cw/pilev_run/on_tests; mkdir -p $O
for e in C:/cw/pilev_run/bin_on/*.exe; do n=$(basename $e .exe); $e --test-threads 3 > $O/$n.txt 2>&1; echo "$n: $(grep -E '^test result' $O/$n.txt | tail -1)"; grep -E "^test .* FAILED" $O/$n.txt; done
