// V8's answer for the sea-lane step cost: the reference's own _civSeaTimeEdgeCost on a 24 x 24 grid under a made-up wind.
// Run from the repository root: node sea_cap.js "reference/Cartalith Gen1 v2.10.html"
const fs=require('fs'),src=fs.readFileSync(process.argv[2],'utf8');
const brace=(a)=>{let d=0;for(let k=src.indexOf('{',a);;k++){if(src[k]=='{')d++;else if(src[k]=='}'&&--d==0)return src.slice(a,k+1);}};
const fn=n=>{const a=src.indexOf('function '+n+'(');if(a<0)throw n;let d=0,i=src.indexOf(')',a);const b=src.indexOf('{',i);let k=b;d=0;for(;;k++){if(src[k]=='{')d++;else if(src[k]=='}'&&--d==0)return src.slice(a,k+1);}};
const co=n=>{const a=src.indexOf('const '+n+'=');if(a<0)throw n;return src[src.indexOf('=',a)+1]=='{'?brace(a)+';':src.slice(a,src.indexOf(';',a)+1);};
const GW=24,GH=24;let W;const currentOceanField=()=>null,currentWindField=()=>W;
eval([co('JP_RIG'),co('JP_SHIP_RIG'),co('_CIV_LANE_REF_VESSEL'),co('_CIV_LANE_CURRENT_W'),co('_CIV_LANE_TACK_FLOOR'),fn('jpSailFactor'),fn('_jpCoarseIdx'),fn('_civSeaTimeEdgeCost')].join('\n')+`
let s=77;const r=n=>{s=(Math.imul(s,1664525)+1013904223)>>>0;return (s>>>8)%n;};
W={WW:24,WH:24,u:new Float32Array(576),v:new Float32Array(576)};for(let i=0;i<576;i++){W.u[i]=(r(2001)-1000)/64;W.v[i]=(r(2001)-1000)/64;}
const f=_civSeaTimeEdgeCost(24,24,1);let h=0xcbf29ce484222325n,n=0;const b=new DataView(new ArrayBuffer(8));
for(let y=1;y<23;y++)for(let x=1;x<23;x++)for(const [dx,dy] of [[1,0],[0,1],[1,1],[-1,1]]){const i=y*24+x;b.setFloat64(0,f(i,i+dy*24+dx,dx,dy));h=((h^b.getBigUint64(0))*0x100000001b3n)&0xffffffffffffffffn;n++;}
console.log(n,'0x'+h.toString(16));`);
