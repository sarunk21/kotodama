// Embed the project's licensed subset so a single downloaded file works offline.
const fs = require('node:fs');
const path = require('node:path');
const all = require('../../../crates/app/assets/content.json');
const terms = '駅 犬 朝 花 電車 雨 行く 山 帰る 学校 来る 水 歩く 先生 新しい 手紙 時間 海 家 入口 読む 魚 書く 食べる'.split(' ');
const deck = terms.map((term, index) => {
  const card = all.find(c => c.term === term && c.jlpt_display === 'N5' && c.kind === 'kotoba');
  if (!card?.example_jp || !card.meaning_id || !card.example_id) throw Error(term);
  return {term, read:card.reading_kana, meaning:card.meaning_id, jp:card.example_jp, id:card.example_id,
    ref:card.source_ref, fresh:index < 20 && index % 2 === 0};
});
const file = path.resolve(__dirname,'prototype/index.html');
const text = fs.readFileSync(file,'utf8');
const json = JSON.stringify(deck).replaceAll('<','\\u003c');
fs.writeFileSync(file,text.replace(/(<script id="cards" type="application\/json">).*?(<\/script>)/s, (_,a,b)=>a+json+b));


const read = name=>fs.readFileSync(path.resolve(__dirname,'../../../crates',name),'utf8');
const library = all.map((c,i)=>({
  i,kind:c.kind,term:c.term,level:c.jlpt_display,romaji:c.reading_romaji,
  read:c.kind==='kana'?c.reading_romaji:c.reading_kana,meaning:c.meaning_id,
  jp:c.example_jp||undefined,id:c.example_id||undefined,ref:c.source_ref||undefined,
  ...(c.kind==='kanji'?{order:c.deck_order,parts:c.components.map(p=>p.glyph+' · '+p.name_id),
    related:c.related_kotoba.map(g=>all.findIndex(k=>k.guid===g)).filter(i=>i>=0),memo:c.mnemonic_id}:{})
}));
const particles=read('core/src/particles.rs');
const guideRows=[...particles.matchAll(/particle: "(.*?)",\s+romaji: "(.*?)",\s+role_id: "(.*?)",\s+example_furigana: "(.*?)",\s+example_id: "(.*?)"/g)].map(([,term,read,meaning,jp,id])=>({term,read,meaning,jp,id}));
const drills=(text,kind)=>[...text.matchAll(/"[\w-]+",\s+"([^"]+)",\s+\["([^"]+)", "([^"]+)", "([^"]+)"\],\s+"([^"]+)",\s+"([^"]+)"/g)].slice(0,12).map(([,read,a,b,c,term,meaning])=>({kind,read,other:[a,b,c],term,meaning}));
const sign=read('app/src/illustrations.rs');
const art=name=>sign.match(new RegExp('ILL_'+name+': &str = r#"(.*?)"#'))[1];
const data={library,guideRows,particles:drills(particles,'Partikel'),patterns:drills(read('core/src/grammar.rs'),'Pola'),train:art('TRAIN'),sign:art('SIGN')};
if(guideRows.length!==12||!data.particles.length||!data.patterns.length)throw Error('Check source fixtures');
const source=fs.readFileSync(file,'utf8').replace(/<script id="library".*?<\/script>\s*/s,'');
const block='<script id="library" type="application/json">'+JSON.stringify(data).replaceAll('<','\\u003c')+'</script>\n';
fs.writeFileSync(file,source.replace('<script id="cards"',()=>block+'<script id="cards"'));
console.log(library.length,guideRows.length,data.particles.length,data.patterns.length);

