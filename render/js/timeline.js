import { clamp, fmtTick } from './math.js';

export const inset = 8;
export class TimeScale {
  constructor(duration) {
    this.duration = this.width = duration;
    this.left = 0;
    this.follow = true;
  }
  at(fraction) { return this.left + fraction*this.width; }
  fraction(t) { return (t-this.left)/this.width; }
  move(left) {
    this.left = clamp(left,0,this.duration-this.width);
  }
  resize(duration) {
    const full = this.width === this.duration;
    this.duration = duration;
    this.width = full ? duration : Math.min(duration,this.width);
    this.move(this.left);
  }
  fit() { this.width = this.duration; this.left = 0; }
  zoom(factor, anchor, destination = anchor) {
    const time = this.at(anchor);
    this.width = clamp(this.width/factor,Math.min(2,this.duration),this.duration);
    this.move(time-destination*this.width);
  }
  track(t, playing) {
    // Follow playback until the user deliberately pans away. A chapter
    // jump or a new seek brings the cursor back into the visible interval.
    if (this.last !== t && (!playing || this.follow)) {
      if (t < this.left || t > this.at(1)) this.move(t-this.width*(playing ? .18 : .5));
      this.follow = true;
    }
    this.last = t;
  }
}

const scales = new WeakMap();
export function scaleFor(model) {
  const key = model.sceneKey || model;
  const duration = Math.max(.01, model.duration);
  if (!scales.has(key)) scales.set(key,new TimeScale(duration));
  const scale = scales.get(key);
  if (scale.duration !== duration) scale.resize(duration);
  return scale;
}

export function timelineInput(canvas, current, seek, draw) {
  const $ = id => document.getElementById(id);
  const hint = $('timeHint');
  const pointers = new Map();
  let drag;
  const fraction = x => {
    const rect = canvas.getBoundingClientRect();
    return clamp((x-rect.left-inset)/Math.max(1,rect.width-2*inset),0,1);
  };
  function change(operation) {
    const {model,time} = current();
    if (!model) return;
    const scale = scaleFor(model);
    operation(scale,time);
    scale.follow = scale.fraction(time) >= 0 && scale.fraction(time) <= 1;
    draw();
  }
  function zoom(factor) {
    change((scale,t) => scale.zoom(factor,scale.follow ? scale.fraction(t) : .5));
  }
  const fit = () => change(scale => scale.fit());
  $('timeIn').onclick = () => zoom(2);
  $('timeOut').onclick = () => zoom(.5);
  $('timeFit').onclick = fit;
  function preview(x) {
    const {model} = current();
    if (!model) return;
    const span = canvas.clientWidth;
    const u = fraction(x);
    hint.textContent = fmtTick(scaleFor(model).at(u));
    hint.style.left = clamp(inset+u*(span-2*inset),38,span-38)+'px';
    hint.hidden = false;
  }
  canvas.addEventListener('wheel', e => {
    if (!current().model || e.metaKey) return;
    e.preventDefault();
    const delta = (e.deltaMode ? 16 : 1)*(e.deltaY || e.deltaX);
    if (e.shiftKey || Math.abs(e.deltaX)>Math.abs(e.deltaY)) {
      change(s=>s.move(s.left+(e.deltaX || delta)*s.width/canvas.clientWidth));
    } else change(s=>s.zoom(Math.exp(clamp(-delta*.003,-1,1)),fraction(e.clientX)));
    preview(e.clientX);
  }, {passive:false});
  function scrub(x, commit = false) {
    const {model} = current();
    const scale = scaleFor(model);
    const time = scale.at(fraction(x));
    // Preview off-page seeks without requesting every intermediate window.
    if (!commit && (model.session || model.pages) &&
        (time < model.T[0] || time > model.T[model.ns-1])) return;
    scale.follow = true;
    seek(time);
  }
  function pair() {
    const [a,b] = pointers.values();
    return {center:fraction((a+b)/2),distance:Math.max(1,Math.abs(a-b))};
  }
  canvas.onpointerdown = e => {
    const {model} = current();
    if (!model || e.button !== 0) return;
    canvas.setPointerCapture(e.pointerId);
    pointers.set(e.pointerId,e.clientX);
    if (pointers.size > 1) { drag = {kind:'pinch', ...pair()}; hint.hidden = true; return; }
    const scale = scaleFor(model);
    const x = fraction(e.clientX);
    const overview = scale.width < scale.duration && e.offsetY >= canvas.clientHeight-12;
    const kind = e.shiftKey ? 'pan' : overview ? 'overview' : 'seek';
    drag = {kind,x,left:scale.left,scale};
    if (overview && (x*scale.duration < scale.left || x*scale.duration > scale.at(1))) {
      change(s=>s.move(x*s.duration-s.width/2));
      drag.left = scale.left;
    }
    if (kind === 'seek') preview(e.clientX);
    else hint.hidden = true;
  };
  canvas.onpointermove = e => {
    if (!pointers.has(e.pointerId)) {
      const {model} = current();
      if (pointers.size || !model) return;
      const scale = scaleFor(model);
      const overview = scale.width < scale.duration && e.offsetY >= canvas.clientHeight-12;
      canvas.style.cursor = overview || e.shiftKey ? 'grab' : 'pointer';
      if (overview) hint.hidden = true;
      else preview(e.clientX);
      return;
    }
    pointers.set(e.pointerId,e.clientX);
    if (!drag) return;
    if (drag.kind === 'pinch') {
      if (pointers.size < 2) return;
      const p = pair();
      change(s=>s.zoom(p.distance/drag.distance,drag.center,p.center));
      Object.assign(drag,p);
    } else if (current().model && drag.scale === scaleFor(current().model)) {
      const dx = fraction(e.clientX)-drag.x;
      if (drag.kind === 'seek') { preview(e.clientX); scrub(e.clientX); }
      else change(s=>s.move(drag.left+dx*(drag.kind === 'pan' ? -s.width : s.duration)));
    }
  };
  canvas.onpointerup = canvas.onpointercancel = canvas.onlostpointercapture = e => {
    if (!pointers.delete(e.pointerId)) return;
    if (e.type === 'pointerup' && drag?.kind === 'seek' && current().model && drag.scale === scaleFor(current().model)) scrub(e.clientX,true);
    if (!pointers.size) { drag = null; hint.hidden = true; }
  };
  canvas.onpointerleave = () => { hint.hidden = true; };
  canvas.onkeydown = e => {
    const {model,time} = current();
    if (!model) return;
    const s = scaleFor(model);
    const dir = ['ArrowLeft','ArrowDown'].includes(e.key) ? -1 : ['ArrowRight','ArrowUp'].includes(e.key) ? 1 : 0;
    if (e.key === '+' || e.key === '=') zoom(2);
    else if (e.key === '-') zoom(.5);
    else if (e.key === '0') fit();
    else if (e.key === 'Home' || e.key === 'End') seek(e.key === 'End' ? s.duration : 0);
    else if (dir && e.shiftKey) change(v=>v.move(v.left+dir*v.width*.25));
    else if (dir) seek(time+dir*(s.width<=15 ? .1 : s.width<=120 ? 1 : 10));
    else return;
    e.preventDefault();
    e.stopPropagation();
    hint.hidden = true;
  };
}
