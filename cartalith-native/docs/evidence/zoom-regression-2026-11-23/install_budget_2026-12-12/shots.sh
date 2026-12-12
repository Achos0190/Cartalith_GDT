#!/bin/bash
# usage: shots.sh <arm> <label> [probe args] ; --shots run, waits for 0 cargo/rustc 20 s first
A=$1; L=$2; shift 2
q=0; while [ $q -lt 4 ]; do if [ $(tasklist | grep -ci 'cargo\|rustc') -eq 0 ]; then q=$((q+1)); else q=0; fi; sleep 5; done
./run.sh $A $L --shots "$@" >> shots.txt
grep -E "shot |mid " s_$A/out/$L.log >> shots.txt
