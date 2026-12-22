"""FX-09: compares two archives' zip headers field by field (python zipfile), timestamps excluded; exits 1 on a difference."""
import zipfile, sys
def h(p): return [(i.filename,i.compress_type,i.CRC,i.file_size,i.compress_size,i.flag_bits,i.create_version,i.extract_version,i.create_system,i.external_attr,i.internal_attr,i.extra,i.comment,i.header_offset) for i in zipfile.ZipFile(p).infolist()]
bad=0
for n in ('populated','presub','legacy'):
    a,b=(h(f'{d}/{n}_resaved.ctl') for d in sys.argv[1:3]); ok=a==b and len(a)>0; bad|=not ok; print(n,len(a),'members','headers equal' if ok else [x for x in zip(a,b) if x[0]!=x[1]][:2])
sys.exit(bad)
