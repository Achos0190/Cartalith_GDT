#!/bin/sh
# GT-switch (REFACTOR_PLAN.md §2): the four dump hashes of a `switch_dump` log, in the order of
# refactor-r0-2026-12-21/baseline/6_dump_sha256.txt (A app defaults, E engine defaults, N not-offered, K table).
# Usage: sh gt_switch_hashes.sh <log>. `grep -o` because libtest prints the first dump line after `test switch_dump ... `.
for t in A E N K; do
  printf '%s ' "$t"; grep -o "DUMP$t|.*" "$1" | sed "s/^DUMP$t|//" | tr -d '\r' | sha256sum | cut -d' ' -f1
done
