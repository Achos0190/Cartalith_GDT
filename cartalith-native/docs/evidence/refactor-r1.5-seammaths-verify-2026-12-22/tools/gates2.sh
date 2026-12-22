# gates2.sh <label>: the gates cargo runs.
. C:/cw/c6b_smv/env.sh; L=$1; O=$V/$L; cd $N; say() { echo "$(date +%H:%M) $*"; }
say "HEAD $(git log --oneline -1) dirty $(git status --short --untracked-files=no | wc -l)"
cargo test --release -j 3 -p cartalith-engine --features stage-trace --test stage_reference -- --include-ignored --test-threads 1 > $O/stage.txt 2>&1; say "stage_reference with trace $(grep 'test result' $O/stage.txt)"; grep -a "FAILED\|panicked" $O/stage.txt | head -5
python -I tools/par_test.py --workers 1 --threads 3 --heavy-threads 3 --out $O/par > $O/par.txt 2>&1; say "GT-par $(tail -3 $O/par.txt)"
cargo test -j 3 -p cartalith-godot --test resave_gate -- --nocapture --test-threads 3 > $O/save.txt 2>&1; say "GT-save io $(grep 'test result' $O/save.txt)"
cargo test -j 3 -p cartalith-engine --test layering > $O/layer.txt 2>&1; say "GT-layer $(grep 'test result' $O/layer.txt)"
touch crates/*/src/lib.rs
cargo clippy -j 3 --workspace --all-targets --keep-going --message-format=json -- --cap-lints warn > $O/clippy.json 2> $O/clippy.err
python -I $EV/refactor-merge-verify-2026-12-21/lint_compare.py C:/cw/c5c6v/clippy.json $O/clippy.json > $O/lint_base.txt 2>&1; say "clippy against the base: $(head -4 $O/lint_base.txt | tr '\n' ' ')"
python -I $EV/refactor-merge-verify-2026-12-21/lint_compare.py C:/Users/Vincent/Cartalith_GDT/cartalith-native/docs/evidence/refactor-r0-2026-12-21/baseline/7_clippy_capped.json $O/clippy.json > $O/lint_r0.txt 2>&1; say "clippy against R0: $(head -3 $O/lint_r0.txt | tr '\n' ' ')"
say gates2done
