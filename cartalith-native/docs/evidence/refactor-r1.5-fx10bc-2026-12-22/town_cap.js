// V8's answer for the town rotation sites: the reference's own _umTerrainOrient, _umRouteEnds and _umPrimaryPaths over
// 400 made-up places. Run from the repository root: node town_cap.js "reference/Cartalith Gen1 v2.10.html"
const fs=require('fs'),src=fs.readFileSync(process.argv[2],'utf8');
const slice=n=>{const a=src.indexOf('function '+n+'(');if(a<0)throw n;let d=0,i=src.indexOf('{',src.indexOf(')',a));for(let k=i;;k++){if(src[k]=='{')d++;else if(src[k]=='}'&&--d==0)return src.slice(a,k+1);}};
const GW=64,GH=48;let field,flowField,civWays;const state={seaLevel:0.42,mapWidthKm:800},UME={SITE_WM:1700,SITE_HM:1250},riverFlowThresh=()=>1000;
eval(['_umPt','_umTerrainOrient','_umWayBearingFrom','_umRayBoxExit','_umRouteEnds','_umPrimaryPaths'].map(slice).join('\n')+`
let s=2026;const r=n=>{s=(Math.imul(s,1664525)+1013904223)>>>0;return (s>>>8)%n;};
let h=0xcbf29ce484222325n,n=0;const b=new DataView(new ArrayBuffer(8));const add=v=>{b.setFloat64(0,v);h=((h^b.getBigUint64(0))*0x100000001b3n)&0xffffffffffffffffn;n++;};
for(let t=0;t<400;t++){field=new Float32Array(GW*GH);flowField=new Float32Array(GW*GH);
 const coast=t%2===0,k=2+r(6);for(let i=0;i<GW*GH;i++){const wet=r(8)<k;field[i]=coast&&wet?0.25:0.75;flowField[i]=!coast&&wet?2000:0;}
 const p={x:10+r(40),y:10+r(28)};const o=_umTerrainOrient(p,coast?'coast':'river');add(o);
 civWays=[{pts:[[p.x,p.y],[p.x+1+r(9),p.y-r(9)],[p.x-r(9),p.y+12]].map(q=>_ptShape(q))}];
 for(const e of _umRouteEnds(p,1700,1250,o)){add(e.x);add(e.y);}
 for(const l of _umPrimaryPaths(p,o))for(const e of l){add(e.x);add(e.y);}}
console.log(n,'0x'+h.toString(16));`.replace('_ptShape(q)',"({x:q[0],y:q[1]})"));
