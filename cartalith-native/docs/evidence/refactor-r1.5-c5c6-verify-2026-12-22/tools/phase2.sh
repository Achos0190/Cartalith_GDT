. C:/cw/c5c6v/env.sh
until grep -q alldone $V/off.log; do sleep 5; done
rm -f $N/crates/cartalith-civ/tests/verify_off.rs; cp $V/verify_on.rs $N/crates/cartalith-civ/tests/verify_on.rs
cd $N && cargo test --release -j 3 -p cartalith-civ --test verify_on --no-run > $V/build_on.log 2>&1 || { echo build_on failed; exit 1; }
E=$(grep -o 'target.release.deps.verify_on-[0-9a-f]*.exe' $V/build_on.log | tr '\\' '/' | tail -1); cp C:/cw/c6b-$E $V/on.exe; rm $N/crates/cartalith-civ/tests/verify_on.rs
cd $N/crates/cartalith-civ
$V/on.exe v_rules --ignored --nocapture > $V/rules.txt 2>&1; echo rules $(grep 'test result' $V/rules.txt)
$V/on.exe v_lake --ignored --nocapture > $V/lake.txt 2>&1; echo lake $(grep 'test result' $V/lake.txt)
$V/on.exe v_both --ignored --nocapture > $V/both.txt 2>&1; echo both $(grep 'test result' $V/both.txt)
cd $N; cargo test --release -j 3 -p cartalith-engine --features stage-trace --test stage_reference -- --include-ignored --test-threads 1 > $V/stage.txt 2>&1; echo stage $(grep 'test result' $V/stage.txt)
echo phase2done
