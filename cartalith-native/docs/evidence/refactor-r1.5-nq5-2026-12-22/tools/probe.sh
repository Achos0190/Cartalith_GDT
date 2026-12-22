export APPDATA='C:\cw\nq5-run\appdata' LOCALAPPDATA='C:\cw\nq5-run\appdata' CARTALITH_CONFIG_PATH='C:\cw\nq5-run\appdata\cfg'
G=C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe; F=$1
for f in $F/${2:-*}__*.ctl; do case $f in *resave*|*sound*) continue;; esac; t=$(basename $f); t=${t%%__*}
o=$($G --headless --path C:/cw/nq5-gd --script res://probe.gd -- $F/${t}__height__sound__none.ctl $f save 2>&1); rc=$?
r=$(echo "$o" | grep "^RESULT"); [ -z "$r" ] && r="NO RESULT $(basename $f) rc=$rc last=$(echo "$o" | grep STEP | tail -1) $(echo "$o" | grep -i "panick\|error" | head -3 | tr '\n' ' ')"; echo "$r"; done
