#!/bin/bash
# Prepares OG-7's timing of SW-1 (all three switches on) against today. Builds only; the timing is `quiet_time.py`, on a quiet machine.
# Usage: timing_build.sh <workspace> <exe out dir>      (two release builds, about 12 minutes each on a free PC)
#
#   old.exe  the lib test of `cartalith-godot` with the three switches turned off in `params::defaults()`: today's worlds, today's digests
#   new.exe  the tree as it is
#   r0.exe   R0's own, already in the out dir; not rebuilt
# Both carry the one bench line that turns the ice off by SNAP_NOICE=1 (`quiet_time.py` times that world too). An old.exe and new.exe already there are
# those of C-2 alone; they are kept as old_c2.exe and new_c2.exe. Sources are restored byte for byte, also when a build fails.
set -e
W=$1; OUT=$2; cd $W; T=$(mktemp -d)
B=crates/cartalith-godot/src/device_stage_bench.rs; P=crates/cartalith-godot/src/params.rs
cp $B $T/bench; cp $P $T/params; trap 'cp $T/bench $B; cp $T/params $P' EXIT
for n in old new; do [ -e $OUT/${n}_c2.exe ] || mv $OUT/$n.exe $OUT/${n}_c2.exe; done
build() {
  cargo test -j 3 --release -p cartalith-godot --lib --no-run > $T/$1.log 2>&1 || { grep -A8 '^error' $T/$1.log | head -40; exit 1; }
  cp "$(grep -o '(.*cartalith_godot-[0-9a-f]*\.exe)' $T/$1.log | tr -d '()' | tr '\\' '/' | tail -1)" $OUT/$1.exe; echo "$1.exe built"
}
python -I - "$B" "$P" <<'P'
import sys
def put(p, pairs):
    b = open(p, 'rb').read()
    for a, c in pairs:
        assert b.count(a) == 1, a; b = b.replace(a, c)
    open(p, 'wb').write(b)
put(sys.argv[1], [(b'    if env_usize("SNAP_VILLAGES", 1) == 0 {', b'    if env_usize("SNAP_NOICE", 0) == 1 { p.passes.glacial = false; }\n    if env_usize("SNAP_VILLAGES", 1) == 0 {')])
put(sys.argv[2], [(b'    p.causal_tail = true;', b'    p.causal_tail = false;'), (b'    p.crater.own_age = true;', b'    p.crater.own_age = false;'), (b'    p.volc.age_weathering = true;', b'    p.volc.age_weathering = false;')])
P
build old
cp $T/params $P
build new
