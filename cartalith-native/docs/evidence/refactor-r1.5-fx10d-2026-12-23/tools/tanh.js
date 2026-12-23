// FX-10d: Math.tanh of node on many arguments, as pairs of f64 on stdout; with "table" the rows of js_tanh's own test instead.
let s=12345;const u=()=>{s=(Math.imul(s,1664525)+1013904223)>>>0;let h=s;s=(Math.imul(s,1664525)+1013904223)>>>0;return (h*2097152+(s>>>11))/9007199254740992};const r=(a,b)=>a+(b-a)*u();
if(process.argv[2]=='table'){const b=x=>{const d=new DataView(new ArrayBuffer(8));d.setFloat64(0,x);return '0x'+d.getBigUint64(0).toString(16).padStart(16,'0')};
for(const x of [0,1e-9,1e-4,0.1,0.17,0.2554,0.3,0.45,0.52,0.6,0.77,0.95,1,1.1,1.37,1.9,2.5,4.3,7.7,12.9,19.6,21.9,22,400,Infinity])console.log(`            (${x===Infinity?'f64::INFINITY':Number.isInteger(x)?x+'.0':x}, ${b(Math.tanh(x))}),`);process.exit()}
const o=[];for(let k=0;k<100000;k++)for(const x of [r(-1.2,1.2),r(-25,25),10**r(-20,2)])o.push(x,Math.tanh(x));for(const x of [0,-0,Infinity,-Infinity,NaN,5e-324,22,1])o.push(x,Math.tanh(x));
process.stdout.write(Buffer.from(Float64Array.from(o).buffer));
