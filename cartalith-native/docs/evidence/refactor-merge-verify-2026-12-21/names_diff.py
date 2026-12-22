import re,sys
def norm_b(b): return re.sub(r'-[0-9a-f]{16}','',b)
# baseline
base=set()
for i,l in enumerate(open(sys.argv[1],encoding='utf-8')):
    if i==0: continue
    l=l.rstrip('\r\n')
    if '\t' not in l: continue
    b,t=l.split('\t',1); base.add((norm_b(b),t))
# new
new=set(); cur=None
for l in open(sys.argv[2],encoding='utf-8',errors='replace'):
    l=l.rstrip('\r\n')
    m=re.match(r'\s+Running (.*) \((.*)\)$',l)
    if m: cur=norm_b(m.group(1)+' ['+m.group(2).split('\\')[-1]+']'); continue
    m=re.match(r'\s+Doc-tests (.*)$',l)
    if m: cur='doctests '+m.group(1); continue
    m=re.match(r'^(.*): (test|benchmark)$',l)
    if m and cur: new.add((cur,m.group(1)))
print(len(base),len(new))
rem=base-new; add=new-base
print('removed',len(rem),'added',len(add))
for r in sorted(rem)[:20]: print('REM',r)
for a in sorted(add)[:40]: print('ADD',a)
open('names_by_binary.tsv','w',encoding='utf-8').write('binary\ttest\n'+''.join(f'{b}\t{t}\n' for b,t in sorted(new)))
