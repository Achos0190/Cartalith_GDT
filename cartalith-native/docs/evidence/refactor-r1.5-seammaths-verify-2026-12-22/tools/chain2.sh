. C:/cw/c6b_smv/env.sh; cd $V; until grep -q chaindone chain.log; do sleep 5; done
cd $W; echo "HEAD $(git log --oneline -1) dirty $(git status --short --untracked-files=no | wc -l)"
bash $V/gates2.sh merged
cd $N; python -I $V/slip.py; date +%H:%M
python -I $V/mut.py; date +%H:%M
# the old save: this build's own library, headless
cargo build -j 3 -p cartalith-godot > $V/dll.log 2>&1; ls -la C:/cw/c6b-target/debug/cartalith_godot.dll
# js_pow on the arguments the program really passes
rm -f $V/pow_args.txt; python -I $V/capture.py on; python -I $V/arms.py on; python -I $V/hook.py on
cargo test --release -j 3 -p cartalith-godot --lib --no-run > $V/cap_build.log 2>&1; grep -A8 '^error' $V/cap_build.log | head -20
p=$(grep -a Executable $V/cap_build.log | sed 's/.*(\(.*\)).*/\1/;s/\\/\//g'); cp C:/cw/c6b-target/release/${p##*release/} $V/cap.exe
python -I $V/hook.py off; python -I $V/capture.py off; python -I $V/arms.py off
cd $N/crates/cartalith-godot; SMV_WORLDS=r800,r3200,planet-a,slow-spin $V/cap.exe smv_worlds $X > $V/cap_worlds.log 2>&1; grep -a "test result" $V/cap_worlds.log
$V/cap.exe --test-threads 3 timeline trade landmark manpower wildlife belief military knowledge border > $V/cap_unit.log 2>&1; grep -a "test result" $V/cap_unit.log
wc -l $V/pow_args.txt; node --no-use-std-math-pow $V/pow_replay.js $V/pow_args.txt > $V/pow_v8.txt; node $V/pow_replay.js $V/pow_args.txt > $V/pow_node.txt; tail -1 $V/pow_v8.txt $V/pow_node.txt
mkdir -p $V/arms; for off in none water copper ocean cost village water,copper,ocean,cost,village copper,ocean,cost,village water,ocean,cost,village water,copper,cost,village; do SMV_OFF=$off SMV_WORLDS=planet-a,planet-c $V/cap.exe smv_worlds $X 2>/dev/null | tr -d '\r' | grep -o 'SMV|.*' > $V/arms/$off.txt; echo "arm $off $(wc -l < $V/arms/$off.txt)"; done
for off in none water,copper,ocean,cost,village; do SMV_OFF=$off SMV_PLANETS=11,222,3333,4444,5555,6789,78901,890123 $V/cap.exe smv_worlds $X 2>/dev/null | tr -d '\r' | grep -o 'SMV|.*' > $V/arms/more_$off.txt; done
$V/cap.exe smv_belief $X 2>/dev/null | tr -d '\r' | grep -o 'BEL|.*' > $V/belief.txt; wc -l $V/belief.txt
cd $W; git status --short --untracked-files=no; echo chain2done; date +%H:%M
# is the dome cap the only reason 33 of the 90 coast digests moved? The cap taken out, two seeds, every world size and arm
python -I $V/nocap.py on; cd $N; cargo test --release -j 3 -p cartalith-godot --test coast_detail --no-run > $V/nocap_build.log 2>&1
p=$(grep -a Executable $V/nocap_build.log | sed 's/.*(\(.*\)).*/\1/;s/\\/\//g'); cp C:/cw/c6b-target/release/${p##*release/} $V/coast_nocap.exe; python -I $V/nocap.py off
cd $N/crates/cartalith-godot; COAST_SEEDS=4242,31337 COAST_ARMS="b1;c9;w1;k1;f1;c0" COAST_WORLDS="region800,region3200,world40k" $V/coast_nocap.exe $X > $V/coast_nocap.log 2>&1; grep -a "test result" $V/coast_nocap.log
cd $W; git status --short --untracked-files=no; echo nocapdone; date +%H:%M
for t in base merged; do LAY_DUMP=imported:false:15 LAY_DUMP_TO=$V/$t/town15.json $V/$t/lib.exe smv_town_lines $X > /dev/null 2>&1; ls -la $V/$t/town15.json; done; echo townsdone
cd $N/crates/cartalith-godot; for t in base seam; do for k in fh_r2_m1 g1_baseline committed_fixture_worlds; do $V/$t/lib.exe $k --include-ignored --nocapture --test-threads 1 > $V/$t/ign_$k.txt 2>&1; echo "$t $k $(grep -a 'test result' $V/$t/ign_$k.txt)"; done; done; cd $W; git status --short --untracked-files=no; echo attributed
# the mudflats' line, tried on this tree and taken out again: which tests notice it, which records move
python -I - <<'P'
from pathlib import Path
F=Path('C:/cw/c6b/cartalith-native/crates/cartalith-engine/src/stages/passes.rs'); b=F.read_bytes(); Path('C:/cw/c6b_smv/passes.orig').write_bytes(b)
a=b'&TideParams { g: p.planet.g, ..TideParams::default() }'; assert b.count(a)==1; F.write_bytes(b.replace(a,b'&TideParams { g: p.planet.g, wrap: p.world, ..TideParams::default() }'))
P
cd $N; cargo test -j 3 -p cartalith-engine --no-fail-fast -- --test-threads 3 > $V/line_engine.txt 2>&1; echo "mudflats line, engine tests: $(grep 'test result' $V/line_engine.txt | awk '{p+=$4;f+=$6} END {print p" passed "f" failed"}')"; grep "FAILED\|panicked" $V/line_engine.txt | head
cp $V/passes.orig $N/crates/cartalith-engine/src/stages/passes.rs; cd $W; git status --short --untracked-files=no; echo linedone; date +%H:%M
# S4 again on a green control: the knowledge fixtures as this tree makes them, put in place for the run only
F=$N/crates/cartalith-knowledge/tests/fixtures; mkdir -p $V/keepfix; cp $F/knowledge_eval_*.json $V/keepfix/; for s in 24601 71077345 9137; do cp $V/knowledge_eval_$s.json.new $F/knowledge_eval_$s.json; done
cd $N; cargo test -j 3 -p cartalith-godot --lib committed_fixture -- --test-threads 3 2>&1 | grep "test result" | sed 's/^/control with regenerated fixtures: /'
python -I $V/mut.py S4; cp $V/keepfix/*.json $F/; cd $W; git status --short --untracked-files=no; echo s4done; date +%H:%M
cd $N; RESAVE_APP_OUT=C:/cw/c6b_smv/app/out cargo test -j 3 -p cartalith-godot --test resave_gate -- --ignored --nocapture --test-threads 1 > $V/save_app.txt 2>&1; echo "GT-save app route $(grep 'test result' $V/save_app.txt)"; grep "panicked" -A4 $V/save_app.txt | head -12; cd $W; git status --short --untracked-files=no; echo alldone; date +%H:%M
