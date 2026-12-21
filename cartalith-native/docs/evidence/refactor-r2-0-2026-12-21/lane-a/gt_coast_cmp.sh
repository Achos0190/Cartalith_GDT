#!/bin/sh
# GT-coast: the 90 (world, seed, arm, land share, height digest) tuples of a coast_detail log, sorted, against R0's run 1.
# Usage: sh coast_cmp.sh <r0 log> <run log>. Prints the count and DIFF/IDENTICAL.
x() { grep -oE "COAST [a-z0-9]+ s[0-9]+ [a-z0-9]+: land [0-9.]+, height digest 0x[0-9a-f]+" "$1" | sort; }
x "$1" > /tmp/coast_a.txt; x "$2" > /tmp/coast_b.txt
echo "r0 $(wc -l < /tmp/coast_a.txt) run $(wc -l < /tmp/coast_b.txt)"
diff /tmp/coast_a.txt /tmp/coast_b.txt > /dev/null && echo IDENTICAL || { echo DIFF; diff /tmp/coast_a.txt /tmp/coast_b.txt | head; }
