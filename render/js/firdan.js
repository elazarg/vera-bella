// A historical sequence, kept out of the simulation registry and seed results.
// Map anchors are illustration coordinates. There are no surveyed tracks.
export const firdan = {
  scenario: 'el-firdan-1973', file: 'study:el-firdan-1973', study: true,
  pack: {id:'1973'}, title:'El Firdan · The Egyptian bridgehead',
  section:'history', sides:[{name:'Egypt'},{name:'Israel'}],
  description:'Yom Kippur War (October War) on the Suez Canal in Sinai. Compare the field record with reports to headquarters, and the influence of training and doctrine after 1967. Also indexed under El Ferdan and 9M14 Malyutka (Sagger).',
};

// The clock follows Gawrych, printed pp. 37–39 and 44–53. Text and map
// change together on each stop. Each chapter gets equal reading time.
export const chapters = [
  {
    when:'6 Oct', short:'Crossing', heading:'Egypt crosses the canal',
    account:'On 6 October 1973, Egyptian forces crossed from the west bank of the Suez Canal into Sinai. By nightfall, the crossing had put substantial Egyptian forces on the east bank.',
    report:'Egypt’s communiqué 9 stressed that troops were still crossing. The outcome of the battle ahead of them was open.',
    egypt:'Crossing the canal', israel:'Reserves mobilising', place:'Canal zone',
    focus:[313,239], span:44, israeli:null, pages:'37–39',
  },
  {
    when:'7 Oct', short:'Reserves', heading:'Two armies on the east bank',
    account:'Egypt’s Second Army held ground around El Firdan, north of Ismailia. Israeli reservists were still arriving as Avraham Adan took command of the northern sector with the 162nd Armored Division.',
    report:'The Israeli command had assigned a division to the sector. Some of its brigades were still assembling. A formation on a headquarters map could mean very different things on the ground.',
    egypt:'East bank occupied', israel:'162nd assembling', place:'Northern sector',
    focus:[436,136], span:146, israeli:[687,96], pages:'39–44',
  },
  {
    when:'08:06', short:'Orders', heading:'The plan changes again',
    account:'On the morning of 8 October, fighting around Qantara occupied some of Adan’s forces. Gabi Amir’s brigade began moving south. Egypt’s 2nd Infantry Division held the El Firdan bridgehead.',
    report:'Only the evening before, Israeli headquarters had expected a division to take part. Orders changed after midnight and again just before the morning movement.',
    egypt:'2nd Infantry Division', israel:'Amir moves south', place:'Qantara',
    focus:[386,76], span:154, israeli:[649,141], pages:'44–46',
  },
  {
    when:'09:55', short:'Reports', heading:'Optimism reaches headquarters',
    account:'Amir’s leading elements had reached the plain near El Firdan. The Egyptians still held the bridgehead. The Israeli field reports reaching Southern Command were mixed.',
    report:'Shmuel Gonen passed on the good news and asked permission to cross the canal. David Elazar received the request through an intermediary while attending a cabinet meeting.',
    egypt:'Bridgehead intact', israel:'Reports conflict', place:'El Firdan',
    focus:[381,236], span:160, israeli:[606,225], pages:'46–47',
  },
  {
    when:'11:00', short:'First attack', heading:'A gap in the reports',
    account:'Haim Adini’s battalion came close to the canal before suffering heavy losses. Adini was wounded. Egyptian forces retained the crossing area.',
    report:'Adan lost contact with Amir. For a time the division commander did not know what had happened to Adini’s battalion. The optimistic account had travelled faster than the correction.',
    egypt:'Crossing area held', israel:'Contact lost', place:'El Firdan',
    focus:[374,255], span:145, israeli:[490,272], pages:'47–48',
  },
  {
    when:'13:30', short:'Second attack', heading:'Another attack breaks up',
    account:'The second Israeli attack fragmented. One battalion stopped while Asaf Yaguri’s continued. Egyptian forces took Yaguri prisoner. Egyptian officers Fatin Diyab and Ibrahim Zeydan were among those killed.',
    report:'Egyptian television showed Yaguri that evening. A military spokesman described him as a brigade commander. He had commanded a battalion.',
    egypt:'Bridgehead holds', israel:'Yaguri captured', place:'El Firdan',
    focus:[422,225], span:157, israeli:[530,207], pages:'49–50',
  },
  {
    when:'Evening', short:'Outcome', heading:'Egypt holds El Firdan',
    account:'By the evening of 8 October the Israeli counterattack had failed. Egypt retained its bridgehead and the Israeli 162nd Division had suffered heavy losses. The war continued on both fronts.',
    report:'Egypt’s communiqué 15 described the repulse of Israeli forces across the front. Its figures cover a wider area than El Firdan. They cannot be read as a local casualty count.',
    egypt:'Bridgehead retained', israel:'Counterattack ends', place:'East bank',
    focus:[418,233], span:186, israeli:[679,247], pages:'50–53',
  },
];
export const seconds = 16;
firdan.duration_s = chapters.length*seconds;

export const background = [
  ['Egypt · Training for a limited war','After the defeat of 1967, Egypt rebuilt its army. President Anwar Sadat believed that even a limited war could change the diplomatic situation. Repeated exercises brought soldiers, engineers and headquarters staff together to rehearse the canal crossing. Holding the east bank had political as well as military significance.'],
  ['Israel · Mobilisation and doctrine','Israel relied on a small standing force and a much larger reserve. Experienced reservists returned to service as the fighting unfolded. The success of 1967 reinforced expectations of a short war. Adan later recalled how strongly his generation of commanders expected the fighting to shift to the far side of the canal.'],
  ['9M14 Malyutka (Sagger) · Historical context','The Sagger figures in accounts of Egypt’s military rebuilding. The battle record also documents changing orders, interrupted communications and losses from multiple causes. It cannot establish which losses at El Firdan were due to the Sagger alone.'],
];
export const reading = [
  ['George W. Gawrych · The 1973 Arab-Israeli War','Leavenworth Papers 21, pp. 8–11, 36–39 and 44–53. Main chronology and maps 3–4. Chapter times follow this account.', 'https://www.armyupress.army.mil/Portals/7/combat-studies-institute/csi-books/the-1973-arab-israeli-war.pdf#page=51'],
  ['An Army at War · Combat Studies Institute','See pp. 64–68 and figures 32–34 for mobilisation and command. The maps place the attacks slightly later than Gawrych does.','https://www.armyupress.army.mil/Portals/7/combat-studies-institute/csi-books/AnArmyAtWar_ChangeInTheMidstOfConflict.pdf#page=78'],
  ['Egypt · State Information Service','Wartime communiqués 9, 14 and 15, in Arabic. These public statements describe events across the front.','https://sis.gov.eg/ar/مصر/المجتمع/اعياد-ومناسبات/انتصارات-أكتوبر/'],
];
