// The checker's own arguments for js_tanh and js_pow(2, x): bits of node's answers. node m.js > node.txt
const b=new BigUint64Array(1), d=new Float64Array(b.buffer); const bits=v=>{d[0]=v;return b[0].toString(16).padStart(16,'0')}; const from=u=>{b[0]=u;return d[0]};
let s=0x9e3779b97f4a7c15n; const M=(1n<<64n)-1n; const next=()=>{s=(s+0x9e3779b97f4a7c15n)&M;let z=s;z=((z^(z>>30n))*0xbf58476d1ce4e5b9n)&M;z=((z^(z>>27n))*0x94d049bb133111ebn)&M;return z^(z>>31n)};
const u=()=>Number(next()>>11n)/9007199254740992; const T=[],P=[];
const edge=[0,-0,1,-1,NaN,Infinity,-Infinity,5e-324,-5e-324,2.2250738585072014e-308,1.7976931348623157e308,-1.7976931348623157e308];
for(const c of [2**-28,2**-54,2**-55,0.17328679513998632,0.34657359027997264,0.5198603854199589,1,1.0397207708399179,22,19.061547465398498,355,709.782712893384,354.8]) for(let k=-6n;k<=6n;k++){d[0]=c;const v=from(b[0]+k);edge.push(v,-v)}
T.push(...edge);P.push(...edge);
for(const c of [1024,-1022,-1074,-1075,1023,-1023,52,53,0.5,31,63]) for(let k=-6n;k<=6n;k++){d[0]=Math.abs(c);let v=from(b[0]+k);P.push(c<0?-v:v)}
for(let i=-1080;i<=1030;i++)P.push(i,i+0.5);
for(let i=0;i<150000;i++){T.push((u()*2-1)*24,(u()*2-1)*2,(u()<0.5?-1:1)*2**(-60+u()*66));P.push((u()*2-1)*1100,(u()*2-1)*12,(u()<0.5?-1:1)*2**(-60+u()*70))}
const out=[];for(const x of T)out.push('t '+bits(x)+' '+bits(Math.tanh(x)));for(const x of P)out.push('p '+bits(x)+' '+bits(Math.pow(2,x)));console.log(out.join('\n'));
