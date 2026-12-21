from common import *
import collections
fs=[p for p in files() if p.endswith('.gd') and cls(p)=='product']
def strip(s): return '\n'.join(l for l in s.split('\n') if not l.lstrip().startswith('#'))
src={p:strip(read(p)) for p in fs}
print("files mentioning world_gen:")
for p,t in src.items():
    n=len(re.findall(r'\bworld_gen\b',t))
    if n: print(' ',p,n, 'direct-method-calls',len(re.findall(r'\bworld_gen\.\w+\(',t)))
print("WorldGen token:")
for p,t in src.items():
    n=len(re.findall(r'\bWorldGen\b',t))
    if n: print(' ',p,n)
for cl in ['LlmStream','LlmBridge','LodSweepMetrics','LlmModels','Trace','GenerationProgress','WalkingSkeleton','ClassDB']:
    for p,t in src.items():
        m=re.findall(r'\b'+cl+r'\b[^\n]*',t)
        # only .new / instantiate
        m=[x for x in m if '.new' in x or 'instantiate' in x or 'class_exists' in x]
        if m: print(cl,p,len(m), m[0][:100])
