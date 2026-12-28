R=/c/cw/emb_run; cd /c/cw/emb/cartalith-native; export CARGO_TARGET_DIR=C:/cw/emb-target RAYON_NUM_THREADS=3
Q="--config profile.quick.inherits=\"release\" --config profile.quick.lto=false --config profile.quick.codegen-units=16 --profile quick"
cargo test -q --no-fail-fast -j 3 $Q -p cartalith-godot -p cartalith-engine > $R/tg2.log 2>&1
echo "tests: $(grep -E '^test result' $R/tg2.log | awk '{p+=$4; f+=$6; i+=$8} END {print p" passed, "f" failed, "i" ignored in "NR" binaries"}')"; grep -E -- "--- FAILED|^error" $R/tg2.log | head
X=$(cargo test --no-run -j 3 $Q -p cartalith-godot --lib 2>&1 | grep -o "[a-zA-Z]:.*exe\|C:.*\.exe" | tail -1); echo "exe $X"
cd crates/cartalith-godot; for g in lod_tile_bench export_digest info_tile_digest; do TILE_REPS=1 "$X" $g --ignored --nocapture --test-threads 1 > $R/g2_$g.txt 2>&1; echo "$g: $(grep -o 'digest-of-digests.*' $R/g2_$g.txt | sort -u | tr -d '\r')"; done; cd ../..
grep -rln "digest-of-digests" $R/g2_*.txt | wc -l
SNAP_REPS=1 cargo test -j 3 $Q -p cartalith-godot device_stage_bench -- --ignored --nocapture --test-threads 1 > $R/snap.txt 2>&1; grep -o "terrain=.*" $R/snap.txt | sort -u | cut -c1-200
SNAP_WORLD=1 SNAP_REPS=1 cargo test -j 3 $Q -p cartalith-godot device_stage_bench -- --ignored --nocapture --test-threads 1 > $R/snapw.txt 2>&1; grep -o "terrain=.*" $R/snapw.txt | sort -u | cut -c1-200
python -I $R/mut2.py C:/cw/emb/cartalith-native
cargo clippy -j 3 $Q -p cartalith-godot -p cartalith-engine --all-targets > $R/clip2.log 2>&1; echo "clippy: $(tail -2 $R/clip2.log | cut -c1-200)"; grep -A3 "^warning\|^error" $R/clip2.log | grep -- "-->" | grep -E "render.rs|lod_bridge|tile_shade_exag|project_bridge|satellite_relief|export_raster|cel_toon|layer_stack|layering" | head -40
