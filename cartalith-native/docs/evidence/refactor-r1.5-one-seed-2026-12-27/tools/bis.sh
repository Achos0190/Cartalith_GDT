# Builds the DLL at each named commit in the throwaway worktree and runs the keep probe of that commit on it.
export CARGO_TARGET_DIR=C:/cw/osb-target
cd /c/cw/os_s
for c in 805a023f6^ 805a023f6 975861b36^ 975861b36; do
  n=bis_$(echo $c | tr '^' 'p')
  git -C /c/cw/osb checkout -q --detach $c || { echo "$n checkout failed"; continue; }
  ( cd /c/cw/osb/cartalith-native && cargo build -q -p cartalith-godot -j 3 > /c/cw/os_s/logs/$n.build 2>&1 ) || { echo "$n BUILD FAILED"; continue; }
  rm -rf $n; mkdir -p $n/target/debug; cp -r godot-project $n/godot-project; cp /c/cw/osb-target/debug/cartalith_godot.dll $n/target/debug/
  cp /c/cw/osb/cartalith-native/godot-project/_regenkeep_probe.gd $n/godot-project/
  bash rk.sh $n C:/cw/os_s/$n/godot-project | head -4
  python - $n <<'P'
import json,sys
r=json.load(open(f'rk/{sys.argv[1]}/rows.json')); print(sys.argv[1],'back',[(x['kind'],x['reason'][:50]) for x in r['back']],'old_again',[x['kind'] for x in r['old_again']])
P
  rm -rf $n
done
echo done
