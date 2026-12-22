. C:/cw/c5c6v/env.sh; cd $N/crates/cartalith-civ
one() { # name rev
  git -C C:/cw/c6b switch -q --detach $2 || exit 1
  (cd $N && cargo test --release -j 3 -p cartalith-civ --test verify_off --no-run) > $V/build_$1.log 2>&1 || { echo build $1 failed; exit 1; }
  E=$(grep -o 'target.release.deps.verify_off-[0-9a-f]*.exe' $V/build_$1.log | tr '\\' '/' | tail -1); cp C:/cw/c6b-$E $V/off_$1.exe
  $V/off_$1.exe --ignored --nocapture --test-threads 1 > $V/off_$1.txt 2>&1; echo "$1 $(git -C C:/cw/c6b rev-parse --short HEAD) $(grep -c '^OFF' $V/off_$1.txt) $(grep 'test result' $V/off_$1.txt)"
}
one base c7a3e8d61; one c6b a66d90fec; one c5 82648ea36
git -C C:/cw/c6b switch -q r1.5-c5c6-verify; one2=1
(cd $N && cargo test --release -j 3 -p cartalith-civ --test verify_off --no-run) > $V/build_merged.log 2>&1
E=$(grep -o 'target.release.deps.verify_off-[0-9a-f]*.exe' $V/build_merged.log | tr '\\' '/' | tail -1); cp C:/cw/c6b-$E $V/off_merged.exe
$V/off_merged.exe --ignored --nocapture --test-threads 1 > $V/off_merged.txt 2>&1; echo "merged $(grep -c '^OFF' $V/off_merged.txt) $(grep 'test result' $V/off_merged.txt)"
sha256sum $V/off_*.exe
echo alldone
