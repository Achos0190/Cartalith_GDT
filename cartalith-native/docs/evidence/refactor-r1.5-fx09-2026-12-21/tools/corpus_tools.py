"""Makes the FX-09a corpus: zips from the writers users have (Python, Explorer/Compress-Archive, bsdtar) and hostile ones."""
import zipfile, struct, subprocess, os, sys, io, zlib
out=sys.argv[1]; os.chdir(out)
os.makedirs('t/icons',exist_ok=True)
open('t/pack.json','w').write('{"a":1}'*50); open('t/icons/é_x.png','wb').write(os.urandom(3000)); open('t/empty.txt','w').close()
def mk(n,ents,**k):
    b=io.BytesIO()
    with zipfile.ZipFile(b,'w',**k) as z:
        for a,d,m in ents: z.writestr(zipfile.ZipInfo(a),d,compress_type=m)
    return bytearray(b.getvalue())
D,S=zipfile.ZIP_DEFLATED,zipfile.ZIP_STORED
def w(n,b): open(n,'wb').write(b)
body=b'hello world '*400
w('py_mixed.zip',mk('',[('a.json',body,D),('b.png',body,S),('dir/',b'',S),('é.txt',body,D)]))
w('py_bz2.zip',mk('',[('a.json',body,zipfile.ZIP_BZIP2)])); w('py_lzma.zip',mk('',[('a.json',body,zipfile.ZIP_LZMA)]))
with zipfile.ZipFile('py_stream_zip64.zip','w',D) as z:
    with z.open('big.bin','w',force_zip64=True) as f: f.write(body)
class NS(io.RawIOBase):
    def __init__(s): s.b=bytearray()
    def writable(s): return True
    def write(s,d): s.b+=bytes(d); return len(d)
ns=NS()
with zipfile.ZipFile(ns,'w',D) as z: z.writestr('dd.json',body); z.writestr('dd2.json',body)
w('py_datadescriptor.zip',ns.b)
subprocess.run(['powershell','-NoProfile','-Command','Compress-Archive -Force -Path t/* -DestinationPath explorerlike.zip'],check=True)
subprocess.run([r'C:\Windows\System32\tar.exe','-a','-cf','bsdtar.zip','-C','t','.'],check=True)
for exe in (r'C:\Program Files\7-Zip\7z.exe',):
    if os.path.exists(exe): subprocess.run([exe,'a','sevenzip.zip','t'],check=True,stdout=subprocess.DEVNULL)
# hostile: what was refused must stay refused
w('hostile_traversal.zip',mk('',[('../evil.png',b'x',S),('/etc/passwd',b'x',S),('C:/x.png',b'x',S),('a\\..\\b.png',b'x',D)]))
b=mk('',[('dup',b'first',S),('dup',b'second',S)]); w('hostile_duplicate.zip',b)
def cd(b): return b.rfind(b'PK\x01\x02')
b=mk('',[('a.json',body,D)]); c=cd(b); o=bytearray(b)
struct.pack_into('<I',o,c+24,10); w('hostile_declared_small.zip',o)          # real size over the declared one
o=bytearray(b); struct.pack_into('<I',o,c+24,0x7fff0000); w('hostile_declared_large.zip',o)
o=bytearray(b); struct.pack_into('<I',o,c+16,1); w('hostile_badcrc.zip',o)
o=bytearray(b); struct.pack_into('<I',o,c+20,0x7fffffff); w('hostile_csize_over.zip',o)
o=bytearray(b); struct.pack_into('<H',o,c+10,97); struct.pack_into('<H',o,8,97); w('hostile_method97.zip',o)
o=bytearray(b); struct.pack_into('<H',o,c+8,1); struct.pack_into('<H',o,6,1); w('hostile_encrypted.zip',o)
o=bytearray(b); o[30:36]=b'z.json'; w('hostile_localname.zip',o)
w('hostile_truncated.zip',b[:len(b)//2]); w('hostile_nocd.zip',b[:c]); w('hostile_empty.zip',b''); w('hostile_text.zip',b'not a zip'*20)
w('hostile_prefix_junk.zip',b'JUNK'*100+bytes(b)); w('hostile_suffix_junk.zip',bytes(b)+b'JUNK'*100)
b=mk('',[('a.json',body,S)]); o=bytearray(b); o[60]^=1; w('hostile_flipped_byte.zip',o)
w('zero_entries.zip',mk('',[]))
