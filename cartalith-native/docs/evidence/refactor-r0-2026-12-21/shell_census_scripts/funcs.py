from common import *
import collections, json
def split_funcs(t):
    lines=t.split('\n')
    out=[]; cur=None
    for i,l in enumerate(lines):
        m=re.match(r'^(static\s+)?func\s+(\w+)\s*\(',l)
        if m:
            if cur: cur['end']=i; out.append(cur)
            cur={'name':m.group(2),'start':i+1,'static':bool(m.group(1))}
        elif cur is not None and l and not l[0] in ' \t#' and not l.startswith('func') and not l.startswith('static func'):
            # top-level non-func statement ends function body
            cur['end']=i; out.append(cur); cur=None
    if cur: cur['end']=len(lines); out.append(cur)
    for f in out:
        f['body']='\n'.join(lines[f['start']-1:f['end']])
        code=[x for x in f['body'].split('\n') if x.strip() and not x.strip().startswith('#')]
        f['loc']=len(code)
    return out
MATH=re.compile(r'\b(sqrt|sin|cos|tan|atan2|atan|asin|acos|pow|exp|log|floor|ceil|round|lerp|inverse_lerp|smoothstep|clamp|clampf|clampi|fposmod|posmod|snapped|remap|move_toward|distance_to|distance_squared_to|length|length_squared|normalized|dot|cross|angle_to|rotated|abs|absf|signf|min|max|minf|maxf|sign|deg_to_rad|rad_to_deg|ease)\(')
GEO=re.compile(r'(Geometry2D|Geometry3D|Transform2D|Transform3D|Basis|Vector2\(|Vector3\(|Rect2\(|Plane|PackedVector2Array|get_pixel|set_pixel|get_pixelv|\.srgb_to_linear|\.linear_to_srgb|\.to_hsv|from_hsv|\.h\b|\.s\b|\.v\b|lightened|darkened|\.lerp\(|PackedFloat32Array|PackedFloat64Array|PackedInt32Array|PackedByteArray)')
LOOP=re.compile(r'^\s*(for|while)\b',re.M)
if __name__=='__main__':
    rows=[]
    for p in files():
        if not p.endswith('.gd') or cls(p)!='product': continue
        t=read(p)
        for f in split_funcs(t):
            b='\n'.join(l for l in f['body'].split('\n') if not l.strip().startswith('#'))
            m=len(MATH.findall(b)); g=len(GEO.findall(b)); lp=len(LOOP.findall(b))
            ops=len(re.findall(r'[\+\-\*/]\s*[\w\(]',b))
            rows.append((p,f['name'],f['start'],f['loc'],m,g,lp,ops))
    json.dump(rows,open('funcrows.json','w'))
    print(len(rows),'funcs, product')
    print('total func LOC',sum(r[3] for r in rows))
    sc=sorted(rows,key=lambda r:-(r[4]*2+r[5]+r[6]*3))
    for r in sc[:120]: print(r)
