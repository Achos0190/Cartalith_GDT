"""Why each mutated archive that opened in 926d06b9 is refused, or read differently, by the merged tree. Cases are paired by number, because a warning's text can hold a newline."""
import subprocess,collections,os,re
exec(open('C:/cw/v09run/rf.py').read().split('core=')[0])
os.environ['V09WHY']='1'; c=collections.Counter(); w2=collections.Counter(); n=0; other=[]
pat=re.compile(r'^(\d+ [r\d]+) (?=ERR |PANIC|core=)')
def run(t,j):
    d,k={},None
    for l in subprocess.run([exe(t),*j],capture_output=True).stdout.decode('utf8').split('\n'):
        m=pat.match(l)
        if m: k=m[1]; d[k]=l[m.end():]
        elif l.startswith('trunc '): k=None
        elif k: d[k]+='\\n'+l
    return d
for j in jobs:
    o,m=run('old',j),run('mut',j); assert o.keys()==m.keys()
    for k in o:
        n+=1; A,wa=o[k].split(' WHY ',1); B,wb=m[k].split(' WHY ',1)
        if A.startswith('core') and B.startswith('ERR'): c[wb.strip('\\n')[:140]]+=1
        elif A.startswith('core') and B.startswith('core') and A.split()[0]!=B.split()[0]:
            new=[x for x in wb.split(' ; ') if x not in wa]; r={'larger' if 'larger than its declared' in x else 'zero-filled' if 'absent --' in x else x[:120] for x in new}
            w2[' + '.join(sorted(r)) or 'NO NEW WARNING']+=1
print(n,'cases'); print('opened before, refused now:'); [print('  ',v,k) for k,v in c.most_common()]
print('world differs, by the new warnings:'); [print('  ',v,k) for k,v in w2.most_common(12)]
