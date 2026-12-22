import { panZoom, yearLabel } from './atlas.js';
import { TimeScale } from './timeline.js';
import { clamp } from './math.js';

// Continuous elapsed years across the BCE/CE boundary. There is no year zero.
const ordinal = y => y < 0 ? y+1 : y;
const date = n => n <= 0 ? 1-n+' BCE' : String(n);
export function yearRuler(box, select) {
  const $ = id => document.getElementById(id);
  let years = [], selected, start = 0, scale = new TimeScale(2);
  const offset = year => ordinal(year)-start;
  const visible = year => offset(year) >= scale.left && offset(year) <= scale.at(1);
  const span = () => Math.max(1,box.clientWidth-22);
  const x = year => 11 + span()*scale.fraction(offset(year));
  const fit = () => { scale.fit(); draw(); };
  function zoom(factor) {
    // Default to the middle available date. The midpoint of the elapsed
    // years can sit in a thousand-year gap with no recorded scenarios.
    const shown = years.filter(visible);
    const focus = selected && visible(selected) ? selected : shown[Math.floor(shown.length/2)];
    scale.zoom(factor, focus ? scale.fraction(offset(focus)) : .5);
    draw();
  }
  $('yearIn').onclick = () => zoom(2);
  $('yearOut').onclick = () => zoom(.5);
  $('yearFit').onclick = fit;
  panZoom(box, (factor,px=0,py=0,dx=0) => {
    const u = clamp(.5+px/span(),0,1);
    scale.zoom(factor,u,u+dx/span());
    draw();
  }, fit, zoom);
  function expand(group) {
    if (group.length === 1) return select(group[0]);
    const lo = offset(group[0]), hi = offset(group.at(-1));
    scale.width = Math.max(2,Math.min(scale.width/2,1.3*(hi-lo)));
    scale.move((lo+hi-scale.width)/2);
    draw();
  }
  function draw() {
    box.hidden = years.length < 2;
    $('yearIn').disabled = years.length < 2 || scale.width <= 2;
    $('yearOut').disabled = $('yearFit').disabled = scale.width >= scale.duration;
    if (!box.clientWidth || box.hidden) return;
    const left = start+scale.left, right = left+scale.width;
    const groups = [];
    const parts = document.createDocumentFragment();
    function mark(tag,cls,pos,text) {
      const el = document.createElement(tag);
      el.className = cls; el.style.left = pos+'px'; el.textContent = text;
      parts.appendChild(el);
      return el;
    }
    const step = [1,2,5,10,20,50,100,200,500,1000,2000].find(d=>d*span()/scale.width>78) || 5000;
    mark('span','first',5,date(Math.round(left)));
    mark('span','last',box.clientWidth-5,date(Math.round(right)));
    for (let y=Math.ceil((left-1)/step)*step; y<right; y+=step) {
      if (y === 0) continue;
      const px = 11 + span()*scale.fraction(ordinal(y)-start);
      if (px>80 && px<box.clientWidth-80) mark('span','tick',px,yearLabel(y));
    }
    for (const year of years.filter(visible)) {
      const px = x(year);
      mark('i',year === selected ? 'chosen' : '',px,'');
      const prev = groups.at(-1);
      if (prev && px-x(prev.at(-1))<76) prev.push(year);
      else groups.push([year]);
    }
    for (const group of groups) {
      const a = group[0], b = group.at(-1), single = a===b;
      const label = single ? yearLabel(a) : (a<0 && b<0 ? -a+'–'+(-b)+' BCE' : yearLabel(a)+'–'+yearLabel(b));
      const pad = label.length*3.5+10;
      const at = clamp((x(a)+x(b))/2,pad,box.clientWidth-pad);
      const button = mark('button','pin',at,label);
      button.title = (single ? 'Filter to ' : 'Zoom into ')+label;
      button.classList.toggle('active',group.includes(selected));
      button.onclick = () => expand(group);
    }
    if (!groups.length) {
      const near = years.reduce((a,b)=>Math.abs(offset(a)-scale.at(.5)) < Math.abs(offset(b)-scale.at(.5)) ? a : b);
      const back = mark('button','pin',box.clientWidth/2,'Go to '+yearLabel(near));
      back.onclick = () => { scale.move(offset(near)-scale.width/2); draw(); };
    }
    const focused = box.contains(document.activeElement);
    box.replaceChildren(parts);
    if (focused && document.activeElement !== box) box.focus({preventScroll:true});
  }
  new ResizeObserver(draw).observe(box);
  return {fit, update(list,year) {
    if (years.join() !== list.join()) {
      years = list;
      start = years.length ? ordinal(years[0]) : 0;
      scale = new TimeScale(years.length>1 ? offset(years.at(-1)) : 2);
    }
    if (year && year !== selected && !visible(year)) scale.move(offset(year)-scale.width/2);
    selected = year;
    draw();
  }};
}
