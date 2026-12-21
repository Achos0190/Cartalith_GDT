from common import *
from funcs import split_funcs
import collections, json
VIRT=set('''_ready _process _physics_process _draw _gui_input _input _unhandled_input _unhandled_key_input _shortcut_input _init _enter_tree _exit_tree _notification _get_drag_data _can_drop_data _drop_data _make_custom_tooltip _get_tooltip _has_point _to_string _get_minimum_size _get_property_list _get _set _validate_property _get_configuration_warnings _property_can_revert _property_get_revert _get_allowed_size_flags_horizontal _get_allowed_size_flags_vertical _parse_input_event _unhandled_key_event _get_line_syntax_highlighting _clear_highlighting_cache _update_cache _on_ready _structured_text_parser _get_rect _forward_3d_gui_input _is_capturing _draw_flow'''.split())
allgd=[p for p in files() if p.endswith('.gd')]
def strip(s): return '\n'.join(l for l in s.split('\n') if not l.lstrip().startswith('#'))
txt={p:strip(read(p)) for p in allgd}
tscn_txt=''
for p in files():
    if p.endswith('.tscn') or p.endswith('.tres'): tscn_txt+=read(p)+'\n'
tok=lambda s: collections.Counter(re.findall(r'\b\w+\b',s))
prod_tok=collections.Counter(); other_tok=collections.Counter()
for p,t in txt.items():
    c=tok(t)
    if cls(p)=='product': prod_tok.update(c)
    else: other_tok.update(c)
tscn_tok=tok(tscn_txt)
# also shaders / other text referencing? skip. also project.godot
res=[]
for p in allgd:
    if cls(p)!='product': continue
    for f in split_funcs(read(p)):
        n=f['name']
        if n in VIRT: continue
        pc=prod_tok[n]  # includes definition
        if pc<=1:
            where='nowhere' if (other_tok[n]==0 and tscn_tok[n]==0) else 'tests_only'
            res.append((p,n,f['start'],f['loc'],where,other_tok[n],tscn_tok[n]))
print('product funcs',sum(1 for p in allgd if cls(p)=='product'),'  candidates (name appears once in all product code):',len(res))
c=collections.Counter(r[4] for r in res); print(c)
print('LOC nowhere',sum(r[3] for r in res if r[4]=='nowhere'),'LOC tests_only',sum(r[3] for r in res if r[4]=='tests_only'))
json.dump(res,open('dead.json','w'))
byf=collections.Counter(r[0] for r in res if r[4]=='nowhere')
print(byf.most_common(15))
for r in sorted([r for r in res if r[4]=='nowhere'],key=lambda r:-r[3])[:40]: print(r[:5])
