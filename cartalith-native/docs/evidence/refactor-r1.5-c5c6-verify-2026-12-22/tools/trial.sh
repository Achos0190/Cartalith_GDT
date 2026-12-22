. C:/cw/c5c6v/env.sh
until grep -q phase4end $V/phase4.log; do sleep 5; done
cd C:/cw/c6b && git switch -q --detach r1.5-c5c6-verify && git merge --no-commit --no-ff r1.5-c2-on > $V/trial_merge.log 2>&1; git diff --name-only --diff-filter=U
python -I - <<'P'
import re
R='C:/cw/c6b/cartalith-native/crates/'
def fix(p,f):
    b=open(R+p,'rb').read().decode(); crlf='\r\n' in b; b=b.replace('\r\n','\n'); b=f(b); assert '<<<<<<<' not in b and '>>>>>>>' not in b,p
    open(R+p,'wb').write((b.replace('\n','\r\n') if crlf else b).encode())
rx=re.compile(r'<<<<<<< [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n',re.S)
fix('cartalith-civ/tests/civ_it/volcano_cx_bars.rs',lambda b:rx.sub(lambda m:m[1]+m[2],b))
fix('cartalith-engine/tests/stage_graph.txt',lambda b:rx.sub(lambda m:m[2],b))
P
sed -i 's/("reference", 42), ("causal", 67)/("reference", 44), ("causal", 69)/' $N/crates/cartalith-engine/tests/stage_graph.rs
cd $N; STAGE_GRAPH_WRITE=1 cargo test -j 3 -p cartalith-engine --test stage_graph > $V/trial_sg1.txt 2>&1; cargo test -j 3 -p cartalith-engine --test stage_graph > $V/trial_sg2.txt 2>&1; echo stage_graph $(grep 'test result' $V/trial_sg1.txt) / $(grep 'test result' $V/trial_sg2.txt); grep "FAILED\|panicked" $V/trial_sg2.txt | head
cargo test --release -j 3 -p cartalith-engine --features stage-trace --test stage_reference -- --include-ignored --test-threads 1 > $V/trial_ref.txt 2>&1; echo stage_reference $(grep 'test result' $V/trial_ref.txt); grep "FAILED\|panicked" $V/trial_ref.txt | head
sed 's/(p.volc.age_weathering, p.crater.own_age) = (c5, c6);/(p.volc.age_weathering, p.crater.own_age, p.causal_tail) = (c5, c6, true);/' $V/verify_on.rs > crates/cartalith-civ/tests/verify_on.rs
cargo test --release -j 3 -p cartalith-civ --test verify_on --no-run > $V/build_on3.log 2>&1; grep -A8 '^error' $V/build_on3.log | head -20; rm crates/cartalith-civ/tests/verify_on.rs
E=$(grep -o 'target.release.deps.verify_on-[0-9a-f]*.exe' $V/build_on3.log | tr '\\' '/' | tail -1); cp C:/cw/c6b-$E $V/on3.exe
cd crates/cartalith-civ; V_WORLDS=4242c800,8h800,1777c3200,9001cP $V/on3.exe v_both --ignored --nocapture > $V/both3.txt 2>&1; echo both3 $(grep 'test result' $V/both3.txt)
echo trialdone
