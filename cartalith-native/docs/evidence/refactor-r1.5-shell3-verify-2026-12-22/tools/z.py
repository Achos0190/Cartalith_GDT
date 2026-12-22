import sys,zipfile,zstandard
def rd(p):
    z=zipfile.ZipFile(p);o={}
    for i in z.infolist():
        z.fp.seek(i.header_offset);h=z.fp.read(30);n=int.from_bytes(h[26:28],'little')+int.from_bytes(h[28:30],'little')
        if i.compress_type==93:
            z.fp.seek(i.header_offset+30+n);o[i.filename]=zstandard.ZstdDecompressor().decompress(z.fp.read(i.compress_size),max_output_size=i.file_size)
        else:o[i.filename]=z.read(i)
    return o
if __name__=="__main__":
    a,b=rd(sys.argv[1]),rd(sys.argv[2])
    for k in sorted(set(a)|set(b)):
        if a.get(k)!=b.get(k): print(k,len(a.get(k,b'')),len(b.get(k,b'')))
    for m in sys.argv[3:]: print(m,"\n A",a.get(m,b'-')[:900],"\n B",b.get(m,b'-')[:900])
