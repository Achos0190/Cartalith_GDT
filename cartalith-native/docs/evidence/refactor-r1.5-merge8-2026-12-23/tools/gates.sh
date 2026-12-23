. /c/cw/lcv/env.sh; O=/c/cw/sov/g; mkdir -p $O; echo $$ > /c/cw/sov/chain.pid; cd $N; EV=docs/evidence
say() { echo "$(date +%H:%M:%S) $*" >> $O/gates.txt; }
sum() { grep "^test result" $1 | awk '{p+=$4;f+=$6;i+=$8} END {print p" passed, "f" failed, "i" ignored in "NR" binaries"}'; grep -h "FAILED$" $1 | sort -u | head; }
Q='--config profile.lc32.inherits="release" --config profile.lc32.lto=false --config profile.lc32.codegen-units=16 --profile lc32'
say "HEAD $(git rev-parse --short HEAD), uncommitted under crates: $(git status --short crates | grep -vc '^??')"
python -I tools/par_test.py --workers 1 --threads 3 --heavy-threads 3 --out $O/par > $O/par.txt 2>&1; say "suite: $(tail -1 $O/par.txt)"
cargo test -j 3 -p cartalith-godot --test switch_dump -- --ignored --nocapture --test-threads 1 > $O/switch.txt 2>&1
for t in A:app_defaults E:engine_defaults N:not_offered K:params_table_get; do grep -o "DUMP${t%%:*}|.*" $O/switch.txt | sed "s/^DUMP${t%%:*}|//" | tr -d '\r' > $O/dump_${t##*:}.txt; say "GT-switch ${t##*:} against R0: $(diff <(tr -d '\r' < $EV/refactor-r0-2026-12-21/baseline/6_dump_${t##*:}.txt) $O/dump_${t##*:}.txt | grep '^[<>]' | tr '\n' ' ' | cut -c1-900)"; done
sed 's/seamon/merge8/' $EV/refactor-r1.5-seam-on-2026-12-23/tools/app_save.sh > $O/app_save.sh; bash $O/app_save.sh $N $O/save > $O/save.txt 2>&1; say "GT-save, both routes: $(tr '\n' ' ' < $O/save.txt | cut -c1-900)"
cargo test -j 3 -p cartalith-engine --features stage-trace --test stage_graph > $O/graph.txt 2>&1; say "stage graph with trace: $(sum $O/graph.txt)"
cargo test -j 3 $Q -p cartalith-engine --features stage-trace --test stage_reference -- --include-ignored > $O/refs.txt 2>&1; say "stage references, both orders: $(sum $O/refs.txt)"
cargo test -j 3 $Q -p cartalith-godot --lib baseline -- --ignored --test-threads 1 > $O/base.txt 2>&1; say "GT-base: $(sum $O/base.txt)"
cargo clippy -j 3 --workspace --all-targets --message-format short -- --cap-lints warn > $O/clippy.txt 2>&1; say "clippy exit $?, $(tr -d '\r' < $O/clippy.txt | grep -c ': warning: ') warnings, $(grep -c 'error' $O/clippy.txt) lines with error"
say done
