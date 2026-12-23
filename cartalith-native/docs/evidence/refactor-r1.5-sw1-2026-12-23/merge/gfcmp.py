import re
M='C:/cw/sw1_scr/m/'
def rd(f):
    o={};k=None
    for l in open(M+f,encoding='utf-8',errors='replace'):
        m=re.match(r'==== seed (\d+)\s+extent ([\d.]+) km',l)
        if m: k=(float(m[2]),int(m[1])); o[k]={}; continue
        if not k: continue
        ctl=l.startswith('   ')
        for name,pat in (('B1','B1 rho'),('B2','B2 median'),('B3','B3 mean'),('B4','B4 cap-edge'),('B6','B6 glacial'),('B7','B7 coastal loss')):
            if l.startswith(pat): o[k][name]=(re.findall(r'\)?\s+(--|-?\d+\.\d+)',l[len(pat):]) or ['?'])[0]
        m=re.match(r'\s+(B[123]) (--|-?\d+\.\d+)',l)
        if m and ctl: o[k][m[1]+'m']=m[2]
        m=re.search(r'B8 ocean cells on river paths (\d+); river path cells that are lake (\S+) % .*lakes (\d+)',l)
        if m: o[k]['B8']='/'.join(m.groups())
        m=re.search(r'types exposed on land: (\d+).*land ([\d.]+)',l)
        if m: o[k]['B10']='/'.join(m.groups())
        m=re.search(r'negative control.*(PASS|FAIL|not measurable)',l)
        if m: o[k]['neg']=m[1]
        if 'REPLAY' in l: o[k]['replay']=l.split(':')[-1].strip()
        if 'byte-identical' in l: o[k]['det']=str(o[k].get('det','')+l.strip()[-4:].strip()[0])
    return o
if __name__=='__main__':
    import sys
    for t in '01':
        try: a,b=rd(f'gf0_o0_t{t}.txt'),rd(f'gf0_o1_t{t}.txt')
        except FileNotFoundError: continue
        print('\ntoday world',t); C=['B1','B2','B3','B1m','B2m','B3m','B4','B6','B7','B8','B10','neg','det','replay']; print('| km | seed | '+' | '.join(C)+' |')
        for k in sorted(b): print('|',int(k[0]),'|',k[1],'|',' | '.join(f"{a.get(k,{}).get(c,'-')} > {b[k].get(c,'-')}" for c in C),'|')
