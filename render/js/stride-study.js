// A controlled comparison on an unoccupied strip of the march terrain.
// Both lanes use the regular renderer and distance clock. No replay edits.
import { cam, project, setProjection, resizeViewport } from './camera.js';
import { groundZ } from './scene.js';
import { FIG, pushFigure } from './figures.js';
import { GAITS } from './sprites.js';
import { J } from './locomotion.js';
import { soleHeight } from './stride.js';
import { clamp } from './math.js';

const enabled=new URLSearchParams(location.search).get('stride')==='1';
let draw;

export function strideStudy(dt,render) {
  if (!enabled) return false;
  draw ??= mount();
  draw(dt,render);
  return true;
}

function mount() {
  const host=document.createElement('section');
  host.id='strideLab';
  host.innerHTML=`
    <canvas></canvas>
    <header><div><small>VERA BELLA &nbsp; / &nbsp; MOTION STUDY</small><h1>Infantry in motion</h1></div>
      <a href="?scene=drill-march-us&seed=1&camera=close&sel=1&follow=1&play=1">Live march ↗</a>
    </header>
    <div class="lanes"><span>Original gait</span><span>Fitted gait</span></div>
    <footer>
      <div class="options">
        <div><button data-gait="walk">Walk</button><button data-gait="run">Run</button></div>
        <div><button data-angle="0">Profile</button><button data-angle="0.8">Oblique</button><button data-angle="top">Above</button></div>
        <button id="joints">Legs &amp; contacts</button>
        <button id="squad">Squad</button>
      </div>
      <div class="scrub"><button id="go">Pause</button>
        <input type="range" min="0" max="1000" value="0" aria-label="Stride phase">
        <output></output>
        <select aria-label="Playback speed"><option value=".25">¼×</option><option value=".5" selected>½×</option><option value="1">1×</option></select>
      </div>
      <p><span>Same speed and equipment · Fitted from OpenSim walking and running trials</span>
        <span>Drag to orbit · Space to pause · ← → to step</span></p>
    </footer>`;
  document.body.classList.add('noui','field');
  document.body.append(host);
  document.title='Infantry in motion · Vera Bella';
  setProjection(true);
  const q=s=>host.querySelector(s);
  const slot=Math.max(0,FIG.slots.findIndex(s=>s.W.kind===0 && !s.crew));
  const ink=q('canvas'), ctx=ink.getContext('2d'), scrub=q('input');
  let gait='run', phase=.54, distance=0, rate=.5, yaw=0, tilt=.32;
  let squad=false, legs=false, drag=null, running=!matchMedia('(prefers-reduced-motion: reduce)').matches;
  function controls() {
    q('#go').textContent=running?'Pause':'Play';
    for(const b of host.querySelectorAll('button[data-gait]'))
      b.setAttribute('aria-pressed',b.dataset.gait===gait);
    for(const b of host.querySelectorAll('button[data-angle]'))
      b.setAttribute('aria-pressed',b.dataset.angle==='top'?tilt===1.45:tilt===.32 && yaw===+b.dataset.angle);
    q('#joints').setAttribute('aria-pressed',legs);
    q('#squad').setAttribute('aria-pressed',squad);
    q('.lanes').hidden=squad;
  }
  function seek(p) {
    running=false;
    distance+=(p-phase)*GAITS[gait][0];
    phase=p;
    controls();
  }
  q('#go').onclick=()=>{running=!running;controls();};
  q('select').onchange=e=>{rate=+e.target.value;};
  scrub.oninput=()=>seek(+scrub.value/1000);
  scrub.onpointerdown=()=>seek(phase);
  host.onclick=e=>{
    const {angle,gait:mode}=e.target.dataset;
    if(mode) gait=mode;
    if(angle) { yaw=+angle||0; tilt=angle==='top'?1.45:.32; }
    if(e.target===q('#squad')) squad=!squad;
    if(e.target===q('#joints')) legs=!legs;
    controls();
  };
  window.addEventListener('keydown',e=>{
    e.stopImmediatePropagation();
    if(e.target.matches('select') || (e.target.matches('button,a') && e.key==='Enter')) return;
    if(e.key===' ') q('#go').click();
    else if(e.key==='ArrowLeft'||e.key==='ArrowRight') seek(clamp(phase+(e.key==='ArrowLeft'?-1:1)/32,0,1));
    else return;
    e.preventDefault();
  },true);
  ink.onpointerdown=e=>{ink.setPointerCapture(e.pointerId);drag=[e.clientX,e.clientY,yaw,tilt];};
  ink.onlostpointercapture=()=>{drag=null;};
  ink.onpointermove=e=>{
    if(!drag) return;
    yaw=drag[2]+(e.clientX-drag[0])*.009;
    tilt=clamp(drag[3]+(e.clientY-drag[1])*.006,.31,1.52);
    controls();
  };
  controls();
  const line=(a,b,color,width)=>{
    ctx.strokeStyle=color; ctx.lineWidth=width;
    ctx.beginPath();ctx.moveTo(...a);ctx.lineTo(...b);ctx.stroke();
  };
  function skeleton(d,x,y,z) {
    const point=j=>project(x-d[3*j+1],y+d[3*j],z+d[3*j+2]);
    for(let i=0;i<2;i++) {
      const color=i?'#ffd381':'#8ff0e3';
      const chain=[J.hipL,J.kneeL,J.footL,J.toeL].map(j=>point(j+i));
      for(let j=1;j<chain.length;j++){
        line(chain[j-1],chain[j],'#09181caa',5);
        line(chain[j-1],chain[j],color,2);
      }
      for(const [a,b] of chain) {
        ctx.fillStyle=color;ctx.beginPath();ctx.arc(a,b,3,0,7);ctx.fill();
      }
      const f=3*(J.footL+i), t=3*(J.toeL+i);
      const pitch=Math.atan2(d[t+2]-d[f+2],d[t]-d[f]);
      const s=Math.sin(pitch), c=Math.cos(pitch);
      if(d[f+2]-soleHeight(s,c)<.012) {
        const [px,py]=project(x-d[f+1],y+d[f]+(s>0?-.06:.17)*c+.055*s,z);
        line([px-12,py],[px+12,py],color,5);
      }
    }
  }
  return (dt,render)=>{
    const stride=GAITS[gait][0];
    if(running){
      const step=dt*rate*(gait==='run'?3.22:1.33);
      phase=(phase+step/stride)%1;
      distance+=step;
    }
    const W=innerWidth,H=innerHeight,dpr=Math.min(devicePixelRatio,2);
    if (ink.width!==Math.round(W*dpr)||ink.height!==Math.round(H*dpr)){
      ink.width=Math.round(W*dpr);ink.height=Math.round(H*dpr);
      ctx.setTransform(dpr,0,0,dpr,0,0);
    }
    ctx.clearRect(0,0,W,H);
    resizeViewport(W,H);
    const top=q('.lanes').getBoundingClientRect().bottom||q('header').offsetHeight;
    const bottom=q('footer').getBoundingClientRect().top;
    const zoom=Math.max(12,Math.min(W/(squad?17:4.1),(bottom-top)/(squad?12:2.42)));
    const offset=(.5*(bottom+top-H))/zoom;
    const a=Math.PI/2+yaw, c=Math.cos(a),s=Math.sin(a);
    const x=150,y=640+distance%6800;
    Object.assign(cam,{tx:x-s*offset*Math.sin(tilt),ty:y+c*offset*Math.sin(tilt),
      yaw:a,yawTarget:a,tilt:squad?Math.max(.72,tilt):tilt,zoom,zoomT:zoom,
      lift:offset*Math.cos(tilt),follow:-1,followVeh:-1,shot:null,close:null});
    const gap=W*.24/zoom;
    render(()=>{
      for(let i=0;i<(squad?10:2);i++){
        const side=squad?(i%5-2)*2.75:(i?gap:-gap);
        const depth=squad?(i<5?-1:1)*1.8:0;
        const px=x+c*side-s*depth, py=y+s*side+c*depth, z=groundZ(px,py);
        const anim=(!squad&&!i?'classic-':'')+gait+'0';
        pushFigure(slot,px,py,z,Math.PI/2,1,1,anim,phase+(squad ? .38197*i:0),0,0,-1,1);
        if(legs) {
          const bucket=FIG.list[slot+(cam.zoom>48?FIG.slots.length:0)];
          const row=bucket?.at(-1)??FIG.list[slot]?.at(-1)??FIG.list[slot+FIG.slots.length]?.at(-1);
          if(row) skeleton(row[0],px,py,z);
        }
      }
    });
    scrub.value=Math.round(phase*1000);
    q('output').textContent=Math.round(phase*100)+'%';
  };
}
