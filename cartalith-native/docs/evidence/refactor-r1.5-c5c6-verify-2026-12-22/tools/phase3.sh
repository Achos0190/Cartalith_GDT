. C:/cw/c5c6v/env.sh; P=$N/docs/evidence
until grep -q "phase2done\|failed" $V/phase2.log; do sleep 5; done
python -I $V/sw.py module on
cd $N && cargo test --release -j 3 -p cartalith-godot --lib --no-run > $V/build_lib.log 2>&1 || { python -I $V/sw.py module off; echo build_lib failed; grep -A8 '^error' $V/build_lib.log | head -40; exit 1; }
E=$(grep -o 'target.release.deps.[a-z_]*-[0-9a-f]*.exe' $V/build_lib.log | tr '\\' '/' | tail -1); cp C:/cw/c6b-$E $V/lib.exe
python -I $V/sw.py module off
cd $N/crates/cartalith-godot; X="--ignored --nocapture --test-threads 1"
$V/lib.exe v_app_towns $X > $V/towns.txt 2>&1; echo towns $(grep 'test result' $V/towns.txt)
$V/lib.exe device_stage_bench $X > $V/bench.txt 2>&1; echo bench $(grep -o 'DIGEST.*' $V/bench.txt | sort -u)
$V/lib.exe world_digest::world_digest --exact $X > $V/world.txt 2>&1; grep -o 'WDIG|.*' $V/world.txt | tr -d '\r' > $V/world_lines.txt
echo world $(wc -l < $V/world_lines.txt) moved: $(diff <(tr -d '\r' < $P/refactor-r1.5-c2-prep-2026-12-22/world_lines.txt) $V/world_lines.txt | grep '^>' | sed -E 's/^> //; s/\|[^|]*$//' | tr '\n' ' ')
TILE_REPS=1 $V/lib.exe lod_tile_bench $X > $V/lod.txt 2>&1; echo lod $(grep -iE 'digest-of-digests' $V/lod.txt | tail -1)
date; $V/lib.exe fh_r2_baseline $X > $V/fh.txt 2>&1; echo fh $(grep 'test result' $V/fh.txt); date
$V/lib.exe g1_baseline $X > $V/g1.txt 2>&1; echo g1 $(grep 'test result' $V/g1.txt); date
echo phase3done
