# run.sh <label> <what>...: runs measurements from a kept program. worlds, towns, gates.
F=C:/cw/t8-target/fx10d; L=$1; shift; O=$F/$L; mkdir -p $O/dump; cd C:/cw/t8/cartalith-native/crates/cartalith-godot; X="--ignored --nocapture --test-threads 1"
R=$(cd ../../docs/evidence/refactor-r1.5-sw1-2026-12-23/merge; pwd -W)
for g in "$@"; do case $g in
 worlds) FX_DUMP=$O/dump $O/lib.exe fx::fx_worlds $X > $O/worlds.log 2>&1; tr -d '\r' < $O/worlds.log | grep -ao 'SMV|.*' > $O/worlds.txt; echo "$L worlds $(grep -a 'test result' $O/worlds.log) lines $(wc -l < $O/worlds.txt)";;
 towns) $O/lib.exe fx_town_lines $X > $O/towns.log 2>&1; tr -d '\r' < $O/towns.log | grep -ao 'LAY.*' > $O/towns.txt; echo "$L towns $(grep -a 'test result' $O/towns.log) lines $(wc -l < $O/towns.txt)";;
 bench) SNAP_REPS=1 $O/lib.exe device_stage_bench $X > $O/bench.txt 2>&1; echo "$L GT-bench CPU $(grep -aoE 'terrain=[0-9a-f]{16} civ=[0-9a-f]{16}[^|]*' $O/bench.txt | sort -u)"
        SNAP_WORLD=1 SNAP_REPS=1 $O/lib.exe device_stage_bench $X > $O/benchw.txt 2>&1; echo "$L GT-bench planet $(grep -aoE 'terrain=[0-9a-f]{16} civ=[0-9a-f]{16}[^|]*' $O/benchw.txt | sort -u)";;
 gtworld) $O/lib.exe world_digest::world_digest --exact $X > $O/gtworld.log 2>&1; tr -d '\r' < $O/gtworld.log | grep -ao 'WDIG|.*' > $O/gtworld.txt; echo "$L GT-world $(grep -a 'test result' $O/gtworld.log) lines $(wc -l < $O/gtworld.txt) differ from the record: $(diff $O/gtworld.txt $R/world_lines.txt | grep -c '^<')";;
 tiles) TILE_REPS=1 TILE_DIGESTS=$O/lod.txt $O/lib.exe lod_tile_bench $X > $O/lod.log 2>&1; echo "$L GT-lod $(grep -aoh 'digest-of-digests [0-9a-f]*' $O/lod.log | sort -u)"
        $O/lib.exe export_digest $X > $O/export.log 2>&1; echo "$L GT-export $(grep -a 'EXPORT ' $O/export.log | tail -1)"
        $O/lib.exe info_tile_digest $X > $O/info.log 2>&1; echo "$L GT-info $(grep -a 'INFO ' $O/info.log | tail -1)";;
 base) for t in fh_r2_baseline g1_baseline knowledge; do $O/lib.exe $t --include-ignored --nocapture --test-threads 1 > $O/ign_$t.txt 2>&1; echo "$L $t $(grep -a 'test result' $O/ign_$t.txt)"; grep -a "FAILED" $O/ign_$t.txt | head -8; done;;
 esac; date +%H:%M; done
