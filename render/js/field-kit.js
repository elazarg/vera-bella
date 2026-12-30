// Close figure details, in metres in the same joint frames as figures.js.
// Soft bags have inset ends, rounded corners and unequal fullness at the
// top and bottom. The straps and closures are separate from the cloth.
const darken = (c,k) => c.map(x=>x*k);
const buckle = [.245,.23,.17], leather = [.134,.105,.078];
function pouch(B,a,b,length,t,height,u,w,width,depth,col,group,mat=6) {
  const radius = Math.min(.012,width*.23,depth*.35);
  const R = [[-.50,.67],[-.44,.94],[-.31,1],[.32,.98],[.47,.91],[.50,.65]].map(([y,k])=>{
    const ring=[];
    for(let i=0;i<4;i++) {
      const c=(i===0||i===3 ? 1 : -1)*(width/2-radius);
      const d=(i<2 ? 1 : -1)*(depth/2-radius);
      for(let j=0;j<=2;j++){
        const angle=(i+j/2)*Math.PI/2;
        ring.push({t,s:height*y,u:u+k*(c+radius*Math.cos(angle)),w:w+k*(d+radius*Math.sin(angle)),
          ax:t*length+height*y, col:darken(col,1-.06*Math.abs(y))});
      }
    }
    return ring;
  });
  for(const [idx,dir] of [[R.length-1,1],[0,-1]]) {
    const cap=R[idx].map(q=>({...q,u,w}));
    if(dir===-1) R.unshift(cap); else R.push(cap);
  }
  B.grid(R,a,b,mat,group);
}

export function webbing(B,J,{jac,kit,pack,ger,us,pk}) {
  const a=J.pelvis, b=J.chest;
  const bag=(t,h,u,w,x,z,c,g=0,m=6)=>pouch(B,a,b,.48,t,h,u,w,x,z,c,g,m);
  const strip=(lo,hi,u,w,width,thick,c,g=0,m=9)=>
    B.box(a,b,.48,[lo,0],[hi,0],u-width/2,u+width/2,w-thick/2,w+thick/2,c,m,g);
  const canvas=darken(kit,.84);
  const belt=ger ? leather : canvas;
  for(const side of [-1,1]) {
    // Bloused shirt, breast pockets, web belt and fasteners.
    bag(.693,.122,side*.083,-.109,.115,.034,darken(jac,.94),0,7);
    bag(.79,.046,side*.083,-.125,.111,.016,darken(jac,1.04),0,7);
    strip(.749,.773,side*.083,-.133,.013,.007,buckle);
    for(let i=0;i<2;i++){
      const u=side*(.058+i*.067), w=-.151+i*.033;
      bag(.166,.116,u,w,.063,.078,darken(belt,.79+i*.12));
      bag(.226,.049,u,w-.026,.067,.039,belt);
      strip(.16,.232,u,w-.046,.018,.007,belt);
      strip(.164,.184,u,w-.051,.012,.006,buckle);
    }
    // Shoulder harness passes over the collar and down both sides.
    for(const dir of [-1,1]){
      const shape=[[.235,.095,.145],[.45,.101,.116],[.69,.105,.123],[.88,.114,.106],
        [1,.129,.091],[1.1,.12,.074],[1.14,.113,.024],[1.13,.112,0]];
      const web = shape.map(([t,u,w])=>[-1,1].map(q=>({
        t,s:0,u:side*(u+q*.020),w:dir*w,ax:t*.48,col:belt
      })));
      B.grid(web,a,b,9,0);
      for(const t of [.464,.5,.852]) strip(t,t+.015,side*(t>.7?.11:.1),dir*.122,.047,.011,buckle);
    }
    if(us) bag(.12,.127,side*.175,.002,.085,.111,darken(kit,.83));
  }
  strip(.055,.177,0,-.146,.073,.013,buckle);
  for(let j=0;j<6;j++) strip(.28+j*.116,.303+j*.116,0,-.131,.012,.008,darken(jac,.6));
  if(pk<=0) return;
  bag(.628,.335,0,.175,.315,.172,darken(pack,.92),pk);
  bag(.786,.139,0,.248,.32,.068,pack,pk);
  bag(.506,.131,0,.262,.23,.055,darken(pack,.84),pk);
  bag(.56,.054,0,.291,.235,.013,darken(pack,.99),pk);
  for(const side of [-1,1]) {
    // Tension straps across the flap, with brass slides.
    const u=side*.094;
    strip(.346,.574,u,.299,.021,.007,canvas,pk);
    strip(.58,.902,u,.281,.023,.011,canvas,pk);
    strip(.62,.688,u,.291,.031,.008,leather,pk);
    for(const t of [.626,.676]) strip(t,t+.011,u,.298,.038,.007,buckle,pk);
    for(const q of [-1,1]) strip(.626,.688,u+q*.018,.298,.005,.008,buckle,pk);
    strip(.624,.8,u,.297,.016,.004,belt,pk);
    bag(.64,.171,side*.155,.165,.046,.108,darken(pack,.76),pk);
  }
  if(ger) {
    // Ribbed equipment canister.
    const rings=[[.014,0,0,0,-.089,.17]];
    for(let i=0;i<16;i++){
      const r=.056+(i%2)*.004;
      rings.push([.02+i*.028,0,r,r,-.089,.17]);
    }
    rings.push([.446,0,0,0,-.089,.17]);
    B.tube(a,b,.48,rings,10,[.253,.259,.225],9,pk);
    bag(.121,.17,.093,.147,.157,.108,pack,pk);
  } else {
    bag(.139,.159,.059,.158,.185,.105,darken(kit,.71),pk);
    bag(.222,.061,.059,.206,.184,.026,kit,pk);
    for(const u of [.016,.1]) strip(.106,.233,u,.219,.02,.006,canvas,pk);
    const can=[[0,-.031,0,0],[0,-.015,.044,.046],[0,.012,.066,.057],
      [.23,0,.068,.051],[.278,0,.049,.04],[.285,0,.02,.02],[.34,0,.019,.019],[.35,0,0,0]];
    B.tube(a,b,.48,can.map(row=>[...row,-.14,.125]),12,darken(kit,.74),6,pk);
    strip(.006,.28,-.136,.181,.02,.007,canvas,pk);
  }
}

// One continuous upper and sole. Sections run from the rounded heel,
// across the inset arch, to the turned-up toe. Local +w faces the shin.
function fieldBoot(B,ft,to,boot) {
  const sole=darken(leather,.65);
  const sections = [ // t, offset, half breadth, instep height, sole depth
    [0,-.066,0,.022,.05],[0,-.06,.031,.043,.058],[0,-.04,.049,.058,.06],
    [0,0,.053,.067,.06],[.18,0,.051,.067,.06],[.21,0,.05,.066,.044],
    [.55,0,.049,.05,.043],[.91,0,.056,.036,.052],[1,.027,.057,.03,.052],
    [1,.056,.045,.024,.047],[1,.074,.024,.013,.039],[1,.08,0,0,.031]];
  const rings=sections.map(([t,s,r,h,d])=>{
    const q=(u,w,col=boot)=>({t,s,u:u*r,w,ax:t*.13+s,col});
    return [q(1,-.012),q(.92,.48*h),q(.62,.86*h),q(0,h),q(-.62,.86*h),q(-.92,.48*h),
      q(-1,-.012),q(-.97,-d+.014),q(-1.035,-d+.012,sole),q(-1.035,-d+.004,sole),
      q(-.90,-d,sole),q(.90,-d,sole),q(1.035,-d+.004,sole),q(1.035,-d+.012,sole),
      q(.97,-d+.014)];
  });
  B.grid(rings,ft,to,9,0);
}

// Shoulder, elbow and knee volumes overlap across the joint. Uneven folds
// bunch around the moving end rather than stretching like a rigid tube.
export function fatigues(B,J,{jac,tro,boot,low,ger,us,cm}) {
  const a=J.pelvis,b=J.chest;
  const tunic = [[0,-.132,.115,.09],[0,-.124,.182,.142],[0,-.104,.19,.149],[0,-.029,.177,.136],
    [.02,0,.177,.139],[.086,0,.162,.114],[.177,0,.164,.12],[.206,0,.18,.13],[.31,0,.178,.128],
    [.41,0,.17,.117],[.62,0,.181,.123],[.78,0,.189,.129],[.96,0,.206,.12],
    [1,.028,.202,.111],[1,.054,.166,.093],[1,.077,.113,.076],[1,.095,.072,.069]];
  B.tube(a,b,.48,tunic,20,jac,cm,0,{fold:.032});
  B.tube(a,b,.48,[[1,.055,.108,.091],[1,.109,.093,.082],[1,.112,.074,.064],[1,.065,.057,.06]],16,darken(jac,.82),cm);
  B.tube(a,b,.48,[[.05,0,.183,.14],[.063,0,.188,.149],[.16,0,.186,.148],[.175,0,.182,.138]],20,ger?leather:darken(jac,.78),9);
  for(const [sh,el,h,hp,kn,ft,to,sd] of [
    [J.shL,J.elL,J.hL,J.hipL,J.kneeL,J.footL,J.toeL,1],
    [J.shR,J.elR,J.hR,J.hipR,J.kneeR,J.footR,J.toeR,-1]]) {
    B.tube(sh,el,.29,[[0,-.087,0,0],[0,-.068,.057,.053],[0,-.027,.077,.078],
      [.018,0,.081,.083],[.214,0,.079,.079],[.36,0,.072,.073],[.433,0,.077,.075],
      [.68,0,.07,.067],[.754,0,.076,.074],[.805,0,.065,.063],[.91,0,.063,.066],
      [1,0,.065,.066],[1,.037,.049,.046],[1,.06,0,0]],14,jac,cm,0,{fold:.061});
    B.tube(el,h,.27,[[0,-.066,0,0],[0,-.043,.057,.063],[0,0,.064,.07],
      [.19,0,.061,.059],[.28,0,.064,.064],[.358,0,.056,.052],[.48,0,.06,.057],
      [.72,0,.049,.045],[.766,0,.055,.06],[.834,0,.049,.039],[.903,0,.043,.038],
      [.938,0,.04,.037],[.949,0,.016,.02]],14,jac,cm,0,{fold:.066});
    B.tube(el,h,.27,[[.8,0,.05,.048],[.93,0,.049,.048]],12,darken(jac,.85),cm);
    B.tube(hp,kn,.46,[[0,-.082,.053,.04],[0,0,.097,.107],[.21,0,.102,.103],
      [.357,0,.092,.097],[.54,0,.091,.089],[.746,0,.082,.086],[.83,0,.092,.09],
      [.91,0,.076,.083],[.955,0,.085,.085],[1,.01,.081,.083],[1,.055,.064,.055],
      [1,.081,0,0]],16,tro,cm,0,{fold:.048});
    if(us) {
      pouch(B,hp,kn,.46,.486,.162,sd*.092,0,.068,.17,darken(tro,.92),0,7);
      pouch(B,hp,kn,.46,.394,.06,sd*.109,0,.049,.182,darken(tro,.97),0,7);
    }
    const cuff=ger?.36:.59;
    B.tube(kn,ft,.44,[[0,-.077,0,0],[0,-.038,.07,.067],[0,0,.078,.079],
      [cuff*.28,0,.076,.075],[cuff*.38,0,.071,.074],[cuff*.46,0,.08,.081],
      [cuff*.66,0,.073,.075],[cuff*.86,0,.07,.071],[cuff*.91,0,.077,.076],
      [cuff,0,.059,.06]],14,tro,cm,0,{fold:.073});
    B.tube(kn,ft,.44,[[cuff,0,.064,.065],[cuff+.05,0,.06,.061],[.79,0,.054,.055],
      [.914,0,.06,.056],[1,0,.057,.058],[1,.036,.048,.047]],14,us||ger?boot:low,9,0,{fold:.025});
    for(let n=0;n<5;n++){
      const m=cuff+.05+(1-cuff)*n*.15, r=.061-.007*n/4;
      B.tube(kn,ft,.44,[[m,0,r,r],[m+.018,0,r,r]],10,darken(boot,.77),9);
    }
    fieldBoot(B,ft,to,boot);
  }
}

export function head(B,J,skin,helmet) {
  const a=J.head,b=J.crown;
  const form=(rings,c,mat=8,n=20)=>B.tube(a,b,.12,rings,n,c,mat);
  form([[0,-.19,.062,.063,0,.016],[0,-.104,.063,.064],[0,-.054,.067,.074]],darken(skin,.78));
  form([[0,-.118,.014,.026,0,-.046],[0,-.109,.037,.061,0,-.033],[0,-.088,.056,.078,0,-.013],
    [0,-.061,.066,.086,0,-.004],[0,-.032,.078,.091],[0,-.014,.08,.095],[0,.003,.076,.09],
    [0,.022,.078,.097],[0,.045,.08,.096],[0,.079,.067,.078],[0,.109,0,0]],skin);
  // Ears, bridge of the nose, brows and mouth stay attached to the head.
  form([[0,-.051,.011,.005,0,-.092],[0,-.044,.015,.014,0,-.095],
    [0,-.036,.012,.015,0,-.1],[0,.01,.008,.01,0,-.086]],darken(skin,.92),8,8);
  const hair=[.135,.095,.066];
  for(const side of [-1,1]){
    form([[0,-.052,.002,.008,.076*side],[0,-.044,.011,.013,.079*side],
      [0,-.016,.014,.021,.08*side],[0,.013,.006,.009,.078*side]],darken(skin,.91),8,8);
    B.box(a,b,.12,[0,-.013],[0,-.006],side*.016,side*.048,-.091,-.077,leather,8);
    B.box(a,b,.12,[0,.001],[0,.01],side*.013,side*.055,-.092,-.077,hair,8);
  }
  B.box(a,b,.12,[0,-.071],[0,-.066],-.023,.023,-.092,-.087,darken(skin,.58),8);
  form([[0,-.068,.055,.049,0,.031],[0,-.044,.072,.063,0,.031],
    [0,.024,.084,.093,0,.012],[0,.075,.076,.095],[0,.108,0,0]],hair,7);
  if(helmet) for(const side of [-1,1]) {
    const R=[[0,.094,.014],[-.045,.076,-.027],[-.084,.06,-.044],[-.119,.031,-.066],[-.122,0,-.066]];
    B.grid(R.map(([s,u,w])=>[-1,1].map(q=>({t:0,s,u:u*side,w:w+q*.009,ax:s,col:leather}))),a,b,9,0);
  }
}

export function fieldHelmet(B,J,helm,us) {
  const a=J.head,b=J.crown;
  const shell=us ? [[-.009,.123,.149,.016],[-.006,.139,.163,.016],[.001,.14,.165,.016],
    [.007,.135,.151,.013],[.024,.131,.143,.011],[.06,.126,.137,.009],
    [.088,.118,.128,0],[.112,.101,.113,0],[.134,.078,.087,0],[.149,.048,.055,0],[.155,0,0,0]] :
    [[-.036,.129,.156,.051],[-.032,.149,.171,.052],[-.023,.147,.168,.05],[.008,.133,.151,.037],
      [.03,.128,.139,.009],[.07,.122,.131,0],[.11,.098,.109,0],[.135,.065,.072,0],[.146,0,0,0]];
  B.tube(a,b,.12,shell.map(([s,r,w,tilt],i)=>[0,s,r,w,0,.006,i<2?darken(helm,.61):null,tilt]),28,helm,us?10:11);
  B.tube(a,b,.12,[[0,.027,.133,.146,0,.006,null,.011],[0,.057,.13,.143,0,.006,null,.009]],28,darken(helm,.82),9);
  for(const sd of [-1,1]) B.box(a,b,.12,[0,.027],[0,.051],sd*.128,sd*.135,-.012,.014,buckle,9);
}
