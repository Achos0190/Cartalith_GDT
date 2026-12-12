#!/bin/bash
# usage: rounds.sh <first> <last> <arms...> ; interleaved rounds; each run waits for 0 cargo/rustc for 20 s
F=$1; L=$2; shift 2
for r in $(seq $F $L); do for a in "$@"; do
  q=0; while [ $q -lt 4 ]; do if [ $(tasklist | grep -ci 'cargo\|rustc') -eq 0 ]; then q=$((q+1)); else q=0; fi; sleep 5; done
  ./run.sh $a r$r >> rounds.txt
done; done
echo ROUNDS-DONE $F-$L $* >> rounds.txt
