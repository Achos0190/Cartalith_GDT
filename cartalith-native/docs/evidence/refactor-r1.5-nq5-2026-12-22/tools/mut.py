"""NQ-5 mutants: exact literal, occurs once, BUILD_ERROR kept apart from SURVIVED, file restored in finally. Runs in its own copy of the crates."""
import subprocess,hashlib,os,re,sys
R=sys.argv[1]; os.environ.update(CARGO_TARGET_DIR=sys.argv[2],CARGO_BUILD_JOBS='3')
P=R+'/crates/cartalith-io/src/project.rs'; L=R+'/crates/cartalith-io/src/lib.rs'; Q=R+'/crates/cartalith-io/src/repair.rs'; A=R+'/crates/cartalith-assets/src/archive.rs'; I=R+'/crates/cartalith-assets/src/pack_import.rs'
CRC='_with_options({}, zip::read::ZipReadOptions::new().ignore_crc32(true))'
def run():
    p=subprocess.run(['cargo','test','--locked','--no-fail-fast','-q','-p','cartalith-io','-p','cartalith-assets','--lib'],cwd=R,capture_output=True,text=True,encoding='utf8',errors='replace'); o=p.stdout+p.stderr
    r=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed',o)
    return 'could not compile' in o or 'error: no matching' in o, sorted(set(re.findall(r'^    (\S+::\S+)$',o,re.M))), sum(int(y) for _,y in r), re.findall(r'memory allocation of \d+ bytes failed|capacity overflow',o), p.returncode
M=[('1 wrong CRC accepted, tree and flat manifest',P,'match archive.by_name(name) {','match archive.by_name'+CRC.format('name')+' {'),
('1 wrong CRC accepted, flat rasters',L,'archive.by_name(name)','archive.by_name'+CRC.format('name')),
('1 wrong CRC accepted, pack reader',A,'let mut entry = archive.by_index(i)?;','let mut entry = archive.by_index'+CRC.format('i')+'?;'),
('1 wrong CRC accepted, limited pack reader',I,'let entry = archive.by_index(i).map_err','let entry = archive.by_index'+CRC.format('i')+'.map_err'),
('1 non-ASCII carried names dropped',P,'e.name().ok().map(|n| n.into_owned())','e.name().ok().filter(|n| n.is_ascii()).map(|n| n.into_owned())'),
('2 declared size reserved whole',P,'buf.try_reserve_exact(declared.min(MAX_RESERVE) as usize)?;','buf.reserve_exact(declared as usize);'),
('2 spare room kept',P,'        buf.shrink_to_fit();\n',''),
('2 pack size reserved whole',A,'        let mut buf = Vec::new();\n        entry.read_to_end','        let mut buf = Vec::with_capacity(entry.size() as usize);\n        entry.read_to_end'),
('2 grid product unchecked',P,'.checked_mul(gh)\n        .filter(|n| n.checked_mul(4).is_some())','.checked_mul(gh)\n        .filter(|_| true)'),
('2 flat grid not held to the heights',L,'if gw.checked_mul(gh) != Some(heightmap.len()) {','if false {'),
('4 infinity taken for a height',Q,'.filter(|(_, h)| !h.is_finite()).map(|(i, _)| i)','.filter(|(_, h)| h.is_nan()).map(|(i, _)| i)'),
('4 seam not joined',Q,'_ if world =>','_ if world && false =>'),
('4 seam joined on a region',Q,'_ if world =>','_ if world || true =>'),
('4 corners not neighbours',Q,'[(-1i32, -1i32), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)]','[(0, -1i32), (-1i32, 0), (1, 0), (0, 1)]'),
('4 only the rim filled',Q,'        ring = next;','        ring = Vec::new(); let _ = next;'),
('4 no usable height accepted',Q,'if damaged.len() == heights.len() {','if false {'),
('4 sound field copied',Q,'    if damaged.is_empty() {\n        return Ok(None);\n    }\n',''),
('4 other rasters not reported',Q,'.filter(|&(_, cells)| cells > 0)','.filter(|&(_, cells)| cells > usize::MAX - 1)'),
('4 rock contact called damage',Q,'.filter(|(path, _)| !GEOLOGY_RASTERS.contains(&path.as_str()))','.filter(|(path, _)| !path.is_empty())'),
('4 damaged tiles kept',Q,'data.lod_tiles.take().is_some()','data.lod_tiles.is_some()'),
('4 repair silent',Q,'data.warnings.insert(0, format!("{cells} in the height map','data.warnings.push(format!("{cells} in the height map'),
('4 repair not applied',Q,'        data.save.fields.heightmap = Arc::new(heights);\n','        let _ = Arc::new(heights);\n')]
print('CONTROL',run(),flush=True)
for n,p,a,b in M:
    s=open(p,encoding='utf8',newline='').read(); nl='\r\n' in s; a,b=[x.replace('\n','\r\n') if nl else x for x in(a,b)]; assert s.count(a)==1,(n,s.count(a))
    try:
        open(p,'w',encoding='utf8',newline='').write(s.replace(a,b)); be,f,bad,mem,rc=run()
        print(n,'|','BUILD_ERROR' if be else 'KILLED' if rc else 'SURVIVED','|',', '.join(x.split('::')[-1] for x in f) or mem,flush=True)
    finally: open(p,'w',encoding='utf8',newline='').write(s)
    assert open(p,encoding='utf8',newline='').read()==s
print('CONTROL',run(),flush=True)
