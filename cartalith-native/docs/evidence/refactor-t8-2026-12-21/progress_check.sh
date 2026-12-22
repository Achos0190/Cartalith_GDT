#!/bin/bash
# Scratch only: makes every progress mark a trace line, writes the reference record on the old and the new tree, and diffs.
export CARGO_TARGET_DIR=C:/cw/t8p-target
for c in 400c13d4 35c3167e; do
  cd /c/cw/t8p && git checkout -q -- cartalith-native/crates/cartalith-engine cartalith-native/crates/cartalith-engine/tests && git checkout -q --detach $c || exit 1
  python -I - <<'PY'
import re
p='C:/cw/t8p/cartalith-native/crates/cartalith-engine/src/progress.rs'; t=open(p,encoding='utf-8',newline='').read()
for name,arg in (('begin_run','0usize'),('advance','stage'),('finish','99usize')):
    m=re.search(r'pub fn %s\((.*?)\)[^{]*\{'%name,t); assert m,name
    if name=='advance': arg=re.match(r'(\w+)',m.group(1)).group(1)
    t=t[:m.end()]+' cartalith_terrain::stage_trace!("progress", "%s", "stage" => %s);'%(name,arg)+t[m.end():]
open(p,'w',encoding='utf-8',newline='').write(t)
PY
  cd cartalith-native && STAGE_REFERENCE_WRITE=1 cargo test --release -j 4 -p cartalith-engine --features stage-trace --test stage_reference stage_reference_traces -- --ignored --nocapture > /c/cw/t8s/prog_$c.log 2>&1
  cp crates/cartalith-engine/tests/fixtures/stage_reference.txt /c/cw/t8s/prog_$c.txt
done
cmp /c/cw/t8s/prog_400c13d4.txt /c/cw/t8s/prog_35c3167e.txt && echo "PROGRESS IDENTICAL: $(grep -c '|progress|' /c/cw/t8s/prog_35c3167e.txt) marks among $(grep -c STAGE_TRACE /c/cw/t8s/prog_35c3167e.txt) lines"
