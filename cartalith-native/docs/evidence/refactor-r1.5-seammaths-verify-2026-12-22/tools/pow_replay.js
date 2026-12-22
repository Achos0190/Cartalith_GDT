// node [--no-use-std-math-pow] pow_replay.js <args file>: compares js_pow's answers on captured arguments with this node's Math.pow, by calling line.
const fs=require('fs'); const dv=new DataView(new ArrayBuffer(8)); const f=h=>{dv.setBigUint64(0,BigInt('0x'+h));return dv.getFloat64(0)};
const S=new Map(); let seen=new Set(), n=0, bad=0, stdbad=0, f32=0;
for(const l of fs.readFileSync(process.argv[2],'utf8').split('\n')){ if(!l||seen.has(l)) continue; seen.add(l);
 const [at,x,y,j,s]=l.split(' '); const v=Math.pow(f(x),f(y)); const same=(a,b)=>Object.is(a,b); const r=S.get(at)||[0,0,0,0]; r[0]++; n++;
 if(!same(v,f(j))){r[1]++;bad++; if(Math.fround(v)!==Math.fround(f(j))){r[3]++;f32++}} if(!same(v,f(s))){r[2]++;stdbad++} S.set(at,r); }
for(const [k,r] of [...S].sort()) console.log(k.replace(/.*crates\//,''),'args',r[0],'| js_pow differs',r[1],'| std differs',r[2],'| js_pow differs as f32',r[3]);
console.log('TOTAL',n,'js_pow differs',bad,'std differs',stdbad,'as f32',f32);
