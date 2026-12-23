"""OG-11b/c: the checker's mutants (none is in the builder's mutants.txt). Exact literal, asserted to occur `of` times and changed at the n-th, undone in a finally. Run from cartalith-native."""
import os,re,subprocess
from pathlib import Path
open('C:/cw/ogv/mut.pid','w').write(str(os.getpid()))
C=Path('crates'); T,E=C/'cartalith-terrain/src',C/'cartalith-engine/src'
TER,ENG=['-p','cartalith-terrain'],['-p','cartalith-engine']
DR='late::dry_active_craters(p, s.sea_level, st.volcanoes.as_ref(), open_sea.as_deref(), &mut st.field);'
M=[
 ('control',None,'','',1,1,[TER,ENG]),
 ("the reference order's craters do not get the open sea",E/'tails.rs',DR,DR.replace('open_sea.as_deref()','None'),1,2,[ENG]),
 ("the causal order's craters do not get the open sea",E/'tails.rs',DR,DR.replace('open_sea.as_deref()','None'),2,2,[ENG]),
 ('the open sea is made only for the breach',E/'stages/late.rs','(p.tect.orogen_relief || p.volc.dry_active_craters)','(p.tect.orogen_relief)',1,1,[ENG]),
 ('the flank mask of the breach stops at the line',E/'stages/late.rs','flank_mask_from_volcanic_field(volcanic_field, gw, gh, wrap);','flank_mask_from_volcanic_field(volcanic_field, gw, gh, false);',1,1,[ENG]),
 ('the ages are matched on one side only',T/'edifice_pits.rs','.map(|p| ((seen_from(e.cx, p.cx, self.gw, self.wrap) - e.cx)','.map(|p| ((p.cx - e.cx)',1,1,[TER]),
 ('the cell nearest a place past the edge is the last column',T/'edifice_pits.rs','let x = if self.wrap { cx','let x = if false { cx',1,1,[TER]),
 ('a sea made land since is still water to the craters',T/'edifice_pits.rs','open_sea.is_some_and(|o| o[i]) && f64::from(field[i]) < sea_level)','open_sea.is_some_and(|o| o[i]))',1,1,[TER,ENG]),
 ('the west neighbour round the planet is a row off',T/'orogen.rs','wrap.then(|| i + gw - 1)','wrap.then(|| if i + gw < gw * gh { i + gw - 1 } else { i })',1,1,[TER]),
 ('the east neighbour round the planet is a row off',T/'orogen.rs','wrap.then(|| i + 1 - gw)','wrap.then(|| if i + 1 < gw * gh { i + 1 } else { i })',1,1,[TER]),
 ('the edge of a sea counts only at its first cell',T/'open_sea.rs','None => edge = true,','None => edge |= k == 1,',1,1,[TER]),
]
for name,p,o,n,k,of,cr in M:
    raw=p.read_bytes() if p else b''; failed=set(); built=True; passed=0
    try:
        if p:
            crlf=b'\r\n' in raw[:4000]; t=raw.decode().replace('\r\n','\n'); assert t.count(o)==of and o!=n,(name,t.count(o)); i=-1
            for _ in range(k): i=t.index(o,i+1)
            t=t[:i]+n+t[i+len(o):]; p.write_bytes((t.replace('\n','\r\n') if crlf else t).encode())
        for a in cr:
            r=subprocess.run(['cargo','test','-j','3','--no-fail-fast',*a,'--','--test-threads','3'],capture_output=True,text=True,encoding='utf-8',errors='replace'); out=r.stdout+r.stderr
            built&='test result:' in out; passed+=sum(int(x) for x in re.findall(r'test result: \w+\. (\d+) passed',out))
            failed|={l.split()[1].split('::')[-1] for l in out.splitlines() if l.startswith('test ') and l.rstrip().endswith('FAILED') and not l.startswith('test result')}
            if failed or not built: break
        if not built: print(re.findall(r'error[^\n]*\n[^\n]*\n[^\n]*',out)[:3])
    finally:
        if p: p.write_bytes(raw)
    print(('BUILD_ERROR' if not built else 'KILLED' if failed else 'GREEN' if not p else 'SURVIVED').ljust(11),name.ljust(64),f'({passed} passed)',', '.join(sorted(failed)[:5]),flush=True)
print('mutdone',flush=True)
