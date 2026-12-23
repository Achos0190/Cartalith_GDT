"""C-9 verifier: wires the throw-away measuring modules into cartalith-godot's lib as test modules, builds the quick-profile test exe, restores lib.rs in `finally`.
usage: wire_c9v.py <workspace> <out.exe> [dig]   ('dig' wires only c9v_common + c9v_dig, which builds on the base too)"""
import os, re, shutil, subprocess, sys
W, OUT = sys.argv[1] + '/', sys.argv[2]; dig = len(sys.argv) > 3
H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); G = W + 'crates/cartalith-godot/src/lib.rs'
orig = open(G, 'rb').read()
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    mods = ['c9v_common', 'c9v_dig'] if dig else ['c9v_common', 'c9v_dig', 'c9v']
    add = ''.join(f'\n#[cfg(test)]\n#[path = "{H}/{m}.rs"]\nmod {m};\n' for m in mods)
    open(G, 'ab').write(add.encode())
    r = subprocess.run(['cargo', 'test', '-j', '3', *Q, '-p', 'cartalith-godot', '--lib', '--no-run'], cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:7000] or r.stderr[-2500:]); sys.exit(1)
    exe = re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)[1]
    shutil.copy2(exe if os.path.isabs(exe) else W + exe, OUT); print('built', OUT)
finally:
    open(G, 'wb').write(orig)
