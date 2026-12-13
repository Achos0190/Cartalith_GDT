import sys
# usage: mut.py apply|restore <file> <old> <new>
mode, p = sys.argv[1], sys.argv[2]
bak = p + '.mutbak'
if mode == 'apply':
    old, new = sys.argv[3], sys.argv[4]
    raw = open(p, 'rb').read()
    s = raw.decode('utf-8')
    n = s.count(old)
    if n != 1:
        print('MUTANT_NOT_UNIQUE', n); sys.exit(3)
    open(bak, 'wb').write(raw)
    open(p, 'wb').write(s.replace(old, new).encode('utf-8'))
    print('applied')
else:
    import os
    open(p, 'wb').write(open(bak, 'rb').read()); os.remove(bak); print('restored')
