import sys,zipfile,struct,zstandard,json
sys.path.insert(0,'C:/cw/pile/cartalith-native/docs/evidence/refactor-r1.5-volcano-golive-2026-12-27/tools')
raw=open(sys.argv[1],'rb').read(); z=zipfile.ZipFile(sys.argv[1])
def read(n):
    i=z.getinfo(n)
    if i.compress_type!=93: return z.read(n)
    a,b=struct.unpack('<HH',raw[i.header_offset+26:i.header_offset+30]); at=i.header_offset+30+a+b
    return zstandard.ZstdDecompressor().decompress(raw[at:at+i.compress_size],max_output_size=i.file_size)
for i in z.infolist(): print(i.filename,i.file_size)
for n in sys.argv[2:]: print(n, read(n)[:1200])
