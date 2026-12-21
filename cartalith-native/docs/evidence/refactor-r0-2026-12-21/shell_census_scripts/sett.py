from common import *
import collections, json
t=read('shell/dcc_settings.gd')
fn=re.findall(r'^static func (\w+)\s*\(([^)]*)\)',t,re.M)
print('static funcs',len(fn))
sets=[n for n,a in fn if re.match(r'(set_|remember|forget|clear|reset|save|write|add_|remove_|toggle|put_|store_|record|mark)',n)]
print('writer-ish by name',len(sets))
# real writers: funcs that call _set/_put/set_value
body={}
parts=re.split(r'(?m)^(?=static func |func )',t)
for b in parts:
    m=re.match(r'(?:static )?func (\w+)',b)
    if m: body[m.group(1)]=b
writers=[n for n,b in body.items() if re.search(r'_cfg\.set_value|\b_write\(|_save\(|\b_set\(',b)]
print('funcs touching set_value/_write/_save/_set:',len(writers))
print(writers[:200])
sections=collections.Counter(re.findall(r'(?:get_value|set_value)\(\s*"([^"]+)"',t))
print(len(sections),'sections',dict(sections))
print(re.findall(r'^const (?:PATH|CONFIG|SETTINGS)\w*\s*:?=\s*[^\n]+',t,re.M))
