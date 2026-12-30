import { isDuty, policies } from './relief.js';

// Live catalogue entries describe an experiment. Each launch owns its
// arguments so changing the seed cannot modify a different run or link.
export function readSeed(value) {
  if (value == null || value === '') return undefined;
  return /^\d+$/.test(value) && Number.isSafeInteger(+value) ? +value : null;
}

export function freshSeed(previous) {
  // Short enough to jot down, and never repeat the last run by accident.
  const n = 100000 + Math.floor(Math.random()*900000);
  return n !== previous ? n : (n === 999999 ? 100000 : n+1);
}

export const hasHabituation = options => !!options?.variants?.includes('auditory_habituation');
export const hasSharedAttention = options => !!options?.variants?.includes('shared_attention');

export function dutyPolicy(options) {
  return policies.find(p=>options?.variants?.includes('relief_'+p)) || 'auto';
}

export function simulation(entry, seed, habituation=false, attention=false, dispatch='auto', keepScout=false) {
  if (!entry?.sim?.pending) return entry;
  const args = [...entry.sim.args], index = args.indexOf('--seed');
  if (index < 0 || index+1 === args.length || !Number.isSafeInteger(seed) || seed < 0) {
    throw Error('Choose a nonnegative integer seed.');
  }
  args[index+1] = String(seed);
  const options = {...entry.options,seed};
  for (const [enabled,name] of [[habituation,'auditory_habituation'],[attention,'shared_attention'],
      [keepScout && entry.scenario==='battalion-crossroads','relief_keep_scout']]) {
    if (enabled && !options.variants?.includes(name)) {
      args.push('--variant',name);
      options.variants = [...(options.variants || []),name];
    }
  }
  if (isDuty(entry.scenario) && dispatch!=='auto') {
    if (!policies.includes(dispatch)) throw Error('Unknown dispatch choice.');
    args.push('--variant','relief_'+dispatch);
    options.variants=[...(options.variants || []),'relief_'+dispatch];
  }
  return {...entry, seed, options,
    sim:{...entry.sim, args, snapshots:[]}};
}

export function runURL(address, entry, seed, keepView=false) {
  const url = new URL(address);
  const gallery = url.searchParams.get('gallery');
  if (!keepView) url.search = '';
  if (gallery) url.searchParams.set('gallery',gallery);
  url.searchParams.delete('replay');
  url.searchParams.delete('library');
  url.searchParams.set('scene',entry.scenario);
  if (entry.variant) url.searchParams.set('variant',entry.variant);
  else url.searchParams.delete('variant');
  if (entry.extended) url.searchParams.set('extended','1');
  else url.searchParams.delete('extended');
  if (hasHabituation(entry.options)) url.searchParams.set('hearing','adaptive');
  else url.searchParams.delete('hearing');
  if (hasSharedAttention(entry.options)) url.searchParams.set('attention','shared');
  else url.searchParams.delete('attention');
  const choice=dutyPolicy(entry.options);
  if (isDuty(entry.scenario) && choice!=='auto') url.searchParams.set('dispatch',choice);
  else url.searchParams.delete('dispatch');
  if (entry.scenario==='battalion-crossroads' && entry.options?.variants?.includes('relief_keep_scout')) {
    url.searchParams.set('scout','reserve');
  } else url.searchParams.delete('scout');
  url.searchParams.set('seed',seed);
  return url.href;
}
