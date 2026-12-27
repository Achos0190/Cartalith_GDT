"""With the one line of the new key taken out of each re-saved params.json, do length and FNV-1a 64 equal the parent commit's record?"""
import subprocess, zipfile
def fnv(b):
    h=0xcbf29ce484222325
    for c in b: h=((h^c)*0x100000001b3)&0xffffffffffffffff
    return f'{h:016x}'
for arc,rec in [('legacy_resaved','legacy_records_seed24601'),('populated_resaved','populated_2026-12-21'),('presub_resaved','pre_substrate_2026-09-24')]:
    b=zipfile.ZipFile(f'save/out/{arc}.ctl').read('params.json')
    def row(rev): 
        t=subprocess.run(['git','-C','C:/cw/c5','show',f'{rev}:cartalith-native/crates/cartalith-godot/tests/fixtures/resave_gate/{rec}.app.tsv'],capture_output=True,text=True).stdout
        return next(l.split('\t') for l in t.splitlines() if l.startswith('params.json'))
    lines=b.splitlines(keepends=True); hit=[l for l in lines if b'"volc.young_after_ice"' in l]
    cut=b''.join(l for l in lines if l not in hit); o,n=row('e59c71c99'),row('bd5ec76b7')
    print(rec, 'lines with key', len(hit), hit[0].strip().decode(), '| new', len(b), fnv(b)==n[3], '| without', len(cut), 'old record', o[2], o[3], 'equal', (str(len(cut)),fnv(cut))==(o[2],o[3]))
