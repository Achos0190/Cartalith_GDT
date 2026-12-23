# base = before the look (1b812d140), new = tip, and the parts; quick profile as the builder's
T=/c/cw/lkv/bt; cd /c/cw/exitc; mkdir -p /c/cw/lkv/dll
for c in 1b812d140:d0 c0066d1ac:d1 bf052a163:d2 b014115e4:d3 d82391d87:d4; do git checkout -q --detach ${c%%:*} || exit 3; bash $T/ct.sh build -p cartalith-godot > /c/cw/lkv/b_${c##*:}.log 2>&1; cp C:/cw/exitc-target/quick/cartalith_godot.dll /c/cw/lkv/dll/${c##*:}.dll; echo "${c##*:} $?"; done
git checkout -q r1.5-look-verify; echo BUILDSDONE
