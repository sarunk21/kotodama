const assert = require('node:assert/strict');
const {launch,url} = require('./browser');

async function check(){
  const browser=await launch();
  try{
    const p=await browser.newPage({viewport:{width:320,height:640},reducedMotion:'reduce'});
    const errors=[],network=[];
    p.on('pageerror',e=>errors.push(e.message));
    p.on('request',r=>{if(!r.url().startsWith('file:'))network.push(r.url())});
    await p.goto(url);
    const click=async key=>p.locator(`[data-do="${key}"]:visible`).first().click({timeout:3000});
    const includes=async (selector,text)=>assert.ok((await p.locator(selector).innerText()).includes(text),selector+' expected '+text);
    await click('route');
    await includes('.details','Target pribadi');
    await click('route');
    await click('start');
    await click('note');
    await p.locator('textarea').fill('Catatan <uji> & contoh');
    await click('save');
    await includes('.story','Catatan <uji>');
    await click('test');
    await click('leave');
    await click('route');
    await click('resume');
    assert.equal(await p.locator('.choices').count(),1);
    assert.equal(await p.locator('[data-do=speak]').count(),0);
    for(let i=1;i<=24;i++){
      if(await p.locator('.sign').count())await click('test');
      await includes('.counter',i+' dari 24');
      const correct=await p.evaluate(()=>options().indexOf(item()));
      if(i===7){
        await click('pick'+((correct+1)%4));
        await includes('.verdict','Belum tepat');
        await includes('.counter','1 perlu diulang');
        await click('leave');
        await includes('.today','8 dari 24');
        await click('resume');
        continue;
      }
      if(i===19){
        await click('unknown');
        await includes('.verdict','Ini jawabannya');
        await includes('.counter','2 perlu diulang');
        assert.equal(await p.locator('.pair>div').count(),1);
      }else{
        await click('pick'+correct);
        await includes('.verdict','Benar');
      }
      await click('next');
    }
    for(let i=1;i<=2;i++){
      await includes('.counter','Ulangan '+i+' dari 2');
      await click('pick'+await p.evaluate(()=>options().indexOf(item())));
      if(i===1){
        await click('leave');
        await includes('.today','Lanjutkan ulangan · 2 dari 2');
        await click('resume');
      }else await click('next');
    }
    await includes('.score','22 dari 24 benar');
    await includes('.score','2 dari 2');
    assert.equal(await p.locator('.wrongrow').count(),2);
    await click('again');
    await click('unknown');await click('next');await click('unknown');await click('next');
    await includes('.score','0 dari 2 benar');
    await click('home');
    await click('menu');
    await click('quick');
    await includes('.counter','1 dari 5');
    await p.evaluate(()=>{
      function confirm(ok,msg){if(!ok)throw Error(msg)}
      for(const failures of [0,1,5]){
        start(cards.slice(0,5));
        for(let i=0;i<5;i++){
          if(screen==='17')dispatch('test');
          confirm(screen==='02','question');
          if(i<failures)dispatch('unknown');else answer(item());
          dispatch('next');
        }
        for(let i=0;i<failures;i++){
          confirm(session.retry && active().length===failures,'retry size');
          dispatch('unknown');dispatch('next');
        }
        confirm(screen===(failures?'04':'19') && finished.misses.length===failures,'score');
      }
      for(let i=0;i<4;i++){
        preview('02');
        const pick=options()[i];
        dispatch('pick'+i);
        confirm($('.pair').innerText.includes(pick.read),'choice mismatch');
      }
      preview('01');
    });
    await click('menu');
    await p.keyboard.press('Escape');
    assert.equal(await p.locator('dialog[open]').count(),0);
    assert.equal(await p.evaluate(()=>document.activeElement.dataset.do),'menu');
    console.log('OK: 24 questions, 2 retries, resume, optional practice, story, 5-question edge cases, dialog.');
    const issues=[];
    for(const [width,height] of [[320,640],[390,844],[1180,960]]){
      await p.setViewportSize({width,height});
      for(const scale of [100,130]){
        for(const night of [false,true]){
          const problems=await p.evaluate(({scale,night})=>{
            const problems=new Set();
            document.documentElement.style.fontSize=scale+'%';
            if(dark!==night)dispatch('theme');
            function inspect(label){
              const main=$('main');
              if(main.scrollWidth>main.clientWidth+1)problems.add(label+' overflow main');
              for(const el of document.querySelectorAll('.phone button,.phone .story,.phone .pair>div,.phone .wrongrow,.phone .stops,.phone .statusline,.phone .details,.phone footer,.phone header,.phone nav,.phone .today')){
                const r=el.getBoundingClientRect();
                if(!r.width)continue;
                if(el.tagName==='BUTTON'&&(r.width<43.99||r.height<43.99))problems.add(label+' target '+el.dataset.do);
                if(el.clientWidth&&el.scrollWidth>el.clientWidth+1)problems.add(label+' overflow '+(el.dataset.do||el.className));
                if(!main.contains(el)&&r.bottom>$('.phone').getBoundingClientRect().bottom+1)problems.add(label+' bottom');
              }
              if(label==='02'&&scale===100&&$('.choice:last-child').getBoundingClientRect().bottom>main.getBoundingClientRect().bottom)problems.add('fourth below fold');
            }
            for(const id of order){preview(id);inspect(id)}
            preview('01');dispatch('route');inspect('expanded');
            start();
            while(screen!=='04'){
              if(screen==='17'){inspect('intro');dispatch('test')}
              inspect('question');
              const wrong=options().find(c=>c!==item());
              answer(wrong);inspect('wrong');
              dispatch('next');
            }
            inspect('all missed');
            return [...problems];
          },{scale,night});
          if(problems.length)issues.push({width,scale,night,problems});
        }
      }
    }
    const audit = await p.evaluate(()=>{
      const luminance=rgb=>rgb.match(/\d+/g).slice(0,3).reduce((sum,v,i)=>{
        const c=v/255;
        return sum+[.2126,.7152,.0722][i]*(c<=.04045?c/12.92:((c+.055)/1.055)**2.4);
      },.05);
      const result={min:Infinity,count:0,failures:[]};
      for(const night of [false,true]){
        if(night!==dark)dispatch('theme');
        for(const id of [...order,'expanded','right','unknown']){
          if(id==='expanded'){preview('01');dispatch('route')}
          else if(id==='right'||id==='unknown'){preview('02');dispatch(id==='right'?'pick2':'unknown')}
          else preview(id);
          for(const el of document.querySelectorAll('#app *')){
            if(!el.getBoundingClientRect().height||![...el.childNodes].some(t=>t.nodeType===3&&t.textContent.trim()))continue;
            const style=getComputedStyle(el);
            let ancestor=el;
            while(ancestor && getComputedStyle(ancestor).backgroundColor==='rgba(0, 0, 0, 0)')ancestor=ancestor.parentElement;
            const ratio=luminance(style.color)/luminance(getComputedStyle(ancestor).backgroundColor);
            const contrast=Math.max(ratio,1/ratio);
            result.min=Math.min(result.min,contrast);
            result.count++;
            if(contrast<4.5)result.failures.push([id,el.innerText,contrast]);
          }
        }
      }
      return result;
    });
    assert.deepEqual(audit.failures,[]);
    console.log('Contrast:',audit.count,'samples, minimum',audit.min.toFixed(2));
    assert.deepEqual(errors,[]);assert.deepEqual(network,[]);
    assert.deepEqual(issues,[]);
    console.log('OK: 3 viewports × 2 font sizes × 2 themes, 44px targets, zero network requests.');
  }finally{await browser.close()}
}
check().catch(e=>{console.error(e);process.exitCode=1});

