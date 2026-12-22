// A schematic plate for the historical study. Only the two banks, the
// canal and the relative order of the towns carry geographic meaning.
import { panZoom } from './atlas.js';
import { clamp, h2 } from './math.js';

export function canal(box) {
  const west = 'M0 0 H342 L323 114 L306 249 L286 364 L318 406 L333 500 H0Z';
  const water = 'M342 0 L323 114 L306 249 L286 364 L318 406 L333 500';
  const tiles = Array.from({length:230},(_,i)=>{
    const x = i%10*39, y = Math.floor(i/10)*26;
    return `<rect x="${x}" y="${y}" width="37" height="24" fill="${['#848053','#9e945e','#c4b378','#93915a','#b5aa70'][Math.floor(h2(i,5)*5)]}"/>`;
  }).join('');
  const dunes = Array.from({length:62},(_,i)=>{
    const x = 354+540*h2(i,9), y = 540*h2(i,21);
    return `<path transform="translate(${x} ${y}) rotate(-25)" d="M0 0q40 -16 96 0q-48 -6 -96 0 M-9 7q30 -10 65 -6" />`;
  }).join('');
  box.innerHTML = `<svg viewBox="0 0 840 500" role="img" aria-label="Schematic of the Suez Canal with Qantara north of El Firdan and Ismailia to the south. Sinai lies east of the canal.">
    <defs>
      <clipPath id="chartEdges"><rect width="840" height="500"/></clipPath>
      <clipPath id="westBank"><path d="${west}"/></clipPath>
      <pattern id="graticule" width="60" height="60" patternUnits="userSpaceOnUse">
        <path d="M60 0H0V60" fill="none" stroke="#78613d" stroke-opacity=".2"/>
        <path d="M0 4V0H4" fill="none" stroke="#574928" stroke-opacity=".5"/>
      </pattern>
      <pattern id="band" width="10" height="10" patternUnits="userSpaceOnUse" patternTransform="rotate(30)">
        <rect width="10" height="10" fill="#c2542d" opacity=".29"/><path d="M2 0v10" stroke="#a54328" stroke-width="2" opacity=".5"/>
      </pattern>
      <radialGradient id="sinaiSand"><stop stop-color="#f8e5b7"/><stop offset="1" stop-color="#d6b778"/></radialGradient>
    </defs>
    <g id="canalPlate" clip-path="url(#chartEdges)">
      <path d="M0 0H840V500H0Z" fill="url(#sinaiSand)"/>
      <g stroke="#a8783f" stroke-width="1.7" fill="#a8783f" opacity=".28">${dunes}</g>
      <path d="${west}" fill="#d4c88c"/>
      <g clip-path="url(#westBank)" opacity=".75">
        <g transform="rotate(-11 150 230)">${tiles}</g>
        <path d="M210 -10 Q230 60 192 123T180 279T258 405 M0 375 Q57 414 116 390 T262 401" fill="none" stroke="#60857e" stroke-width="6"/>
        <path d="M263 0L240 230L242 348 230 520 M0 237L242 230 M0 355L273 374" fill="none" stroke="#e6d49d" stroke-width="4"/>
      </g>
      <path d="M0 0H840V500H0Z" fill="url(#graticule)"/>
      <path id="eastBank" fill="url(#band)" stroke="#9b462e" stroke-width="2.5" stroke-dasharray="8 5"/>
      <path d="${water}" stroke="#ece0c1" stroke-width="23" fill="none"/>
      <path d="${water}" stroke="#2d6874" stroke-width="15" fill="none"/>
      <path d="M302 398 Q280 405 270 424 L222 432 L251 448 Q283 474 327 451 L356 421 L334 408Z" fill="#2d6874"/>
      <g fill="#382f1a" text-anchor="middle" font-family="Georgia,serif">
        <text x="123" y="282" letter-spacing="5" font-size="21">CANAL ZONE</text>
        <text x="642" y="384" letter-spacing="11" font-size="32" opacity=".7">SINAI</text>
        <text transform="translate(353 128) rotate(-82)" font-size="18" font-style="italic" fill="#153f4e">Suez Canal</text>
        <text x="223" y="483" font-size="18" font-style="italic">Lake Timsah</text>
      </g>
      <g class="towns">
        <circle cx="315" cy="71" r="6"/><text x="299" y="78">Qantara</text>
        <circle cx="296" cy="234" r="6"/><text x="279" y="241">El Firdan</text>
        <circle cx="248" cy="391" r="6"/><text x="231" y="398">Ismailia</text>
      </g>
      <g id="mapFocus" fill="none" stroke="#533b1d"><circle r="37" stroke-width="1.5" stroke-dasharray="5 5"/><circle r="32" stroke="#fff6d9" stroke-width="2"/></g>
      <g class="studySymbol" id="egyptSign"><rect x="-56" y="-17" width="112" height="34" rx="3" fill="#86361e"/><text y="6">EGYPT</text></g>
      <g class="studySymbol" id="israelSign"><rect x="-56" y="-17" width="112" height="34" rx="3" fill="#214963"/><text y="6">ISRAEL</text></g>
    </g>
    <g transform="translate(791 51)" fill="#3b311f"><text y="-19" text-anchor="middle" font-size="16">N</text><path d="M0 -12L10 19L0 12L-10 19Z"/></g>
  </svg>`;
  const $ = id=>box.querySelector('#'+id);
  let z=1, tx=0, ty=0;
  function move(factor,x=0,y=0,dx=0,dy=0) {
    const unit = 1/Math.min(box.clientWidth/840,box.clientHeight/500);
    const next = clamp(z*factor,1,4), ratio = next/z;
    tx = clamp(tx*ratio+(x*(1-ratio)+dx)*unit,-420*(next-1),420*(next-1));
    ty = clamp(ty*ratio+((y-14)*(1-ratio)+dy)*unit,-250*(next-1),250*(next-1));
    z = next;
    $('canalPlate').setAttribute('transform',`translate(${420+tx} ${250+ty}) scale(${z}) translate(-420 -250)`);
  }
  const fit = ()=>move(0);
  panZoom(box,move,fit);
  box.parentNode.querySelector('.mapTools').onclick = e=>{
    if (e.target.dataset.zoom) move(+e.target.dataset.zoom,0,14);
  };
  function show(c) {
    const s=c.span;
    // The two colours name belligerents, distinct from the land labels.
    $('eastBank').setAttribute('d',`M318 149 Q${385+s} 148 ${307+s} 248 T290 345 Z`);
    $('mapFocus').setAttribute('transform',`translate(${c.focus.join(' ')})`);
    $('egyptSign').setAttribute('transform',`translate(${s<60 ? 178 : 308+s*.53} ${s<60 ? 174 : 308})`);
    $('israelSign').style.display = c.israeli ? '' : 'none';
    if (c.israeli) $('israelSign').setAttribute('transform',`translate(${c.israeli.join(' ')})`);
  }
  return {show,fit};
}
