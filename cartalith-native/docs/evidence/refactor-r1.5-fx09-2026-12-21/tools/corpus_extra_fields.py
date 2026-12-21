"""FX-09a corpus part 2: the same one-entry archive with each extra field old tools write, well-formed and malformed, in the local or central header."""
import struct, zlib, sys, os
os.chdir(sys.argv[1])
d=b'hello world '*400; c=zlib.compressobj(9,8,-15); z=c.compress(d)+c.flush(); crc=zlib.crc32(d)
def build(lx,cx,name=b'a.json',flags=0,date=0x21,madeby=20,ver=20,comment=b''):
    l=struct.pack('<IHHHHHIIIHH',0x04034b50,ver,flags,8,0,date,crc,len(z),len(d),len(name),len(lx))+name+lx+z
    e=struct.pack('<IHHHHHHIIIHHHHHII',0x02014b50,madeby,ver,flags,8,0,date,crc,len(z),len(d),len(name),len(cx),len(comment),0,0,0,0)+name+cx+comment
    return l+e+struct.pack('<IHHHHIIH',0x06054b50,0,0,1,1,len(e),len(l),0)
def x(i,b): return struct.pack('<HH',i,len(b))+b
T=struct.pack('<I',1700000000)
up=lambda n,ok=True: x(0x7075,b'\1'+struct.pack('<I',zlib.crc32(b'a.json') if ok else 5)+n)
cases={
 'ut_l13f1':(x(0x5455,b'\1'+T*3),x(0x5455,b'\1'+T)), 'ut_l9f3':(x(0x5455,b'\3'+T*2),x(0x5455,b'\3'+T)), 'ut_l13f7':(x(0x5455,b'\7'+T*3),x(0x5455,b'\7'+T)),
 'ut_c13f1':(b'',x(0x5455,b'\1'+T*3)), 'ut_c9f1':(b'',x(0x5455,b'\1'+T*2)), 'ut_c1f0':(b'',x(0x5455,b'\0')), 'ut_c5f0':(b'',x(0x5455,b'\0'+T)), 'ut_c0':(b'',x(0x5455,b'')), 'ut_badlen':(b'',x(0x5455,b'\1'+T[:2])),
 'ux':(x(0x7875,b'\1\4'+T+b'\4'+T),x(0x7875,b'\1\4'+T+b'\4'+T)), 'ux_old':(x(0x5855,T*3),x(0x5855,T*2)),
 'ntfs':(b'',x(0x000a,b'\0'*4+struct.pack('<HH',1,24)+b'\1'*24)), 'ntfs_bad':(b'',x(0x000a,b'\0'*5)), 'ntfs_tag2':(b'',x(0x000a,b'\0'*4+struct.pack('<HH',2,4)+b'\1'*4)),
 'z64_unneeded':(b'',x(1,struct.pack('<QQ',len(d),len(z)))), 'z64_short':(b'',x(1,b'\0'*4)), 'z64_empty':(b'',x(1,b'')),
 'upath_same':(up(b'a.json'),up(b'a.json')), 'upath_other':(up(b'b.json'),up(b'b.json')), 'upath_badcrc':(up(b'b.json',False),up(b'b.json',False)), 'upath_traversal':(b'',up(b'../a.json')), 'upath_dup':(b'',up(b'a.json')*2),
 'ucomment':(b'',x(0x6375,b'\1'+struct.pack('<I',0)+b'hi')),
 'jar_cafe':(x(0xcafe,b''),x(0xcafe,b'')), 'unknown':(b'',x(0x9999,b'zz')), 'trunc':(b'',b'\x99\x99\x10\0ab'), 'pad3':(b'\0\0\0',b'\0\0\0'), 'android_pad':(b'\0'*7,b''),
}
for k,(l,cx) in cases.items(): open(f'extra_{k}.zip','wb').write(build(l,cx))
for k,a in {'date0':dict(date=0),'date_bad':dict(date=0xffff),'backslash':dict(name=b'icons\\a.png'),'cp437':dict(name=b'\x82.json'),'utf8flag':dict(name='é.json'.encode(),flags=0x800),'utf8noflag':dict(name='é.json'.encode()),'unixmade':dict(madeby=0x031e),'ver63':dict(ver=63),'ver0':dict(ver=0,madeby=0),'badutf8flag':dict(name=b'\x82.json',flags=0x800),'nul':dict(name=b'a\0.json'),'comment':dict(comment=b'\x82c')}.items(): open(f'hdr_{k}.zip','wb').write(build(b'',b'',**a))
