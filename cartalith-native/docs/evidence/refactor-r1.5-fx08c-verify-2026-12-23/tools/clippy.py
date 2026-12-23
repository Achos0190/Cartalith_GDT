import json,sys,collections
F=("regen_bridge.rs","regen_keep.rs","regen_keep_tests.rs","layering.rs"); c=collections.Counter(); seen=set()
for l in open(sys.argv[1],encoding="utf-8"):
    if not l.startswith("{"): continue
    m=json.loads(l)
    if m.get("reason")!="compiler-message": continue
    m=m["message"]
    for s in m["spans"]:
        if s["is_primary"] and s["file_name"].endswith(F):
            k=(s["file_name"].replace("\\","/").split("/")[-1],s["line_start"],m["message"])
            if k not in seen: seen.add(k); c[(k[0],m["level"],(m["code"] or {}).get("code"),m["message"][:90])]+=1
for k in sorted(c,key=str): print(c[k],*k)
print("total",sum(c.values()))
