# gates.sh <label>: the gates that run from the kept release program, then those cargo builds. The tree must be the final merged one, clean.
. C:/cw/c6b_smv/env.sh; L=$1; O=$V/$L; cd $N/crates/cartalith-godot; R0=$EV/refactor-r0-2026-12-21; B=$EV/refactor-r2-0-2026-12-21/lane-b
say() { echo "$(date +%H:%M) $*"; }
say "HEAD $(git log --oneline -1) dirty $(git status --short --untracked-files=no | wc -l)"
SNAP_REPS=1 $O/lib.exe device_stage_bench $X > $O/bench.txt 2>&1; say "GT-bench $(grep -aoE 'terrain=[0-9a-f]{16} civ=[0-9a-f]{16}[^|]*' $O/bench.txt | sort -u)"
$O/lib.exe world_digest::world_digest --exact $X > $O/gtworld.log 2>&1; tr -d '\r' < $O/gtworld.log | grep -o 'WDIG|.*' > $O/gtworld.txt; say "GT-world $(grep -a 'test result' $O/gtworld.log) lines $(wc -l < $O/gtworld.txt)"
TILE_REPS=1 TILE_DIGESTS=$O/lod.txt $O/lib.exe lod_tile_bench $X > $O/lod.log 2>&1; say "GT-lod $(grep -aoh 'digest-of-digests [0-9a-f]*' $O/lod.log | sort -u)"
$O/lib.exe export_digest $X > $O/export.log 2>&1; say "GT-export $(grep -a 'test result' $O/export.log) lines $(grep -ac 'EXPORT ' $O/export.log); differ from lane B's record: $(diff <(grep -aoh 'EXPORT .*' $O/export.log | tr -d '\r') <(grep -oh 'EXPORT .*' $B/export_digest_run1.txt | tr -d '\r') | grep -c '^[<>]')"
$O/lib.exe info_tile_digest $X > $O/info.log 2>&1; say "GT-info $(grep -a 'test result' $O/info.log) differ from lane B's: $(diff <(grep -aoh 'INFO .*' $O/info.log | tr -d '\r') <(grep -oh 'INFO .*' $B/info_tile_digest_run1.txt | tr -d '\r') | grep -c '^[<>]')"
for t in fh_r2_baseline g1_baseline knowledge; do $O/lib.exe $t --include-ignored --nocapture --test-threads 1 > $O/ign_$t.txt 2>&1; say "ignored baselines $t: $(grep -a 'test result' $O/ign_$t.txt)"; grep -a "FAILED\|panicked" $O/ign_$t.txt | head -4; done
