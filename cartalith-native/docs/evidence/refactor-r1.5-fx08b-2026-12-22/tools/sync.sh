# copies the shell and probes into the project copy, then parse-checks the files given (or every changed shell file)
S=C:/cw/fx08/cartalith-native/godot-project; R=C:/cw/fx08_run/cartalith-native/godot-project
cd $S; for f in $(git ls-files -mo --exclude-standard . ; git diff --name-only --relative r1.5-userdata-verify HEAD -- .); do case $f in *.gd|*.tscn) mkdir -p $R/$(dirname $f); cp $f $R/$f;; esac; done
export APPDATA=C:/cw/fx08_scr/pc LOCALAPPDATA=C:/cw/fx08_scr/pc CARTALITH_CONFIG_PATH=C:/cw/fx08_scr/pc/cfg; mkdir -p $APPDATA
[ -n "$1" ] || set -- $( (git diff --name-only --relative r1.5-userdata-verify -- '*.gd'; git ls-files -o --exclude-standard '*.gd' | grep -E "regenerate|_regenflow") | sort -u) shell/app.gd
for f in "$@"; do o=$(C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path $R --check-only --script $f 2>&1 | grep -E "Parse Error|SCRIPT ERROR|Failed to load|Compile Error" -A2); [ -n "$o" ] && echo "$f: $o"; done; echo CHECKED $#
