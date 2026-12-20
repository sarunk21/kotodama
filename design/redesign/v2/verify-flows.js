const assert=require('node:assert/strict');
const {launch,url}=require('./browser');

async function run(){
  const browser=await launch();
  try{
    const p=await browser.newPage({viewport:{width:320,height:640},reducedMotion:'reduce'});
    const errors=[];
    p.on('pageerror',e=>errors.push(e.message));
    p.on('request',r=>{if(!r.url().startsWith('file:'))errors.push(r.url())});
    p.setDefaultTimeout(2500);
    await p.goto(url);
    const click=async(...names)=>{
      for(const name of names)await p.locator(`[data-do="${name}"]:visible`).last().click();
    };
    const read=expr=>p.evaluate(expr);
    const at=async id=>assert.equal(await read('screen'),id);
    const sample=async id=>p.evaluate(id=>preview(id),id);
    const complete=()=>p.evaluate(()=>{
      let limit=60;
      while(session&&--limit){
        if(screen==='17')dispatch('test');
        if(screen==='02'){
          if(new Set(options().map(x=>session.listen?x.meaning:x.read)).size!==4)throw Error('Ambiguous answer');
          answer(item());
        }
        dispatch('next');
      }
      if(!limit)throw Error('Queue did not finish');
    });
    await sample('18');await click('kana');await at('17');
    assert.equal(await read('item().term'),'あ');
    await click('test');await at('02');await complete();await at('19');
    await click('home','summary');await at('19');
    await sample('14');assert.equal(await read("$('.pair').innerText.includes('目')"),true);
    await complete();await at('04');
    await sample('01');await click('start','test','leave','free');
    await p.keyboard.press('Escape');
    assert.equal(await read('document.activeElement.dataset.do'),'free');
    await click('free','set:source:Kartu lemah','set:free:20','set:type:Dengar saja');
    if(!await read('voice()!==undefined'))assert.equal(await read("$('[data-do=freeStart]').disabled"),true);
    await click('set:type:Biasa','freeStart');assert.equal(await read('active().length'),8);
    await complete();await click('home','resume');await at('02');
    assert.equal(await read('active().length'),24);
    await sample('21');await click('weakNote');await at('06');
    await p.locator('textarea').fill('Cerita uji');await click('save');
    assert.equal(await read('detailCard().term'),'待つ');
    await click('mark','dismiss');assert.equal(await read('weak().length'),8);
    await click('mark','confirmMark','back','weakDrill');assert.equal(await read('active().length'),7);
    console.log('OK: kana, perfect, separate retries, free practice, suspended session, weak note and confirmation.');
    await sample('05');
    for(const q of ['駅','えき','eki','stasiun']){
      await p.fill('#query',q);
      assert.equal(await read("results().some(c=>c.term==='駅')"),true);
    }
    await p.fill('#query','__missing__');assert.equal(await read('results().length'),0);
    await click('clearFilter','filterKotoba','lessonN5','selectMode');
    const second=await read('results()[1].i');
    await click('card'+second,'markSelected','dismiss');
    assert.equal(await read('selected.size'),1);
    await click('markSelected','confirmMark');
    assert.equal(await read("known('kotoba')"),150);
    await click('markAll','dismiss');
    assert.equal(await read("known('kotoba')"),150);
    await click('more');assert.equal(await read('ui.limit'),100);
    await p.evaluate(()=>document.querySelectorAll('.results button')[60].scrollIntoView({block:'center'}));
    const y=await read("$('main').scrollTop");
    await click('card'+await read('results()[60].i'),'forward','previous','back');
    assert.equal(await read("$('main').scrollTop"),y);
    await click('filterKanji');
    assert.equal(await read("$('.grid').children.length"),108);
    assert.equal(await read('results().some(c=>c.level==="N4")'),false);
    await click('card234','card248');assert.equal(await read('detailCard().term'),'目');
    await click('back','back','nav07','level','set:level:N4','nav05','filterKanji','set:grid:N4');
    assert.equal(await read("$('.grid').children.length"),199);
    await click('filterPola');assert.equal(await p.locator('#query').count(),0);
    for(const action of ['particles','patterns','conjugate']){
      await sample('12');await click('guide1',action);await at('02');await complete();await at('19');
    }
    console.log('OK: multilingual search, saved scroll, batch approval, JLPT scopes, kanji and three grammar drills.');
    await sample('15');await click('target');await p.fill('#exam','2026-12-01');await click('saveDate');
    assert.equal(await read('dialog.open'),true);
    await p.fill('#exam','2027-06-01');await click('saveDate','nav01');
    assert.equal(await read("$('.route').innerText.includes('175 hari')"),true);
    await sample('22');await click('pairDrill','unknown');await at('14');
    await sample('07');await click('themeChoice','set:theme:Gelap','size','set:size:5','quota','set:quota:3','nav01','start');
    assert.deepEqual(await read('[dark,session.list.length,newCount()]'),[true,5,3]);
    await sample('07');await click('backup','csv','csvFail');
    assert.equal(await read("$('[data-do=import]').disabled"),true);
    await click('csvFail','nav07','csv','import','viewImport');
    assert.equal(await read('results().length'),3);
    await click('nav07','csv');assert.equal(await read("$('[data-do=import]').disabled"),true);
    await sample('10');await click('play');await p.waitForFunction(()=>ui.phase===1,null,{timeout:4000});
    await click('play','skip');assert.deepEqual(await read('[ui.playing,ui.position]'),[false,1]);
    await click('rewind','set:motor:Per bab','set:playlist:N4','audio');assert.equal(await p.locator('[data-do="play"]').count(),0);
    await click('audio','stop');await at('01');
    await p.reload();assert.deepEqual(await read('[ui.imported,notes.size,mastered.size,ui.level,session]'),[false,0,0,'N5',null]);
    await p.evaluate(()=>{
      window.SpeechSynthesisUtterance=class {constructor(text){this.text=text}};
      Object.defineProperty(window,'speechSynthesis',{configurable:true,value:{
        getVoices:()=>[{localService:true,lang:'ja-JP',name:'Test'}],
        speak:utterance=>window.spoken=utterance.text
      }});
      preview('20');
    });
    await click('set:source:Kartu lemah','set:type:Dengar saja','set:free:5','freeStart');
    assert.deepEqual(await read('[window.spoken,active().length,session.listen]'),['まつ',5,true]);
    await complete();await at('19');
    await p.evaluate(()=>{
      for(const c of weakSet)mastered.add(c.i);
      preview('20');
      if(!$('[data-do=freeStart]').disabled)throw Error('Empty source');
      for(const size of [5,10,20,24])for(const quota of [1,3,5,10]){
        if(quota>size)continue;
        Object.assign(ui,{quota,size});
        if(daily().filter(c=>c.fresh).length!==quota)throw Error('Quota');
      }
    });
    console.log('OK: stubbed local voice, listening, empty weak queue and session quotas.');
    assert.deepEqual(errors,[]);
    console.log('OK: progress, date validation, settings, CSV error/cancel/success/duplicate, Motor simulation and reload.');
  }finally{await browser.close()}
}
run().catch(e=>{console.error(e);process.exitCode=1});



