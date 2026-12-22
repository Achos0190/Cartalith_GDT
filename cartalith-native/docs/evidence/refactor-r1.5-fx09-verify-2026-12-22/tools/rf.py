import subprocess,collections,re,sys
sys.stdout.reconfigure(encoding='ascii',errors='backslashreplace')
exe=lambda t:f'C:/cw/v09-target-{t}/release/examples/v09dump.exe'
F='C:/cw/v09mut/cartalith-native/crates/'; C='C:/cw/v09run/corpus/'
jobs=[('fuzz',F+'cartalith-io/tests/fixtures/project_v2_7x5.ctl'),('fuzz',F+'cartalith-io/tests/fixtures/project_v1_7x5.ctl'),('fuzz',F+'cartalith-io/tests/fixtures/real_export_seed24601.zip'),('fuzz',C+'s03_z64_both.zip'),('fuzz',C+'r_explorer_v2.zip')]
jobs+=[('rfuzz',p,'40000') for p in [F+'cartalith-io/tests/fixtures/project_v2_7x5.ctl',F+'cartalith-io/tests/fixtures/real_export_seed24601.zip',C+'s04_dd_sig.zip',C+'r_bsdtar_v2.zip',C+'r_explorer_v2.zip',C+'r_ps7_v2.zip',C+'s02_dup_foreign.zip']]
core=re.compile(r'core=(\w+)'); foreign=re.compile(r' foreign=(.*) warn=(\d+)')
def cls(s): return 'PANIC' if s.startswith('PANIC') else ' '.join(s.split()[:2]) if s.startswith('ERR') else 'OPEN'
tot=collections.Counter()
for j in jobs:
    o,m=[subprocess.run([exe(t),*j],capture_output=True).stdout.decode('utf8').splitlines() for t in ('old','mut')]
    assert len(o)==len(m) and len(o)>1000,(j,len(o),len(m)); c=collections.Counter(); ex={}
    for a,b in zip(o,m):
        if a==b: c['same']+=1; continue
        a2,b2=a.split(' ',2)[2],b.split(' ',2)[2]; k=(cls(a2),cls(b2))
        if k==('OPEN','OPEN'):
            k=('OPEN','OPEN','world differs' if core.search(a2)[1]!=core.search(b2)[1] else 'thumb/settl differs' if a2.split(' thumb=')[1]!=b2.split(' thumb=')[1] else 'only foreign/warnings', f'warn {foreign.search(a2)[2]}->{foreign.search(b2)[2]}')
        c[k]+=1; ex.setdefault(k,(a[:400],b[:400]))
    tot+=c; print(j[0],j[1].split('/')[-1],len(o),dict(c))
    for k,v in ex.items():
        if 'world differs' in k or k[0].startswith('ERR') and k[1]=='OPEN' or 'PANIC' in k: print('   EX',k,'\n     ',v[0],'\n     ',v[1])
print('TOTAL',dict(tot))
silent=[k for k in tot if 'world differs' in k and int(k[3].split()[1].split('->')[0])>=int(k[3].split('->')[1])]
print('SILENT world changes (warnings did not rise):',{k:tot[k] for k in silent})
