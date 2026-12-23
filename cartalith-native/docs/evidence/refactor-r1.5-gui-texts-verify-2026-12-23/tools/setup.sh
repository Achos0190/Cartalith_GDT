set -e
W=/c/cw/fx08; B=cdfd4f7ad351; S=/c/cw/gtv; N=cartalith-native
export CARGO_TARGET_DIR=C:/cw/fx08-target CARGO_BUILD_JOBS=3
cd $W/$N
mk() { mkdir -p $S/$1/target/debug; cp C:/cw/fx08-target/debug/cartalith_godot.dll $S/$1/target/debug/; }
cargo build -q -p cartalith-godot; mk new
F=$(git diff --name-only $B HEAD -- crates | grep '/src/' | sed 's#^cartalith-native/##')
for f in $F; do git show $B:$N/$f > $f; done
cargo build -q -p cartalith-godot || echo BASEBUILDFAIL; mk old
for f in $F; do git show HEAD:$N/$f > $f; done
git status --short | grep -v '^??' || true
cd $W; git archive HEAD $N/godot-project | tar -x -C $S/new --strip-components=1
git archive $B $N/godot-project | tar -x -C $S/old --strip-components=1
for t in new old; do ln -s 2>/dev/null /dev/null /dev/null || true
 [ -d $S/$t/crates ] || cp -r $W/$N/crates $S/$t/crates
 mkdir -p $S/ad_$t; APPDATA=C:/cw/gtv/ad_$t LOCALAPPDATA=C:/cw/gtv/ad_$t /c/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path C:/cw/gtv/$t/godot-project --import > $S/import_$t.txt 2>&1 || echo "import rc $?"; done
ls -la $S/*/target/debug; echo SETUPDONE
