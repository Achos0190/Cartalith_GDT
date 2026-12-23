#!/bin/bash
# The gates of OG-11d, one after the other. gates.sh <cartalith-native> <scratch> <root of run_og11d.sh> <older dll>
set -u; N=$1; O=$2; R=$3; OLD=$4; mkdir -p $O; cd $N; EV=docs/evidence; : "${CARGO_TARGET_DIR:?}"
say() { echo "$(date +%H:%M) $*" | tee -a $O/gates.txt; }
sum() { grep "^test result" $1 | awk '{p+=$4;f+=$6;i+=$8} END {print p" passed, "f" failed, "i" ignored in "NR" binaries"}'; grep -h "FAILED$" $1 | sort -u | head; }
bash $EV/refactor-r1.5-seam-on-2026-12-23/tools/app_save.sh $N $O/save > $O/save.txt 2>&1; say "GT-save, both routes: $(tr '\n' ' ' < $O/save.txt | cut -c1-900)"
cp $CARGO_TARGET_DIR/debug/cartalith_godot.dll $O/this.dll; cp godot-project/_func_shape* $R/godot-project/
export APPDATA=$R/appdata LOCALAPPDATA=$R/appdata CARTALITH_CONFIG_PATH=$R/appdata/config.toml
for d in old:$OLD this:$O/this.dll; do cp ${d#*:} $R/target/debug/cartalith_godot.dll
  C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path $R/godot-project _func_shape_probe.tscn -- --out $O/func_${d%%:*}.tsv --world $N/crates/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl > $O/func_${d%%:*}.log 2>&1; done
say "GT-func: $(wc -l < $O/func_this.tsv) shapes, against the older build: $(diff <(sort $O/func_old.tsv) <(sort $O/func_this.tsv) | grep -c '^[<>]') differ"
sh $EV/refactor-r1.5-og11d-2026-12-23/tools/run_og11d.sh $R $OLD $O/this.dll $O/probe; say "og11d_probe: $(grep -h '^og11d' $O/probe/*.log | tr '\n' ' ') $(grep -hc '  OK' $O/probe/check.log) checks"
say "GT-has: $(sh tools/has_func_join.sh | tail -1)"
cargo test -j 3 -p cartalith-civ -p cartalith-engine --no-fail-fast > $O/civ.txt 2>&1; say "civ, engine (layering in it): $(sum $O/civ.txt)"
cargo test -j 3 -p cartalith-godot --no-fail-fast > $O/godot.txt 2>&1; say "cartalith-godot: $(sum $O/godot.txt)"
cargo clippy -j 3 -p cartalith-civ -p cartalith-godot -p cartalith-engine --all-targets --message-format short -- --cap-lints warn > $O/clippy.txt 2>&1; say "clippy exit $?, $(tr -d '\r' < $O/clippy.txt | grep -c ': warning: ') warnings"
say done
