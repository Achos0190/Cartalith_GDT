#!/bin/bash
# usage: rounds.sh <first> <last> <arms...> ; interleaved full 24-notch runs, each after 20 s with no cargo/rustc
F=$1; L=$2; shift 2
for r in $(seq $F $L); do for a in "$@"; do ./quiet.sh; ./run.sh $a r$r >> rounds.txt; done; done
echo ROUNDS-DONE $F-$L $* >> rounds.txt
