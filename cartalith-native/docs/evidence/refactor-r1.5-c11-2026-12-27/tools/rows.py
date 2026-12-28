# what else of a volcano's row moved with its height. python rows.py <off dir> <on dir>
import glob,re,collections,sys
D=collections.defaultdict(list)
for f in glob.glob(sys.argv[1]+'/*.txt'):
    g=f.replace(sys.argv[1],sys.argv[2])
    A,B=([l for l in open(x,encoding='utf-8',errors='replace') if l.startswith('E|')] for x in (f,g))
    if len(A)!=len(B): print(f,'rows',len(A),len(B),collections.Counter(l.split('|')[3] for l in A)-collections.Counter(l.split('|')[3] for l in B),collections.Counter(l.split('|')[3] for l in B)-collections.Counter(l.split('|')[3] for l in A)); continue
    for a,b in zip(A,B):
        k=a.split('|')[3]; h=lambda s:float(re.search(r'\|h (-?[\d.]+)',s).group(1)); r=lambda s:float(re.search(r'r ([\d.]+) km',s).group(1)); c=lambda s:re.search(r'crater (.*?)\|',s).group(1)
        D[k].append((h(a),h(b),r(a),r(b),c(a)==c(b),a.split('|')[2:8]==b.split('|')[2:8]))
for k,v in D.items():
    m=lambda i:sorted(x[i] for x in v)[len(v)//2]
    print(k,len(v),f'median height {m(0):.0f}>{m(1):.0f} max {max(x[0] for x in v):.0f}>{max(x[1] for x in v):.0f} m; radius moved on {sum(abs(x[2]-x[3])>.005 for x in v)}, median {m(2):.2f}>{m(3):.2f} km; crater share the same on {sum(x[4] for x in v)}; kind, place and years the same on {sum(x[5] for x in v)}')
