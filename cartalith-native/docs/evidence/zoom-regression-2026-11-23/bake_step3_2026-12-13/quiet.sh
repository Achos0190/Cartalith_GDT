#!/bin/bash
# waits until no cargo/rustc process has been seen for 20 s
q=0; while [ $q -lt 4 ]; do if [ $(tasklist | grep -ci 'cargo\|rustc') -eq 0 ]; then q=$((q+1)); else q=0; fi; sleep 5; done
