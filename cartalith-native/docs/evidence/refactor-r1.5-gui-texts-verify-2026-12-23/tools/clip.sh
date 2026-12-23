cd /c/cw/fx08/cartalith-native; export CARGO_TARGET_DIR=C:/cw/fx08-target CARGO_BUILD_JOBS=3
F=$(git diff --name-only cdfd4f7ad351 HEAD -- crates | sed 's#^cartalith-native/##' | grep -v gui_text_words)
C="cargo clippy -q --all-targets --message-format=short -p cartalith-engine -p cartalith-godot -p cartalith-io -p cartalith-llm"
for f in $F; do touch $f; done; $C > /c/cw/gtv/clip_new.txt 2>&1; echo "new rc $?"
for f in $F; do git show cdfd4f7ad351:cartalith-native/$f | sed 's/$/\r/' > $f; done
$C > /c/cw/gtv/clip_old.txt 2>&1; echo "old rc $?"
for f in $F; do git show HEAD:cartalith-native/$f | sed 's/$/\r/' > $f; done
git status --short; echo CLIPDONE
