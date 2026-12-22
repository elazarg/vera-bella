// Draw smoke as a single translucent weather layer. Individual marks can
// overlap freely without making the people underneath disappear.
let layer, stamp;
function makeStamp() {
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = 80;
  const g = canvas.getContext('2d');
  const wash = g.createRadialGradient(40,40,0,40,40,40);
  wash.addColorStop(0, '#f1eee4c0');
  wash.addColorStop(.65, '#f1eee48c');
  wash.addColorStop(1, '#f1eee400');
  g.fillStyle = wash;
  g.fillRect(0,0,80,80);
  g.strokeStyle = '#fffdf4';
  g.lineCap = 'round';
  g.lineWidth = 2;
  for (const [x,y,w] of [[17,34,36],[25,45,39],[34,56,19]]) {
    g.beginPath();
    g.moveTo(x,y);
    g.bezierCurveTo(x+w*.4,y-6,x+w*.6,y+6,x+w,y);
    g.stroke();
  }
  return canvas;
}
export function drawMist(g, marks, width, height) {
  if (!marks?.length) return;
  stamp ??= makeStamp();
  layer ??= document.createElement('canvas').getContext('2d');
  const w = Math.ceil(width/2), h = Math.ceil(height/2);
  if (layer.canvas.width !== w || layer.canvas.height !== h) {
    layer.canvas.width = w;
    layer.canvas.height = h;
  }
  layer.clearRect(0,0,w,h);
  const symbols = [];
  for (let i=0; i<marks.length; i+=4) {
    const x = marks[i], y = marks[i+1], r = marks[i+2];
    // A few short contour strokes stay legible even where the wash
    // saturates. Keep clear space between them in crowded scenes.
    if (r >= 12 && marks[i+3] > .35 && symbols.length < 18 &&
        x >= 0 && x <= width && y >= 0 && y <= height &&
        !symbols.some(p=>(x-p.x)**2+(y-p.y)**2 < 88**2)) {
      symbols.push({x,y,size:Math.min(18,.65*r),opacity:marks[i+3]});
    }
    layer.globalAlpha = marks[i+3];
    layer.drawImage(stamp,(x-r)/2,(y-.7*r)/2,r,.7*r);
  }
  g.save();
  g.globalAlpha = .27;
  g.drawImage(layer.canvas,0,0,width,height);
  g.lineCap = 'round';
  for (const {x,y,size,opacity} of symbols) {
    g.globalAlpha = Math.min(.68,opacity);
    g.beginPath();
    for (const offset of [-2,2]) {
      g.moveTo(x-size,y+offset);
      g.bezierCurveTo(x-size*.28,y-5+offset,x+size*.28,y+5+offset,x+size,y+offset);
    }
    g.strokeStyle = '#37393270'; g.lineWidth = 2.8; g.stroke();
    g.strokeStyle = '#fffdf3'; g.lineWidth = 1.25; g.stroke();
  }
  g.restore();
}
