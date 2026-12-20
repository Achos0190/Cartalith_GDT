"""Independent count of chronos fences in a vault copy. Not the app's parser."""
import os, re, sys, json
root = sys.argv[1]
rows = []
anyfence = re.compile(r'^(\s*)(`{3,}|~{3,})\s*(\S*)')
for dp, dn, fn in os.walk(root):
    for f in fn:
        p = os.path.join(dp, f)
        rel = os.path.relpath(p, root).replace('\\', '/')
        if not f.lower().endswith('.md'):
            # non-md note with chronos?
            continue
        raw = open(p, 'rb').read()
        crlf = b'\r\n' in raw
        bom = raw.startswith(b'\xef\xbb\xbf')
        text = raw.decode('utf-8', 'replace')
        lines = text.split('\n')
        fm = text.startswith('---') or text.startswith('\ufeff---')
        blocks = []; cur = None
        for i, l in enumerate(lines):
            s = l.strip('\r').rstrip()
            if cur is None:
                m = re.match(r'^(\s*)(`{3,})\s*chronos\s*$', s, re.I)
                m2 = re.match(r'^(.*?)(`{3,}|~{3,})\s*chronos', s, re.I)
                if m or (m2 and not m):
                    cur = dict(line=i+1, indent=len(m.group(1)) if m else -1, odd=(m is None), fence=len((m.group(2)) if m else m2.group(2)), items={'-':0,'@':0,'*':0,'=':0}, other=0, flags=0, comments=0, blank=0, body=0, closed=False, raw_first=s.strip()[:60], tilde=(m2 and m2.group(2)[0]=='~' if not m else False), prefix=(m2.group(1) if (m2 and not m) else ''), firsts=[])
            else:
                st = s.strip()
                if re.match(r'^`{%d,}\s*$' % cur['fence'], st):
                    cur['closed'] = True; cur['end'] = i+1; blocks.append(cur); cur = None; continue
                cur['body'] += 1
                if not st: cur['blank'] += 1
                elif st[0] in '-@*=':
                    cur['items'][st[0]] += 1
                    if not re.match(r'^[-@*=]\s*\[', st): cur['other'] += 1; cur['firsts'].append(st[:30])
                elif st[0] == '>': cur['flags'] += 1
                elif st[0] == '#': cur['comments'] += 1
                else: cur['other'] += 1; cur['firsts'].append(st[:30])
        if cur is not None:
            cur['end'] = len(lines); blocks.append(cur)
        if blocks:
            rows.append(dict(rel=rel, crlf=crlf, bom=bom, fm=fm, n=len(blocks), blocks=blocks))
tot_b = sum(r['n'] for r in rows)
print('notes with chronos:', len(rows), 'blocks:', tot_b)
tot = {'-':0,'@':0,'*':0,'=':0}
for r in rows:
    for b in r['blocks']:
        for k,v in b['items'].items(): tot[k]+=v
print('item lines by symbol', tot)
json.dump(rows, open(sys.argv[2],'w'), indent=1)
for r in rows:
    its = [sum(b['items'].values()) for b in r['blocks']]
    odd = [b for b in r['blocks'] if b['odd'] or not b['closed'] or b['indent']>0 or b['other']]
    print(f"{r['rel']} | blocks {r['n']} | items {its} | crlf={r['crlf']} bom={r['bom']} fm={r['fm']} | oddblocks={len(odd)}")
