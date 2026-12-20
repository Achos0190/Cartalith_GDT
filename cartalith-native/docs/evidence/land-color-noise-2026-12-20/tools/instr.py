import sys
p=sys.argv[1]
s=open(p,newline='').read()
old="""fn corners(xi: i32, yi: i32, s: i32) -> [f64; 4] {
    let slot = corner_slot(xi, yi, s);""".replace('\n','\r\n')
new="""fn corners(xi: i32, yi: i32, s: i32) -> [f64; 4] {
    PROF_TMP.with(|p| p.borrow_mut().note(xi, yi, s));
    let slot = corner_slot(xi, yi, s);""".replace('\n','\r\n')
assert s.count(old)==1
s=s.replace(old,new)
s+='''
// TEMPORARY PROFILING (land_color lane, removed before the A/B)
pub struct ProfTmp { pub per_seed: std::collections::HashMap<i32, [u64; 6]>, sh64: Vec<Option<(i32,i32,i32)>>, sh256: Vec<Option<(i32,i32,i32)>>, sh1024: Vec<Option<(i32,i32,i32)>>, last: std::collections::HashMap<i32,(i32,i32)> }
impl ProfTmp {
    fn note(&mut self, xi: i32, yi: i32, s: i32) {
        if self.sh64.is_empty() { self.sh64 = vec![None; 64]; self.sh256 = vec![None; 256]; self.sh1024 = vec![None; 1024]; }
        let k = Some((xi, yi, s));
        let mix = ((xi as u32).wrapping_mul(0x9E37_79B1) ^ (yi as u32).wrapping_mul(0x85EB_CA77) ^ (s as u32).wrapping_mul(0xC2B2_AE3D)) as usize;
        let e = self.per_seed.entry(s).or_insert([0; 6]);
        e[0] += 1;
        let i64_ = (mix >> 26) & 63; if self.sh64[i64_] == k { e[1] += 1 } else { self.sh64[i64_] = k }
        let i256 = (mix >> 24) & 255; if self.sh256[i256] == k { e[2] += 1 } else { self.sh256[i256] = k }
        let i1024 = (mix >> 22) & 1023; if self.sh1024[i1024] == k { e[3] += 1 } else { self.sh1024[i1024] = k }
        let l = self.last.entry(s).or_insert((i32::MIN, i32::MIN));
        if *l == (xi, yi) { e[4] += 1 } else { *l = (xi, yi) }
    }
}
thread_local! { pub static PROF_TMP: std::cell::RefCell<ProfTmp> = std::cell::RefCell::new(ProfTmp { per_seed: Default::default(), sh64: vec![], sh256: vec![], sh1024: vec![], last: Default::default() }); }
pub fn prof_tmp_take() -> Vec<(i32, [u64; 6])> { PROF_TMP.with(|p| { let mut p = p.borrow_mut(); let mut v: Vec<_> = p.per_seed.drain().collect(); v.sort(); p.last.clear(); v }) }
'''.replace('\n','\r\n')
open(p,'w',newline='').write(s)
