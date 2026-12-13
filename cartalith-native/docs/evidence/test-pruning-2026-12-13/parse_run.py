import re,sys,json,collections
log=open(sys.argv[1],encoding='utf8',errors='replace').read().replace('\r','').splitlines()
cur=None;bins=[];tests=[]
for l in log:
    m=re.match(r'\s+Running (.*?) \((.*?)\)$',l)
    if m: cur=m.group(1)+' '+m.group(2).split('\\')[-1]; continue
    m=re.match(r'\s+Doc-tests (\S+)',l)
    if m: cur='Doc-tests '+m.group(1); continue
    m=re.match(r'test (\S+) \.\.\. (\w+)(?: <([\d.]+)s>)?',l)
    if m and m.group(3): tests.append((float(m.group(3)),cur,m.group(1),m.group(2)))
    m=re.match(r'test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored;.*finished in ([\d.]+)s',l)
    if m: bins.append(dict(bin=cur,status=m.group(1),passed=int(m.group(2)),failed=int(m.group(3)),ignored=int(m.group(4)),t=float(m.group(5))))
json.dump(dict(bins=bins,tests=tests),open(sys.argv[2],'w'))
print(len(bins),sum(b['passed'] for b in bins),sum(b['failed'] for b in bins),sum(b['ignored'] for b in bins),round(sum(b['t'] for b in bins),1))
