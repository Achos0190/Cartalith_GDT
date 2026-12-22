cd C:/cw/fx08/cartalith-native; export CARGO_TARGET_DIR=C:/cw/fx08-target CARGO_BUILD_JOBS=3 RAYON_NUM_THREADS=3 RUST_TEST_THREADS=3
S=C:/cw/s3v_scr; G=$S/gates2; mkdir -p $G; : > $G/done.txt; R=C:/cw/s3v_run/cartalith-native
python -I tools/par_test.py --out $G/par_logs --workers 1 --threads 3 --heavy-threads 3 > $G/par.log 2>&1; echo "par rc $? $(grep -E 'par_test:|PROBLEM' $G/par.log | tr '\n' ' ')" >> $G/done.txt
cargo clippy --workspace --all-targets --keep-going --message-format=json -- --cap-lints warn > $G/clippy.json 2> $G/clippy.err; echo "clippy rc $?" >> $G/done.txt
cargo test --release -p cartalith-godot --lib world_digest::world_digest -- --exact --ignored --nocapture --test-threads 1 > $G/world.log 2>&1; echo "world $(tr -d '\r' < $G/world.log | grep -c '^WDIG|') $(tr -d '\r' < $G/world.log | grep '^WDIG|' | sha256sum)" >> $G/done.txt
SNAP_REPS=1 cargo test --release -p cartalith-godot --lib device_stage_bench -- --ignored --nocapture --test-threads 1 > $G/bench.log 2>&1; echo "bench $(grep DIGEST $G/bench.log)" >> $G/done.txt
rm -rf $S/fr_fix; mkdir -p $S/fr_fix
for p in factionhub declutter; do for f in desktop phone; do python -I tools/run_probe.py $p $f --proj $R/godot-project --out-root $S/fr_fix --scratch $S/gui_app --timeout 900 >> $G/frames.log 2>&1; done; done
python -I tools/frame_gate.py --masks docs/evidence/refactor-r2-0-2026-12-21/lane-d/masks --ref $S/fr_base --run $S/fr_fix --probe factionhub --probe declutter 2>&1 | tail -10 >> $G/done.txt
echo ALLDONE >> $G/done.txt
