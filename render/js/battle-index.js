// Display one row per engagement. Deep links and saved runs keep their
// original file IDs. The first setup is used for a direct launch.
const families = [
  ['El Firdan', ['el-firdan','With missile teams'], ['el-firdan-no-missiles','Without missile teams']],
  ['Lanzerath ridge', ['lanzerath-farms','Village and fence'], ['lanzerath-real','Elevation data'], ['lanzerath','Original terrain']],
  ['Brécourt Manor', ['brecourt','Original terrain'], ['brecourt-real','Revised layout']],
  ['Kommerscheidt', ['kommerscheidt','Original terrain'], ['kommerscheidt-real','Elevation data']],
  ['Singling', ['singling','Full force'], ['singling-lite','Reduced force']],
  ['Little Round Top', ['little-round-top-1863','Original terrain'], ['little-round-top-1863-real','Elevation data']],
  ['Marsh Creek', ['vedette-marsh-creek-1863','Report immediately'], ['vedette-marsh-creek-1863-hold','Wait for the count']],
  ['Quatre Bras', ['quatre-bras-1815','42nd and lancers'], ['quatre-bras-1815-69th','69th and cuirassiers']],
  ['Hougoumont', ['hougoumont-1815','Farm complex'], ['hougoumont-1815-wall','Garden wall']],
  ['D1 at Delville Wood', ['flers-d1-1916','With tank'], ['flers-d1-notank-1916','Without tank']],
  ['Valley of Tears', ['valley-of-tears','Last Syrian push'], ['valley-of-tears-crisis','Crisis on the ramps']],
  ['Merville Battery', ['merville-paths','The paths'], ['merville-battery-breach','The breach']],
  ['Lechaeum', ['lechaeum-mora','The mora'], ['lechaeum-hill','The hill']],
  ['Jungle patrol', ['jungle-patrol-day','Day'], ['jungle-patrol-dusk','Last light'], ['jungle-patrol-night','Night']],
  ['Hoplites over a ridge', ['ridge-open','Open ground'], ['ridge-outcrop','Rock outcrop']],
];
const members = new Map();
for (const [title,...setups] of families) {
  const key = setups[0][0];
  setups.forEach(([id,label],rank)=>members.set(id,{key,title,label,rank}));
}
export const hasBackground = id => members.get(id)?.key === 'el-firdan';
export const familyOf = e => e.sim?.pending || hasBackground(e.scenario) ? members.get(e.scenario) : undefined;
export const battle = e => familyOf(e)?.key || e.scenario;
export const setupName = e => familyOf(e)?.label || e.variant || 'Standard';
export const setupKey = e => JSON.stringify([e.scenario, e.variant||'']);
export const cardKey = e => JSON.stringify([e.pack?.id,battle(e),e.sim?.pending ? '' : e.variant||'']);
export const runOrder = ([a],[b]) => (familyOf(a)?.rank ?? 0) - (familyOf(b)?.rank ?? 0) ||
  (a.variant||'').localeCompare(b.variant||'') || (a.seed ?? 0) - (b.seed ?? 0);

// Multiple live seed templates have the same launch options.
export function setups(runs) {
  const seen=new Set();
  return runs.filter(e=>{
    const key=setupKey(e);
    if (seen.has(key)) return false;
    seen.add(key);
    return true;
  });
}
export function groupRuns(entries) {
  const groups=new Map();
  entries.forEach((e,i)=>{
    const key=cardKey(e);
    if (!groups.has(key)) groups.set(key,[]);
    groups.get(key).push([e,i]);
  });
  return new Map([...groups].map(([key,list])=>[key,list.sort(runOrder).map(([,i])=>i)]));
}

const originalCampaigns = new Map();
for (const [label,ids] of [
  ['Ancient Greece','thyrea lechaeum-mora'],
  ['Hundred Years’ War','agincourt-centre'],
  ['Napoleonic Wars','maida-1806'],
  ['Peninsular War','barrosa-1811'],
  ['Waterloo campaign','quatre-bras-1815 hougoumont-1815 la-haye-sainte-1815'],
  ['American Civil War','little-round-top-1863 vedette-marsh-creek-1863'],
  ['Anglo-Zulu War','rorke-first-assaults'],
  ['Russo-Japanese War','nanshan-1904'],
  ['East Prussia · 1914','goeritten-1914'],
  ['Somme · 1916','flers-d1-1916'],
  ['Sinai and Palestine · 1917','beersheba-charge'],
  ['Winter War','haukila-night-cut'],
  ['Battle of France','montcornet'],
  ['Normandy','benouville-canal-bridge merville-paths omaha-dog-white la-fiere brecourt'],
  ['Hürtgen Forest','kommerscheidt'],
  ['Lorraine','singling'],
  ['The Ardennes','lanzerath-farms'],
  ['October War','el-firdan valley-of-tears'],
  ['Falklands War','goose-green-darwin-hill'],
  ['Gulf War','eagle-troop-73-easting'],
]) for (const id of ids.split(' ')) originalCampaigns.set(id,label);

export const campaignOf=e=>e.site?.campaign || originalCampaigns.get(members.get(e.scenario)?.key || e.scenario) || '';
export const firstPass=e=>!!e.site?.scope && e.status==='wip';
export function conflictOf(e) {
  const y=e.site?.year;
  if (y>=1914 && y<=1918) return 'First World War WWI WW1 World War I';
  if (y>=1939 && y<=1945) return 'Second World War WWII WW2 World War II';
  if (y>=1803 && y<=1815) return 'Napoleonic Wars';
  if (y>=1861 && y<=1865) return 'US Civil War ACW Union Confederate';
  if (y===1973) return 'October War Yom Kippur War';
  return '';
}
export function matchesCollection(e,id) {
  if (id==='all') return true;
  if (id==='first') return firstPass(e);
  if (id==='other') return e.shelf==='real' && !firstPass(e);
  if (id.startsWith('campaign:')) return id==='campaign:'+e.campaign;
  return id===e.era;
}
export const historyOnly = id => id==='first' || id==='other' || id.startsWith('campaign:');
