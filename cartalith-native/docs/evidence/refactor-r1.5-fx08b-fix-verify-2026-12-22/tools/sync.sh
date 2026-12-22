cd C:/cw/fx08/cartalith-native; R=C:/cw/s3v_run/cartalith-native; n=0
for f in $(git ls-files godot-project | grep -E '\.(gd|tscn)$'); do cmp -s $f $R/$f || { mkdir -p $(dirname $R/$f); cp $f $R/$f; n=$((n+1)); }; done; echo synced $n
