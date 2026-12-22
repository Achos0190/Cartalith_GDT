cd C:/cw/nq5/cartalith-native; export CARGO_TARGET_DIR=C:/cw/nq5-target CARGO_BUILD_JOBS=3; G=C:/cw/nq5-run
python -I tools/par_test.py --out $G/par_logs --workers 3 > $G/par.log 2>&1; echo "par rc $?"; tail -2 $G/par.log
cargo test --workspace --no-fail-fast -- --list > $G/names.txt 2>&1
python -I docs/evidence/refactor-r2-0-2026-12-21/lane-c/tools/namediff.py docs/evidence/refactor-r0-2026-12-21/baseline/1b_test_names_by_binary.tsv $G/names.txt > $G/namediff.txt; head -1 $G/namediff.txt
cargo test -p cartalith-godot --test resave_gate -- --nocapture > $G/save_io.log 2>&1; echo "save io rc $?"; grep "test result" $G/save_io.log
cargo test -p cartalith-engine --test layering 2>&1 | grep "test result"
cargo clippy -p cartalith-io -p cartalith-assets --all-targets --message-format=json -- --cap-lints warn > $G/clippy_new.json 2> $G/clippy.err; echo "clippy rc $?"
echo ALLDONE
