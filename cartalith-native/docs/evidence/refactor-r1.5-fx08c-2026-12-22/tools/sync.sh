# FX-08c: copies the changed shell and probe files of the worktree into the project copy, then parse-checks them.
W=C:/cw/fx08c/cartalith-native/godot-project; R=C:/cw/f8c_run/cartalith-native/godot-project
cd $W; L=$( (git diff --name-only --relative 4277df83a -- '*.gd' '*.tscn'; git ls-files -o --exclude-standard '*.gd' '*.tscn') | sort -u)
for f in $L; do cp $f $R/$f; done
export APPDATA=C:/cw/f8c_scr/pc LOCALAPPDATA=C:/cw/f8c_scr/pc CARTALITH_CONFIG_PATH=C:/cw/f8c_scr/pc/cfg; mkdir -p $APPDATA
for f in $L shell/app.gd; do case $f in *.gd) o=$(C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path $R --check-only --script $f 2>&1 | grep -E "Parse Error|SCRIPT ERROR|Failed to load|Compile Error" -A2); [ -n "$o" ] && echo "$f: $o";; esac; done; echo CHECKED
