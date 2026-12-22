. C:/cw/c5c6v/env.sh; P=$N/docs/evidence; X="--ignored --nocapture --test-threads 1"
until grep -q "phase3done\|failed" $V/phase3.log; do sleep 5; done
python -I $V/sw.py module on
cd $N && cargo test --release -j 3 -p cartalith-godot --lib --no-run > $V/build_lib2.log 2>&1; grep -A8 '^error' $V/build_lib2.log | head -40
E=$(grep -o 'target.release.deps.[a-z_]*-[0-9a-f]*.exe' $V/build_lib2.log | tr '\\' '/' | tail -1); cp C:/cw/c6b-$E $V/lib2.exe
python -I $V/sw.py module off
cd $N/crates/cartalith-godot; V_TOWNS=8,246371,24601,4242 $V/lib2.exe v_app_towns $X > $V/towns2.txt 2>&1; echo towns2 $(grep 'test result' $V/towns2.txt)
cp $V/verify_on.rs $N/crates/cartalith-civ/tests/verify_on.rs
cd $N && cargo test --release -j 3 -p cartalith-civ --test verify_on --no-run > $V/build_on2.log 2>&1; rm $N/crates/cartalith-civ/tests/verify_on.rs
grep -A8 '^error' $V/build_on2.log | head -30
E=$(grep -o 'target.release.deps.verify_on-[0-9a-f]*.exe' $V/build_on2.log | tr '\\' '/' | tail -1); cp C:/cw/c6b-$E $V/on2.exe
cd $N/crates/cartalith-civ; $V/on2.exe v_follow --ignored --nocapture > $V/follow.txt 2>&1; echo follow $(grep 'test result' $V/follow.txt)
echo followdone
python -I $V/sw.py nocap on
cd $N && cargo test --release -j 3 -p cartalith-godot --lib --no-run > $V/build_nocap.log 2>&1
E=$(grep -o 'target.release.deps.[a-z_]*-[0-9a-f]*.exe' $V/build_nocap.log | tr '\\' '/' | tail -1); cp C:/cw/c6b-$E $V/lib_nocap.exe
cd $N/crates/cartalith-godot
$V/lib_nocap.exe knowledge --test-threads 3 > $V/nocap_know.txt 2>&1; echo nocap knowledge $(grep 'test result' $V/nocap_know.txt)
$V/lib_nocap.exe fh_r2_baseline $X > $V/nocap_fh.txt 2>&1; echo nocap fh $(grep 'test result' $V/nocap_fh.txt)
$V/lib_nocap.exe g1_baseline $X > $V/nocap_g1.txt 2>&1; echo nocap g1 $(grep 'test result' $V/nocap_g1.txt)
cd $N; cargo test --release -j 3 -p cartalith-engine --features stage-trace --test stage_reference -- --include-ignored --test-threads 1 > $V/nocap_stage.txt 2>&1; echo nocap stage $(grep 'test result' $V/nocap_stage.txt)
cargo test -j 3 -p cartalith-godot --test params_mapping an_old_save -- --test-threads 3 > $V/nocap_params.txt 2>&1; echo nocap params $(grep 'test result' $V/nocap_params.txt)
python -I $V/sw.py nocap off
echo phase4done; date
python -I $V/mut.py 2>&1; date
echo mutdone; git -C C:/cw/c6b status --short --untracked-files=no
python -I tools/par_test.py --workers 1 --threads 3 --heavy-threads 3 --out $V/par > $V/par.txt 2>&1; echo par $(tail -3 $V/par.txt); date
touch crates/*/src/lib.rs
cargo clippy -j 3 --workspace --all-targets --keep-going --message-format=json -- --cap-lints warn > $V/clippy.json 2> $V/clippy.err
python -I $P/refactor-merge-verify-2026-12-21/lint_compare.py C:/Users/Vincent/Cartalith_GDT/cartalith-native/docs/evidence/refactor-r0-2026-12-21/baseline/7_clippy_capped.json $V/clippy.json > $V/lint.txt 2>&1; head -2 $V/lint.txt
echo phase4end; date
