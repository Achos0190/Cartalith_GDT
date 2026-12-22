#!/bin/sh
# gates.sh <label>: build once from C:/cw/maths, keep private copies of the two test programs, run the digests.
# The copies matter: the target dir is shared, and another lane's build may replace the program at any moment.
set -u
O=C:/cw/mathsx/$1; mkdir -p $O; cd C:/cw/maths/cartalith-native || exit 1
export CARGO_TARGET_DIR=C:/cw/merge-target CARGO_INCREMENTAL=0 RUSTC_WORKSPACE_WRAPPER=C:/cw/mathsx/wrap/mathswrap.exe
export CARGO_INCREMENTAL=0
s=$(date +%s)
if [ -z "${NOBUILD:-}" ]; then
 cargo test -j 3 ${REL-} -p cartalith-godot --lib --test coast_detail --no-run > $O/build.log 2>&1 || { echo "$1 BUILD FAILED"; grep -E "^error" -A8 $O/build.log | head -60; exit 1; }
 for p in $(grep -a "Executable" $O/build.log | sed 's/.*(\(.*\)).*/\1/;s/\\/\//g'); do case $p in *coast_detail*) cp $p $O/coast.exe;; *cartalith_godot*) cp $p $O/lib.exe;; esac; done
 echo "$1 build $(( $(date +%s) - s ))s; compiled: $(grep -ac 'Compiling cartalith' $O/build.log), of them not from my tree: $(grep -a 'Compiling cartalith' $O/build.log | grep -vc 'cw.maths')"
fi
cd crates/cartalith-godot
[ -z "${ONLY:-}" ] && ONLY="world bench coast"
for g in $ONLY; do
 s=$(date +%s)
 case $g in
 world) $O/lib.exe world_digest::world_digest --exact --ignored --nocapture --test-threads 1 > $O/world.log 2>&1; r=$?; tr -d '\r' < $O/world.log | grep '^WDIG|' > $O/world.txt; echo "lines $(wc -l < $O/world.txt) md5 $(md5sum < $O/world.txt)";;
 bench) SNAP_REPS=${REPS:-5} $O/lib.exe device_stage_bench --ignored --nocapture --test-threads 1 > $O/bench.log 2>&1; r=$?; grep -aE "terrain=[0-9a-f]{16}" $O/bench.log | sort -u;;
 coast) COAST_ARMS="b1;c9" COAST_WORLDS="region800,region3200,world40k" $O/coast.exe --ignored --nocapture --test-threads 1 > $O/coast.log 2>&1; r=$?;;
 many) $O/lib.exe fx10bc_worlds --ignored --nocapture --test-threads 1 > $O/many.log 2>&1; r=$?; tr -d '\r' < $O/many.log | grep -oE '(TUNE|SEA|WAY|TOWN)\|.*' > $O/many.txt; wc -l < $O/many.txt;;
 lay) $O/lib.exe town_layout_lines --ignored --nocapture --test-threads 1 > $O/lay.log 2>&1; r=$?; tr -d '\r' < $O/lay.log | grep -o 'LAY|.*' > $O/lay.txt; echo "towns $(wc -l < $O/lay.txt) md5 $(md5sum < $O/lay.txt)";;
 esac
 echo "$1 $g exit=$r $(( $(date +%s) - s ))s"
done
echo DONE
