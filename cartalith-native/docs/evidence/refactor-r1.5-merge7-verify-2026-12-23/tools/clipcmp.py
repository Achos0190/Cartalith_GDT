import json,collections,re
def rd(p):
    c=collections.Counter(); seen=set(); err=0
    for l in open(p,encoding="utf-8",errors="replace"):
        if not l.startswith("{"): continue
        m=json.loads(l)
        if m.get("reason")!="compiler-message": continue
        m=m["message"]; code=(m["code"] or {}).get("code")
        if m["level"]=="error": err+=1
        for s in m["spans"]:
            if s["is_primary"]:
                k=(s["file_name"].replace("\\","/"),s["line_start"],s["column_start"],code,m["message"])
                if k not in seen: seen.add(k); c[(code,re.sub(r"`[^`]*`","`_`",m["message"])[:80])]+=1
    return c,len(seen),err
a,na,ea=rd("C:/Users/Vincent/Cartalith_GDT/cartalith-native/docs/evidence/refactor-r0-2026-12-21/baseline/7_clippy_capped.json"); b,nb,eb=rd("C:/cw/m7/clip.json")
print("R0",na,"errors",ea,"now",nb,"errors",eb)
for k in b:
    if b[k]>a[k]: print("+",b[k]-a[k],k)
for k in a:
    if a[k]>b[k]: print("-",a[k]-b[k],k)
