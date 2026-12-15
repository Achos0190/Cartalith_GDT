#!/bin/bash
# usage: scan.sh tag "ENV=.. ENV=.."
tag=$1; shift
mkdir -p t_$tag
env "$@" MRB_ARMS=c0 MRB_WORLDS=region800 MRB_SEEDS=1,2,3,4,123456 MRB_FIELDS=C:/cw/arc_out/t_$tag /c/cw/arc_bin/tune.exe measure_multi_ridge_belts --ignored --nocapture > t_$tag.log 2>&1
