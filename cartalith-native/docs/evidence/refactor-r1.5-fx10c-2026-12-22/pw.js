let s=12345;const r=(a,b)=>{s=(Math.imul(s,1664525)+1013904223)>>>0;let h=s;s=(Math.imul(s,1664525)+1013904223)>>>0;return a+(b-a)*((h*2097152+(s>>>11))/9007199254740992)};
const o=[];const E=[0.15,0.25,0.4,0.45,0.5,0.7,0.75,0.8,0.85,1.1,1.5,1.6,1.8,2.2,3,-0.22,-0.25,-0.5,-2];
for(let k=0;k<60000;k++){const a=r(0,5),e=E[k%E.length];o.push(0,a,e,Math.pow(a,e));const A=Math.fround(10**r(0,6)),m=[0.4,0.45,0.5][k%3];o.push(1,A,m,Math.pow(A,m));const x=r(-4,4);o.push(2,10,x,Math.pow(10,x));
 const b=1+r(1,3)*r(0,1),d=-Math.abs(Math.log(r(0.5,2)));o.push(4,b,d,Math.pow(b,d));const t=r(0,89)*Math.PI/180;o.push(10,t,0,Math.tan(t));const l=10**r(-3,4.6);o.push(20,l,0,Math.log2(l));const q=r(-40,40);o.push(30,q,2,Math.pow(q,2));o.push(31,q,3,Math.pow(q,3));}
for(let p=1;p<=40000;p++)o.push(3,p/3000,0.4,Math.pow(p/3000,0.4));for(let p=1;p<=20000;p++)o.push(21,p,0,Math.log2(p));
process.stdout.write(Buffer.from(Float64Array.from(o).buffer));
