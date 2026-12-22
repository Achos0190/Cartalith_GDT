# tree.sh <label> <commit>: checks the commit out detached, builds the two test programs with my harness, keeps private copies.
. C:/cw/c6b_smv/env.sh; L=$1; mkdir -p $V/$L; cd $W
git switch -q --detach $2 || exit 1
if [ -n "${3:-}" ]; then git merge -q --no-edit $3 > $V/$L/merge.log 2>&1 || { echo merge failed; exit 1; }; fi
echo "$L HEAD $(git log --oneline -1) dirty $(git status --short --untracked-files=no | wc -l)"
python -I $V/hook.py on ${HOOK:-}
cd $N; cargo test --release -j 3 -p cartalith-godot --lib --test coast_detail --no-run > $V/$L/build.log 2>&1; r=$?
python -I $V/hook.py off ${HOOK:-}
grep -A9 '^error' $V/$L/build.log | head -60
[ $r = 0 ] || { echo "$L BUILD FAILED"; exit 1; }
for p in $(grep -a Executable $V/$L/build.log | sed 's/.*(\(.*\)).*/\1/;s/\\/\//g'); do p=${p##*release/}; case $p in *coast_detail*) cp C:/cw/c6b-target/release/$p $V/$L/coast.exe;; *cartalith_godot*) cp C:/cw/c6b-target/release/$p $V/$L/lib.exe;; esac; done
echo "$L built $(date +%H:%M) dirty after $(cd $W; git status --short --untracked-files=no | wc -l)"
