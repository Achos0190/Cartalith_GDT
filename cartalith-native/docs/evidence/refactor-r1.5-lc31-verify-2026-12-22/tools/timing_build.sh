#!/bin/bash
# Prepares OG-7's timing of C-2 with LC-31 against today (the timing itself is not run here). Usage: timing_build.sh <workspace> <exe out dir> [profile args]
#
# What it builds, from one tree (this branch, switch off), the same way, one binary each:
#   old.exe  the lib test of `cartalith-godot`, as the tree is: `causal_tail` off (today), with the one bench line that turns the ice off by SNAP_NOICE=1
#            (`quiet_time.py` times the ice-off world with it; the line is the one of `refactor-r1.5-c2-verify-2026-12-22/tools/gates.sh`).
#   new.exe  the same, with `p.causal_tail = true;` in `params::defaults()` (what the C-2 `switch_on.patch` does, without the test pins that
#            only matter when tests run): the bench builds its world from `params::defaults()`, so this is the world of the app with the switch on.
#   r0.exe   R0's own, already in C:/cw/c2v from C-2's verification; it is not rebuilt.
# The same flags build all three; the timing wants `--release` (fat LTO, about 12 minutes each). For the digests alone, the quick profile of
# `gates_v.sh` gives the same digests. Sources are restored byte for byte after each build; the tree is checked with `git status`.
set -e
W=$1; OUT=$2; shift 2; ARGS=${@:---release}
cd $W
B=crates/cartalith-godot/src/device_stage_bench.rs; P=crates/cartalith-godot/src/params.rs
cp $B /tmp/bench.orig; cp $P /tmp/params.orig
trap 'cp /tmp/bench.orig $B; cp /tmp/params.orig $P' EXIT   # restored even when a build fails
build() {  # $1 = exe name
  cargo test -j 3 $ARGS -p cartalith-godot --lib --no-run 2>&1 | tee /tmp/timing_build_$1.log | tail -3
  exe=$(grep -o '(.*cartalith_godot-[0-9a-f]*\.exe)' /tmp/timing_build_$1.log | tr -d '()' | tr '\\' '/' | tail -1)
  cp "$exe" $OUT/$1.exe
}
python -I - <<E
p='$B'; b=open(p,'rb').read(); a=b'    if env_usize("SNAP_VILLAGES", 1) == 0 {'; assert b.count(a)==1
open(p,'wb').write(b.replace(a, b'    if env_usize("SNAP_NOICE", 0) == 1 { p.passes.glacial = false; }\n'+a))
E
build old
python -I - <<E
p='$P'; b=open(p,'rb').read(); a=b'    p.passes.glacial_ela = true;'; assert b.count(a)==1
open(p,'wb').write(b.replace(a, a+b'\n    p.causal_tail = true;'))
E
build new
cp /tmp/bench.orig $B; cp /tmp/params.orig $P
git status --short crates | head
echo "then, on a quiet machine: python -I docs/evidence/refactor-r1.5-c2-verify-2026-12-22/tools/quiet_time.py   (binaries in C:/cw/c2v)"
