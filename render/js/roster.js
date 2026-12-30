// Search on recorded identity, never on an inferred nearest figure. A leading
// # (or digits alone) names an exact zero-based ID, as in rb chronology.
const fold = s => s.normalize('NFD').replace(/[\u0300-\u036f]/g,'').toLowerCase();
export const spaced = s => s.replace(/([a-z])([A-Z])/g,'$1 $2');

// The Napoleonic pack's default name belongs to the Maida scenario. Two
// later engagements share the pack. Use their own cavalry regiment where
// it is unambiguous, keeping the recorded metadata for comparison.
export function displaySides(meta, units) {
  const sides = meta.sides || [];
  if (meta.pack !== 'napoleonic' ||
      !['quatre-bras-1815','quatre-bras-1815-69th'].includes(meta.scenario)) return sides;
  return sides.map((label,side) => {
    if (label !== 'Armée de Naples') return label;
    const roots = units.filter(u => u.side === side && u.parent === -1);
    const root = roots[0];
    return roots.length === 1 && root.army === 'french' && root.name
      ? 'French · ' + root.name : label;
  });
}

export function roster(model) {
  return model.persons.map((p,id) => {
    const unit = model.units[p.unit]?.name || '';
    const side = (model.sideNames || model.meta.sides)?.[p.side] || 'Side '+(p.side+1);
    const name = p.duty || spaced(p.name || p.billet || 'Person '+id);
    return {id, name, side, sideId:p.side, unit, weapon:p.weapon, leader:p.leader,
      text:fold([name, unit, side, p.weapon, p.name, p.billet, spaced(p.billet || '')].join(' '))};
  });
}

// Platform numbers refer to a different array. Include crew-served guns,
// which share the same track format and can also be inspected by number.
export function vehicleRoster(model) {
  return (model.platforms || []).map((v,id) => {
    const side = (model.sideNames || model.meta.sides)?.[v.side] || 'Side '+(v.side+1);
    const unit = v.type || '', weapon = spaced(v.class || '').replaceAll('_',' ');
    return {id, name:v.name, side, sideId:v.side, unit, weapon,
      text:fold([v.name, side, unit, weapon].join(' '))};
  });
}

export const personStates = {
  active:'In action', wounded:'Wounded · active', down:'Down', dead:'Dead',
  captive:'Prisoners', unseen:'Off map', pinned:'Pinned or worse', fallingBack:'Falling back', routed:'Routed',
};
export const vehicleStates = {
  remaining:'Still fielded', lost:'Knocked out', target:'Practice targets', unseen:'Off map',
};

export function filterRoster(rows, query, side, state='') {
  const words = fold(query.trim()).split(/\s+/).filter(Boolean);
  const numeric = words.length === 1 && /^\d+$/.test(words[0]);
  return rows.filter(p => (side === '' || Number(side) === p.sideId) &&
    (!state || p.states.includes(state)) &&
    words.every(word => numeric || /^#\d+$/.test(word) ?
      Number(word.replace('#','')) === p.id : p.text.includes(word)));
}

// A formation belongs to the reporting unit. It can persist long after an
// individual leaves the ranks. Keep its clock separate from a person's state.
export function unitReportAt(reports, unit, time) {
  const rows = reports?.get(unit);
  if (!rows) return null;
  let lo = 0, hi = rows.length;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    if (rows[mid].t <= time) lo = mid + 1;
    else hi = mid;
  }
  const row = rows[lo - 1];
  return row?.state ? row : null;
}

export function inSquareOutline(sample, prisoner, time) {
  return Number.isFinite(sample.x) && Number.isFinite(sample.y) &&
    sample.status < 2 && !sample.ooa && sample.nerve !== 3 && !(prisoner?.t <= time);
}
