let s=12345;const u=()=>{s=(Math.imul(s,1664525)+1013904223)>>>0;let h=s;s=(Math.imul(s,1664525)+1013904223)>>>0;return (h*2097152+(s>>>11))/9007199254740992};const r=(a,b)=>a+(b-a)*u();
const o=[];const P=(f,x,y)=>o.push(f,x,y,Math.pow(x,y)),T=(f,x)=>o.push(f,x,0,Math.tan(x)),G=(f,x)=>o.push(f,x,0,Math.log2(x));
const E=[0.15,0.25,0.4,0.45,0.5,0.7,0.75,0.8,0.85,1.1,1.5,1.6,1.8,2.2,3,-0.22,-0.25,-0.5,-2,2/3];
for(let k=0;k<100000;k++){P(0,r(0,5),E[k%E.length]);P(1,10**r(-300,300),r(-3,3));P(2,10,r(-320,308));P(3,r(-50,50),Math.round(r(-40,40)));P(4,1+r(-1e-6,1e-6),r(-1e12,1e12));T(10,r(-1.6,1.6));T(11,r(-8e5,8e5));T(12,10**r(-20,0));G(20,10**r(-323,308));G(21,1+r(-1e-3,1e-3));}
const X=[0,-0,1,-1,2,-2,.5,-.5,3,-3,Infinity,-Infinity,NaN,5e-324,-5e-324,1e-310,1.7976931348623157e308,4294967296,-4294967296,1e300,0.9999999999999999,1.0000000000000002];
for(const x of X){for(const y of X)P(5,x,y);T(13,x>8e5||x<-8e5?0.1:x);G(22,x);}for(let k=-1074;k<1024;k++)G(23,2**k);
for(let k=1;k<=65536;k++)G(24,k);
process.stdout.write(Buffer.from(Float64Array.from(o).buffer));
