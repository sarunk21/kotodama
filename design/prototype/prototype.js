/* Offline playback. Never writes to the app, disk or network. */
'use strict';
const el=id=>document.getElementById(id);
const phone=el('phone'), stage=el('stage'), scroller=el('scroll'), dock=el('dock');
const wide=matchMedia('(min-width:600px) and (max-height:540px) and (orientation:landscape)');
const progressWide=matchMedia('(min-width:540px) and (max-height:540px) and (orientation:landscape), (min-width:600px) and (pointer:coarse)');
const progressTall=matchMedia('(min-width:600px) and (min-height:680px) and (pointer:coarse)');
const narrow=matchMedia('(max-width:760px), '+wide.media), dark=matchMedia('(prefers-color-scheme:dark)');
const state={theme:0}, trace=[], known=new Set(), notes=new Map();
const entries=createBoards(fixtures);
const playlist=['あそこ','行く','学校','先生','待つ'];
const extra={22:15,7:42,42:43,43:42};
const drills=[2,28,30,39,47,86,92];
const feedback=[3,23,24,34,35];
const daily=[17,2,...feedback,4,19];
const deck={
  '行く':['帰る','行く','来る','歩く'],
  '駅':['学校','朝','駅','足'],
  '先生':['先生','学生','図書館','学校']
};
function startRun(first,review=false,where=2,kind="daily"){
  trace.length=0;
  state.run={kind,first,queue:[...first],at:0,missed:[],review,start:Date.now(),options:deck[first[0]]};
  delete state.result;
  if(kind==='daily')delete state.paused;
  openScreen(where,true);
}
function answer(index){
  const run=state.run;
  const key=run.queue[run.at];
  const other=run.options[index]||null;
  run.choice=index;
  if(other!==key&&run.at<run.first.length){
    run.missed.push([key,other]);
    run.queue.push(key);
  }
  const dest=other===key?23:!other?24:[34,3,3,35][index];
  openScreen(dest,true);
}
function advance(){
  const run=state.run;
  if(run.at+1<run.queue.length){
    run.at++;
    run.options=deck[run.queue[run.at]];
    delete run.choice;
    return openScreen(2,true);
  }
  state.result={kind:run.kind,count:run.first.length,missed:run.missed,review:run.review,
    minutes:Math.max(1,Math.round((Date.now()-run.start)/60000))};
  if(run.kind==='daily'||state.completed)state.completed=(state.completed||0)+run.queue.length;
  delete state.run;
  trace.length=0;
  openScreen(state.result.missed.length?4:19,true);
}
let id=1, palette, timeout, graph, note, field, noteCount;
const word=()=>state.word||'先生';
const pct=(x,w)=>100*x/w+'%';
const color=key=>palette[key]||key||'transparent';

function notify(message) {
  clearTimeout(timeout);
  el('notice').textContent=message;
  timeout=setTimeout(()=>el('notice').textContent='',3100);
}
function speak(term){
  const synth=window.speechSynthesis;
  const voice=synth?.getVoices().find(v=>v.localService&&/^ja\b/.test(v.lang));
  if(!voice)return notify('Suara Jepang luring belum tersedia di peramban ini.');
  synth.cancel();
  const utterance=new SpeechSynthesisUtterance(term);
  Object.assign(utterance,{lang:'ja-JP',voice,rate:.88});
  synth.speak(utterance);
}
function openScreen(next,replace=false) {
  if(!entries.screens[next])return;
  if(!replace&&next!==id)trace.push(id);
  if(next!==10&&state.playing) {
    state.playing=false;
    window.speechSynthesis?.cancel();
  }
  const wasWide=wideProgress(id);
  id=Number(next);
  if(narrow.matches||wideProgress(id))el('tools').open=false;
  else if(wasWide)el('tools').open=true;
  notify('');
  render();
}
let progressReturnOffset;
function goBack(fallback=1){
  const fromCheck=quickCheck(id);
  const trigger=[123,124,125].includes(id)?'more-practice':
    fromCheck?(id>=132?'particles':'pairs'):id===26?'quit':field?'note:'+note:null;
  openScreen(trace.pop()||fallback,true);
  if(!trigger)return;
  const button=phone.querySelector('[data-action="'+CSS.escape(trigger)+'"]');
  if(fromCheck&&button&&id===15&&progressReturnOffset!==undefined){
    // Restore the tapped row, even if the layout changed while answering.
    const offset=Math.max(0,Math.min(progressReturnOffset,scroller.clientHeight-button.offsetHeight));
    scroller.scrollTop+=button.getBoundingClientRect().top-scroller.getBoundingClientRect().top-offset;
    button.focus({preventScroll:true});
  }else button?.focus();
  if(fromCheck)progressReturnOffset=undefined;
}
function rotate(list,current,delta){
  return list[(list.indexOf(current)+Number(delta)+list.length)%list.length];
}
function act(n){
  const [a,k,v]=n.action.split(':');
  if(a==='stats'){
    state.statsOpen=el('statistics').hidden;
    const toggle=phone.querySelector('[data-action="stats"]');
    toggle.setAttribute('aria-expanded',String(state.statsOpen));
    el('statistics').hidden=!state.statsOpen;
    if(state.statsOpen)scroller.scrollTop+=toggle.getBoundingClientRect().top-scroller.getBoundingClientRect().top;
    return;
  }
  if(id===15&&(a==='particles'||a==='pairs')){
    if(a==='particles')state.statsOpen=true;
    const button=phone.querySelector('[data-action="'+a+'"]');
    progressReturnOffset=button.getBoundingClientRect().top-scroller.getBoundingClientRect().top;
  }
  if(quickCheck(id)){
    if(a==='back'||n.to===15)return goBack(15);
    return openScreen(n.to,true);
  }
  if(a==='weak')return startRun(['行く','先生'],true,2,'weak');
  if(a==='bonus'){
    startRun(Object.keys(deck),false,17);
    return notify('Contoh tiga kartu. Kuota tambahan hanya berlaku di aplikasi.');
  }
  if(a==='start'&&n.to===17)return startRun(Object.keys(deck),false,17);
  if(a==='resume'){
    if(!state.paused)return startRun(Object.keys(deck));
    const frozen=state.paused;
    state.run=frozen.run;
    delete state.paused;
    trace.length=0;
    return openScreen(frozen.id,true);
  }
  if(a==='go'&&n.to===2&&id===17&&!state.run)return startRun(Object.keys(deck));
  if((a==='answer'||a==='unknown')&&k==='2'){
    if(!state.run)state.run={kind:'daily',first:Object.keys(deck),queue:Object.keys(deck),at:0,missed:[],review:false,start:Date.now(),options:deck['行く']};
    return answer(a==='unknown'?-1:Number(v));
  }
  if(a==='advance'&&state.run&&feedback.includes(id))return advance();
  switch(a){
    case 'back': case 'return': return goBack(n.to);
    case 'exit': {
      const origin=trace.at(-1)||2;
      state.paused={id:origin,run:state.run};
      delete state.run;
      trace.length=0;
      return openScreen(76,true);
    }
    case 'filter': delete state.query; break;
    case 'word': state.word=k;return openScreen(6);
    case 'symbol': state.symbol=k;return openScreen(13);
    case 'step': state.word=rotate(entries.library,word(),k);return openScreen(6,true);
    case 'note': state.noteTerm=k;return openScreen(27);
    case 'save': {
      if(!field.value.trim())return field.focus();
      notes.set(note,field.value.trim());
      if(id===46){if(trace.at(-1)===31)trace.pop();goBack(6);}
      else goBack(n.to);
      return notify('Cerita untuk '+note+' tersimpan di tab ini.');
    }
    case 'known':
      if(known.has(word()))known.delete(word());else known.add(word());
      return goBack(6);
    case 'set':
      if(['script','group','level'].includes(k)&&v!=='0')return notify('Contoh ini memakai Hiragana Dasar dan target N5.');
      state[k]=Number(v);
      return render(true,n.action);
    case 'toggle': state[k]=!n.pressed;return render(true,n.action);
    case 'speak':return speak(n.action.slice(6));
    case 'play':
      state.playing=!state.playing;
      if(state.playing)speak(state.playWord||playlist[0]);else window.speechSynthesis?.cancel();
      return render(true,n.action);
    case 'track':
      state.playWord=rotate(playlist,state.playWord||playlist[0],k);
      speak(state.playWord);
      return render(true,n.action);
    case 'kana': if(!n.to)return speak(k);break;
    case 'mnemonic': {
      const card=fixtures.kanji.find(x=>x.term===(id===41?'一':state.symbol||'待'));
      return notify(card.mnemonic||'Tidak ada catatan di contoh kartu ini.');
    }
    case 'guide':return speak('わ');
    case 'free':
      if(n.to===2)startRun(Object.keys(deck),true,2,'free');
      else openScreen(n.to);
      return notify('Contoh latihan. Jumlah dan audio sesi lengkap tersedia di aplikasi.');
    case 'day': case 'clear':
      goBack(n.to);
      return notify('Pratinjau target selesai. Tanggal contoh tetap 4 Juli 2027.');
    case 'key':return notify('Gunakan aplikasi untuk mengatur kunci. Jangan masukkan data pribadi di sini.');
    case 'export': case 'backup': case 'import': case 'file':return notify('Simulasi saja. Tidak ada file atau data yang diubah.');
    case 'lessons':return openScreen(5);
    case 'retry':return startRun(state.result?.missed.length?state.result.missed.map(row=>row[0]):['行く','駅'],true,2,state.result?.kind);
    case 'go':
      if(n.to===77&&['free','weak'].includes(state.result?.kind)){trace.length=0;return openScreen(state.paused?76:state.completed?77:1,true);}
      if(n.current!==undefined||[1,77].includes(n.to)){trace.length=0;return openScreen(n.to===1?(state.paused?76:state.completed?77:1):n.to,true);}
      break;
  }
  if(n.to)return openScreen(n.to);
  notify(n.name+' hanya ditampilkan sebagai contoh.');
}

let layoutWidth;
function node(n,parent,inert=false) {
  const active=n.action&&!inert;
  const editor=active&&['editor','search'].includes(n.action);
  const b=document.createElement(active&&!editor?'button':'span');
  b.className='layer '+n.type;
  let x=n.x,w=n.w;
  if(active&&w<60&&!/^(day:|filter)/.test(n.action)){
    const min=48*390/layoutWidth;
    if(w<min){x=Math.max(0,Math.min(parent.w-min,x+(w-min)/2));w=min;}
  }
  if(n.action==='filter'&&phone.clientWidth<375){
    const i=[5,36,16,11,12,37].indexOf(n.to);
    x=8+[0,63,122,181,253,312][i]; w=[63,59,59,72,59,62][i];
  }
  const height=n.type==='circle'&&!phone.classList.contains('home')?n.h*layoutWidth/390:n.h;
  Object.assign(b.style,{left:pct(x,parent.w),top:n.y+(n.h-height)/2+'px',width:pct(w,parent.w),height:height+'px',
    borderRadius:n.type==='circle'?'50%':(n.radius||0)+'px',color:color(n.color||'ink'),
    backgroundColor:color(n.fill)});
  if(n.type==='circle'&&parent.part==='stops'){
    Object.assign(b.style,{top:'50%',height:'auto',aspectRatio:'1',transform:'translateY(-50%)'});
  }
  if(n.stroke)b.style.boxShadow='inset 0 0 0 1px '+color(n.stroke);
  if(n.inert||n.name==='Sistem'){b.inert=true;b.setAttribute('aria-hidden','true');}
  if(n.dismiss)b.onclick=()=>goBack(n.dismiss);
  if(n.dialog){
    b.setAttribute('role','dialog');
    b.setAttribute('aria-modal','true');
    b.setAttribute('aria-label',n.name);
  }
  if(active&&!editor) {
    b.type='button';
    b.dataset.action=n.action;
    if(n.action.startsWith('note:')&&n.w===parent.w&&n.h===parent.h)b.style.borderRadius='inherit';
    b.setAttribute('aria-label',n.name);
    if(/^(answer|check):/.test(n.action)&&/^[ぁ-ヿ一-龯]+$/.test(n.name))b.lang='ja';
    if(n.fill==='primary'||parent.fill==='band')b.classList.add('on-ink');
    if(n.current)b.setAttribute('aria-current','page');
    if(n.pressed!==undefined)b.setAttribute('aria-pressed',String(n.pressed));
    b.disabled=!!n.disabled;
    b.onclick=()=>act(n);
  }
  if(n.name==='Kereta komuter')b.classList.add('train');
  if(n.type==='text'){
    b.textContent=n.value;
    if(n.jp)b.lang='ja';
    const size=parent.homeAction?n.size:Math.max(12,n.size*Math.min(1,layoutWidth/390));
    Object.assign(b.style,{fontSize:size+'px',fontWeight:n.weight,textAlign:n.align,lineHeight:n.height+'px',
      transformOrigin:n.align+' center'});
    if(n.value==='0/360'&&!inert)noteCount=b;
  } else if(n.type==='art'){
    b.style.backgroundColor='transparent';
    const svg=document.createElementNS('http://www.w3.org/2000/svg','svg');
    svg.setAttribute('viewBox','0 0 '+n.w+' '+n.h);
    svg.setAttribute('preserveAspectRatio','none');
    svg.setAttribute('aria-hidden','true');
    const art=document.createElementNS(svg.namespaceURI,'path');
    art.setAttribute('fill',color(n.fill));
    art.setAttribute('d',n.d);
    svg.append(art);b.append(svg);
  } else if(n.type==='icon'){
    const svg=document.createElementNS('http://www.w3.org/2000/svg','svg');
    const path=document.createElementNS(svg.namespaceURI,'path');
    svg.setAttribute('viewBox','0 0 24 24');
    svg.setAttribute('aria-hidden','true');
    for(const [key,value] of Object.entries({d:fixtures.icons[n.name],fill:n.name==='Play'?'currentColor':'none',
      stroke:'currentColor','stroke-width':'1.8','stroke-linejoin':'round','stroke-linecap':'round'}))path.setAttribute(key,value);
    svg.append(path);b.append(svg);
  }
  // Let home copy take intrinsic space. The drawing keeps its own coordinate system.
  if(n.part&&(phone.classList.contains('home')||phone.classList.contains('progress'))){
    b.dataset.part=n.part;
    for(const key of ['left','top','width','height','lineHeight','fontSize'])b.style[key]='';
    // Align station labels with their native track coordinates at every width.
    if(n.part==='stop'){
      b.style.left=pct(n.x,parent.w);
      b.style.width=pct(n.w,parent.w);
    }
    if(n.part==='skyline')b.setAttribute('aria-hidden','true');
    if(n.part==='practice'){b.setAttribute('aria-haspopup','dialog');}
  }
  if((id===15||quickCheck(id))&&(n.flow||parent.flow)&&parent.flow!=='heat'){
    b.dataset.flow=n.flow||n.type;
    for(const key of ['left','top','width','height','lineHeight','fontSize'])b.style[key]='';
    if(n.type==='text')b.style.fontSize=n.size/16+'rem';
    if(n.fraction!==undefined){
      b.style.setProperty('--bar',n.h+'px');
      b.style.setProperty('--fraction',n.fraction);
    }
    if(n.name==='Kereta komuter'||n.flow==='heat'){
      b.style.aspectRatio=n.w+'/'+n.h;
      b.setAttribute('aria-hidden','true');
    }
    if(n.action)b.setAttribute('aria-label',[n.name,...n.children.filter(c=>c.value&&!n.name.includes(c.value)).map(c=>c.value)].join('. '));
    if(n.flow==='bar'||n.flow==='score'){
      b.setAttribute('role','group');
      b.setAttribute('aria-label',n.name);
    }
    if(n.type==='text'&&parent.flow==='check-heading'){
      b.setAttribute('role','heading');
      b.setAttribute('aria-level','1');
      b.id='check-title';
    }
    if(n.type==='text'&&parent.children[0]===n&&['destination','forecast','particles','activity'].includes(parent.flow)){
      b.setAttribute('role','heading');
      b.setAttribute('aria-level',parent.flow==='destination'?'1':'2');
    }
  }
  for(const child of n.children||[]){
    if(editor&&child.type==='text')continue;
    const item=node(child,n,inert||n.inert);
    if(id===15&&(n.flow==='heat'||n.name==='Kereta komuter'&&parent.flow==='destination')){
      item.style.top=pct(child.y,n.h);
      item.style.height=pct(child.h,n.h);
    }
    b.append(item);
  }
  if(editor){
    const search=n.action==='search';
    const input=document.createElement(search?'input':'textarea');
    input.className='field';
    input.maxLength=search?64:360;
    input.placeholder=search?n.name:n.children[0].value.replace('\n',' ');
    input.setAttribute('aria-label',n.name);
    if(search){
      input.type='search';
      input.value=state.query||'';
      input.oninput=e=>{
        if(e.isComposing)return;
        state.query=input.value;
        const pos=input.selectionStart;
        if(id!==5){trace.push(id);id=5;}
        render(true);
        const fresh=phone.querySelector('input');
        fresh.focus({preventScroll:true});fresh.setSelectionRange(pos,pos);
      };
      input.onkeydown=e=>{if(e.key==='Enter')input.blur();};
    }else{
      field=input;
      input.value=notes.get(note)||'';
      input.setAttribute('aria-label',n.name+' · '+note);
      input.oninput=()=>{
        if(noteCount)noteCount.textContent=input.value.length+'/360';
        const save=phone.querySelector('[data-action="save"]');
        if(save)save.disabled=!input.value.trim();
      };
    }
    b.append(input);
  }
  return b;
}
function quickCheck(id){return id>=126&&id<=134;}
function wideProgress(id){return (id===15||quickCheck(id))&&progressWide.matches;}
// Keep the editable board's text and actions. Let content determine the
// height of the question and give the answer grid its own space to the right.
function mountCheck(page,footer){
  const find=name=>page.children.find(n=>n.name===name);
  const part=(n,flow,parent=page)=>node({...n,flow},parent);
  if(!narrow.matches&&!progressWide.matches){
    const status=node(find('Sistem'),page);
    status.style.position='relative';
    stage.append(status);
  }
  const context=document.createElement('div'),controls=document.createElement('div');
  context.className='check-context';
  controls.className='check-controls';
  context.append(part(find('Judul'),'check-heading'));
  if(footer){
    const panel=find('Pembahasan');
    const [label,word,meaning]=panel.children;
    const card=part({...panel,children:[label,word]},'check-card');
    const explanation=part(meaning,'check-meaning',panel);
    if(progressWide.matches)controls.append(explanation);
    else card.append(explanation);
    context.append(card);
    const next=part(footer.children.find(n=>n.action),'check-next',footer);
    (progressWide.matches?controls:dock).append(next);
  }else{
    const panel=find('Soal');
    const children=[...panel.children].sort((a,b)=>a.y-b.y);
    context.append(part({...panel,children},'check-card'));
    for(const n of page.children.filter(c=>c.action)){
      controls.append(part(n,n.action==='check:?'?'check-skip':'check-choice'));
    }
  }
  controls.classList.toggle('review',Boolean(footer));
  const card=context.querySelector('[data-flow="check-card"]');
  card.id='check-content';
  const meaning=controls.querySelector('[data-flow="check-meaning"]');
  if(meaning)meaning.id='check-explanation';
  scroller.setAttribute('role','group');
  scroller.setAttribute('aria-labelledby','check-title');
  scroller.setAttribute('aria-describedby',meaning?'check-content check-explanation':'check-content');
  stage.append(context,controls);
}
function mountProgress(page,nav){
  if(!narrow.matches&&!progressWide.matches){
    const status=node(page.children.find(c=>c.name==='Sistem'),page);
    status.style.position='relative';
    stage.append(status);
  }
  const top=document.createElement('div'),bottom=document.createElement('div');
  top.className='progress-top';
  const overview=document.createElement('div'),actions=document.createElement('div');
  overview.className='progress-overview';
  actions.className='progress-actions';
  top.append(overview,actions);
  bottom.id='statistics';
  bottom.hidden=!(state.statsOpen??progressTall.matches);
  bottom.setAttribute('role','region');
  bottom.setAttribute('aria-label','Statistik latihan');
  for(const n of page.children.filter(c=>c.flow)){
    const item=node(n,page);
    if(n.flow==='mastery'){
      const table=document.createElement('div');
      table.setAttribute('role','table');
      table.setAttribute('aria-label',n.name);
      const rows=item.querySelectorAll('[data-flow="subject"]');
      rows.forEach((row,i)=>{
        row.setAttribute('role','row');
        for(const cell of row.querySelectorAll('.text')){
          cell.setAttribute('role',!i?'columnheader':cell===row.querySelector('.text')?'rowheader':'cell');
        }
        table.append(row);
      });
      item.prepend(table);
    }
    (n.action?actions:overview).append(item);
  }
  const toggle=top.querySelector('[data-action="stats"]');
  toggle.setAttribute('aria-expanded',String(!bottom.hidden));
  toggle.setAttribute('aria-controls',bottom.id);
  const details=graph.screens[22];
  for(const n of details.children.filter(c=>c.flow))bottom.append(node(n,details));
  stage.append(top,bottom);
  mountTabs(page,nav,false);
}
function mountTabs(page,nav,behind){
  const tabs=node({...nav,part:'tabs',children:nav.children.filter(n=>n.action).map(n=>({
    ...n,part:'tab',children:n.children.map(c=>({...c,part:'tab-'+c.type}))
  }))},page,behind);
  tabs.setAttribute('role','navigation');
  tabs.setAttribute('aria-label',nav.name);
  dock.append(tabs);
}
// Reflow the editable board's content without changing its destinations.
function mountHome(page,menu){
  const behind=Boolean(menu);
  const board=menu?graph.screens[menu.dismiss]:page;
  const part=(n,key,parent=board)=>node({...n,part:key},parent,behind);
  const find=name=>board.children.find(n=>n.name===name);
  const day=board.children.find(n=>n.part==='day');
  if(!narrow.matches)stage.append(part(find('Sistem'),'clock'));
  const banner=node(day,board,behind);
  stage.append(banner);
  const route=board.children.find(n=>n.part==='route');
  const track=node(route,board,behind);
  (wide.matches?dock:stage).append(track);
  dock.append(node(board.children.find(n=>n.part==='practice'),board,behind));
  const launch=find('Mulai sesi').children[0];
  const primary=part({...launch,children:launch.children.map(n=>({...n,part:n.type==='text'?'action-label':'action-arrow'}))},'primary');
  dock.append(primary);
  const nav=find('Navigasi utama');
  mountTabs(board,nav,behind);
  banner.style.setProperty('--ratio',banner.clientWidth/day.w);
  if(!menu)return;

  const overlay=document.createElement('div');
  overlay.id='practice-menu';
  overlay.style.backgroundColor=menu.fill;
  overlay.onclick=e=>{if(e.target===overlay)goBack(menu.dismiss);};
  const sheet=page.children.find(n=>n.dialog);
  const dialog=node({...sheet,radius:0,part:'sheet',children:[]},page);
  dialog.style.borderRadius='';
  const heading=document.createElement('div');
  heading.className='sheet-heading';
  const list=document.createElement('div');
  list.className='sheet-list';
  for(const n of sheet.children){
    if(n.type==='text')heading.append(node({...n,part:'sheet-title'},sheet));
    else if(n.action==='return')heading.append(node({...n,part:'close'},sheet));
    else if(n.action){
      const children=n.children.filter(c=>c.type!=='rect').map(c=>({...c,
        part:c.type==='icon'?(c.name==='ChevronRight'?'chevron':'symbol'):
          c.value===n.name?'choice-title':'choice-detail'}));
      const item=node({...n,part:'choice',children},sheet);
      const detail=item.querySelector('[data-part=choice-detail]');
      if(detail)item.setAttribute('aria-description',detail.textContent);
      list.append(item);
    }
  }
  dialog.append(heading,list);
  overlay.append(dialog);
  phone.append(overlay);
}

// Interpolate vertical spacing without reducing the touch targets.
function fitPanel(panel,ratio,height,positions){
  const fit=(full,small)=>Math.round(full+(small-full)*ratio);
  panel.h=fit(panel.h,height);
  for(const child of panel.children){
    if(positions[child.y]!==undefined)child.y=fit(child.y,positions[child.y]);
  }
}
function fitDetail(panel,ratio){
  if(panel.name===fixtures.labels.DETAIL_USER_NOTE_EYEBROW){
    fitPanel(panel,ratio,72,{});
    const row=panel.children[0];
    const dy=Math.round((row.h-panel.h)/2);
    row.h=panel.h;
    for(const c of row.children)c.y-=dy;
  }else{
    // Leave a full line for the reading above the Japanese example.
    fitPanel(panel,ratio,100,{15:5,34:24,54:42,89:74});
  }
}
function fitIntro(panel,ratio,height,termY,size){
  fitPanel(panel,ratio,height,{65:termY,178:height-38,192:height-29});
  const term=panel.children.find(c=>c.size===72);
  term.size=Math.round(72+(size-72)*ratio);
  term.height=term.h=Math.ceil(term.size*1.32);
}
// Reuse the same nodes in landscape so rotation never restarts a session.
function mountSession(page,footer){
  const left=document.createElement('div'),right=document.createElement('div');
  left.className='session-context';
  right.className='session-detail';
  stage.append(left,right);
  const pane=(n,where)=>{
    const element=node(n,page);
    element.style.left=element.style.top='';
    element.style.position='relative';
    element.style.flexShrink='0';
    where.append(element);
    return element;
  };
  const question=page.id===2;
  const summary=page.id===4||page.id===19;
  const intro=page.id===17;
  const room=left.clientHeight-parseFloat(getComputedStyle(left).paddingBottom);
  const compact=(normal,min)=>Math.min(1,Math.max(0,(normal-room)/(normal-min)));
  if(intro||feedback.includes(page.id))right.classList.add('lesson');
  if(question)right.classList.add('answers');
  if(summary)left.classList.add('score');
  for(const n of page.children){
    if(n===footer||n.y<48||n.name==='Sistem')continue;
    if(question&&n.action){
      const choice=pane(n,right);
      choice.classList.add(n.action.startsWith('unknown')?'skip':'answer');
      continue;
    }
    // Each board has a different semantic split between task and detail.
    const leading=summary?n.name==='Judul'||n.name==='Hasil sesi'||n.name==='Kemajuan':
      intro?n.y<=354:n.y<=208;
    // Fit the comparison and progress card above the lower edge on short phones.
    if(intro&&n.y===112){
      fitIntro(n,compact(406,268),136,43,42);
    }else if(intro&&n.y===354){
      fitPanel(n,compact(406,268),60,{15:4,14:3,51:30,66:35,63:33});
    }else if(!leading&&(intro||feedback.includes(page.id))){
      fitDetail(n,compact(306,260));
    }else if(n.name==='Hasil jawaban'){
      fitPanel(n,compact(284,268),80,{25:23,29:27,14:9,17:12,45:39});
    }
    if(n.name==='Perbandingan'||n.name==='Kartu yang diingat'){
      const positions=n.name==='Perbandingan'
        ? {15:4,45:23,100:66,144:92}
        : {20:0,22:8,94:60,126:84,114:68};
      const ratio=compact(346,276);
      n.h-=70*ratio;
      for(const c of n.children){
        if(c.name==='Pemisah')c.h-=70*ratio;
        else if(positions[c.y]!==undefined)c.y+=(positions[c.y]-c.y)*ratio;
      }
    }
    const element=pane(n,leading?left:right);
    if(n.type==='text')element.classList.add('session-note');
    if(n.name==='Kemajuan')element.classList.add('gain');
  }
  if(footer){
    const bar=document.createElement('div');
    bar.className='session-actions';
    for(const action of footer.children.filter(n=>n.action))pane(action,bar);
    stage.append(bar);
  }
}

// Keep the example and note action together on compact portrait phones.
function fitLesson(p,available){
  const intro=p.id===17;
  const limit=intro?652:596;
  const ratio=Math.min(1,Math.max(0,(limit+12-available)/(limit-(intro?500:478))));
  if(!ratio)return;
  const fit=(full,small)=>Math.round(full+(small-full)*ratio);
  let end=104,previous=104;
  for(const n of p.children){
    if(n.y<104||n.name==='Aksi sesi')continue;
    const top=n.y;
    const gap=top-previous;
    previous=top+n.h;
    const resize=(height,positions)=>fitPanel(n,ratio,height,positions);
    if(intro&&top===112){
      fitIntro(n,ratio,164,50,52);
    }else if(intro&&top===354){
      resize(76,{15:8,14:8,51:37,66:46,63:45});
    }else if(n.name==='Hasil jawaban'){
      resize(72,{25:20,29:24,16:12,14:8,17:12,45:39});
    }else if(n.name==='Perbandingan'){
      resize(154,{15:10,45:34,100:82,144:119});
      for(const c of n.children)if(c.name==='Pemisah')c.h=n.h-32;
    }else if(n.name==='Kartu yang diingat'){
      resize(154,{20:10,22:12,94:79,126:109,114:94});
    }else{
      fitDetail(n,ratio);
    }
    n.y=end+fit(gap,top===104?0:8);
    end=n.y+n.h;
  }
  p.contentEnd=end+10;
}

function render(keep=false,focus){
  const y=scroller.scrollTop;
  const draft=keep&&field?field.value:null;
  const focused=keep&&phone.contains(document.activeElement)?document.activeElement:null;
  const night=state.theme===2||(!state.theme&&dark.matches);
  palette=night?fixtures.dusk:fixtures.washi;
  document.documentElement.style.colorScheme=night?'dark':'light';
  for(const [key,val] of Object.entries(palette))document.documentElement.style.setProperty('--'+key,val);
  if([74,75,83].includes(id))state.word=({74:'行く',75:'待つ',83:'駅'})[id];
  state.known=known.has(word());
  note=({70:'行く',71:'待',72:'待つ',73:'一',81:'行く',82:'待つ',85:'駅',46:word()})[id]||state.noteTerm||word();
  const practiceMenu=[123,124,125].includes(id);
  const home=practiceMenu||[1,76,77,78].includes(id);
  phone.classList.toggle('home',home);
  phone.classList.toggle('progress',id===15);
  const check=quickCheck(id);
  phone.classList.toggle('quick',check);
  phone.classList.toggle('wide',home?wide.matches:wideProgress(id));
  const split=wide.matches&&daily.includes(id);
  phone.classList.toggle('split',split);
  layoutWidth=split?phone.clientWidth/2:phone.clientWidth;
  const oldMenu=el('practice-menu');
  const menuOffset=oldMenu?.querySelector('.sheet-list').scrollTop||0;
  oldMenu?.remove();
  scroller.inert=dock.inert=el('tools').inert=practiceMenu;
  graph=createBoards(fixtures,home?{...state,homeOnly:true}:state);
  const p=graph.screens[id];
  const modal=p.children.some(n=>n.dialog);
  const footer=p.children.find(n=>['Navigasi utama','Aksi sesi'].includes(n.name));
  const origin=trace.at(-1);
  if(!practiceMenu&&modal&&origin&&!graph.screens[origin].children.some(n=>n.dialog)){
    p.children[0].children=graph.screens[origin].children;
  }
  const session=daily.includes(id);
  const small=home?narrow.matches:phone.clientHeight<795||session&&narrow.matches;
  const hideStatus=small&&!modal?48:0;
  const inset=parseFloat(getComputedStyle(phone).getPropertyValue('--gesture-inset'))||0;
  const trim=session&&small&&footer?footer.h-(id===4?120:68)-Math.max(12,inset):small&&!modal?30:0;
  if(!split&&(id===17||feedback.includes(id))){
    fitLesson(p,phone.clientHeight-footer.h+trim+hideStatus-48);
  }
  if(id===33&&phone.clientWidth<345){
    const cal=p.children.at(-1).children.find(n=>n.name==='Kalender');
    cal.x=4;cal.w=382;
    for(const n of cal.children){n.x*=382/350;n.w*=382/350;}
  }
  // Fit every answer and the skip action above the gesture area on short phones.
  const shortfall=Math.min(1,Math.max(0,(758-phone.clientHeight)/162));
  const shrink=(value,limit)=>Math.round(value-(value-limit)*shortfall);
  if(shortfall&&(id===20||id===21)){
    // Preserve a tappable strip of backdrop as well as the close button.
    const sheet=p.children.find(n=>n.dialog);
    const height=shrink(sheet.h,id===20?526:536);
    sheet.y+=sheet.h-height;
    sheet.h=height;
    for(const n of sheet.children){
      if(id===20&&n.action==='free')n.y=shrink(n.y,420);
      if(id===21&&n.y>=212){
        const offset=n.y>=464?78:n.y>=369?54:n.y>=318?42:20;
        n.y=shrink(n.y,n.y-offset);
      }
    }
  }
  if(shortfall&&drills.includes(id)){
    const particle=id===39,grid=![2,28,86,92].includes(id);
    const q=p.children.find(n=>n.y===(particle?116:112));
    q.h=shrink(q.h,176);
    if(particle){
      for(const n of q.children)n.y=shrink(n.y,n.y<40?12:n.y<80?40:n.y===108?78:n.y===128?96:n.y===149?117:136);
    }else{
      q.children.at(-1).y=shrink(222,143);
      q.children.at(-3).y=shrink(200,136);
      const prompt=q.children.at(-2);
      prompt.y=shrink(prompt.y,prompt.size>=72?37:61);
      if(prompt.size>=72){
        prompt.size=shrink(prompt.size,62);
        prompt.height=prompt.h=Math.ceil(prompt.size*1.32);
      }
    }
    const options=p.children.filter(n=>n.y>=400);
    options.slice(0,4).forEach((b,i)=>{
      b.y=shrink(b.y,300+(grid?Math.floor(i/2)*134:i*67));
      b.h=shrink(b.h,grid?122:59);
      if(!grid)for(const n of b.children)n.y=Math.round((b.h-n.h)/2);
    });
    const skip=options.at(-1);
    skip.y=shrink(skip.y,570);
    p.h=skip.y+skip.h+38;
  }
  if(split&&(id===4||id===19)&&phone.clientHeight<336){
    const result=p.children.find(n=>n.name==='Hasil sesi');
    const progress=p.children.find(n=>n.name==='Kemajuan');
    result.h=144;
    result.children[0].y=2;
    result.children[1].y=64;
    result.children.at(-1).y=96;
    progress.h=88;
    for(const n of progress.children)n.y-=n.y>65?14:n.y>30?12:6;
  }else if(!split&&shortfall&&id===4){
    const result=p.children.find(n=>n.name==='Hasil sesi');
    const progress=p.children.find(n=>n.name==='Kemajuan');
    const list=p.children.find(n=>n.name===fixtures.labels.SUMMARY_MISSED_HEADER);
    const message=p.children.find(n=>n.type==='text');
    result.h=shrink(174,112);
    result.children[0].y=shrink(12,2);
    result.children[0].size=shrink(48,32);
    result.children[0].height=result.children[0].h=shrink(64,42);
    result.children[1].y=shrink(76,44);
    result.children[2].y=shrink(12,0);
    result.children.at(-1).y=shrink(115,80);
    progress.y=shrink(258,212);
    progress.h=shrink(114,80);
    for(const n of progress.children)n.y=shrink(n.y,n.y>65?44:n.y>30?n.y-14:6);
    list.y=shrink(384,296);
    const rows=list.children.filter(n=>n.action);
    if(rows.length===3){
      const rowHeight=shrink(60,50);
      const first=shrink(44,38);
      list.children[0].y=shrink(12,8);
      rows.forEach((row,i)=>{
        row.y=first+i*rowHeight;
        row.h=rowHeight;
        for(const c of row.children)if(c.y)c.y-=Math.round((60-rowHeight)/2);
      });
      list.h=first+rowHeight*rows.length+2;
    }
    if(message)message.y=list.y+list.h+8;
    p.contentEnd=(message?message.y+message.h:list.y+list.h)+8;
  }
  field=null;noteCount=null;
  stage.replaceChildren();dock.replaceChildren();
  for(const attr of ['role','aria-labelledby','aria-describedby'])scroller.removeAttribute(attr);
  const extent=p.contentEnd||footer?.y||p.h;
  const reflow=home||id===15||check;
  stage.style.height=reflow?'auto':(extent-hideStatus-(footer?0:trim))+'px';
  dock.style.height=reflow?'auto':(footer?footer.h-trim:0)+'px';
  if(check){
    mountCheck(p,footer);
  }else if(id===15){
    mountProgress(p,footer);
  }else if(home){
    const shade=practiceMenu?p.children.find(n=>n.dismiss):null;
    const base=shade&&[1,76,77,78].includes(origin)?{...shade,dismiss:origin}:shade;
    mountHome(p,base);
    if(practiceMenu&&keep)el('practice-menu').querySelector('.sheet-list').scrollTop=menuOffset;
  }else if(split){
    stage.style.height='100%';
    dock.style.height='0';
    mountSession(p,footer);
  }else for(const n of p.children){
    if(n===footer)dock.append(node({...n,y:0},p));
    else if(n.name!=='Sistem'||!hideStatus)stage.append(node({...n,y:n.y-hideStatus},p));
  }
  if(field){
    if(draft!==null)field.value=draft;
    field.oninput();
  }
  for(const row of phone.querySelectorAll('[data-action^="note:"]')){
    const term=row.dataset.action.slice(5);
    if(!notes.has(term))continue;
    const copy=row.querySelectorAll('.text');
    if(copy.length<3)continue;
    copy[1].textContent=notes.get(term).replace(/\s+/g,' ');
    copy[1].classList.add('note-preview');
    copy[2].textContent=fixtures.labels.DETAIL_STORY_CHANGE;
    row.setAttribute('aria-label',copy[2].textContent+' cerita untuk '+term);
  }
  for(const t of phone.querySelectorAll('.text:not([data-part],[data-flow],.note-preview)')){
    if(t.scrollWidth>t.clientWidth+1)t.style.transform='scaleX('+t.clientWidth/t.scrollWidth+')';
  }
  scroller.scrollTop=keep||practiceMenu?y:modal?scroller.scrollHeight:0;
  el('pick').value=id;
  el('theme').selectedIndex=state.theme;
  el('previous').disabled=!trace.length;
  el('more').hidden=!extra[id];
  if(extra[id])el('more').textContent='Lihat '+entries.screens[extra[id]].name.slice(3);
  document.title=p.name+' · Kotodama';
  phone.setAttribute('aria-label',p.name);
  if(focused?.tagName==='TEXTAREA'&&field){
    field.focus({preventScroll:true});
    field.setSelectionRange(focused.selectionStart,focused.selectionEnd);
  }
  else if(focused?.dataset.action){
    const candidates=phone.querySelectorAll('[data-action="'+CSS.escape(focused.dataset.action)+'"]');
    const same=[...candidates].find(item=>item.ariaLabel===focused.ariaLabel);
    (same||candidates[0])?.focus({preventScroll:true});
  }
  else if(modal)phone.querySelector('[role="dialog"] [data-action="return"]')?.focus({preventScroll:true});
  else if(focus)phone.querySelector('[data-action="'+focus+'"]')?.focus({preventScroll:true});
  else if(!keep&&phone.contains(document.activeElement)===false&&document.activeElement===document.body)
    scroller.focus({preventScroll:true});
}
for(const p of Object.values(entries.screens))el('pick').add(new Option(p.name,p.id));
el('version').textContent='Prototipe v'+fixtures.labels.APP_VERSION;
el('tools').open=!narrow.matches;
el('theme').onchange=e=>{state.theme=e.target.selectedIndex;render(true);};
el('safe').onclick=e=>e.target.setAttribute('aria-pressed',String(phone.classList.toggle('guides')));
el('pick').onchange=e=>{
  delete state.symbol;delete state.word;delete state.noteTerm;delete state.query;
  delete state.paused;delete state.completed;delete state.run;delete state.result;trace.length=0;
  openScreen(+e.target.value);
};
el('previous').onclick=()=>goBack();
el('restart').onclick=()=>location.reload();
el('more').onclick=()=>openScreen(extra[id]);
document.addEventListener('keydown',e=>{
  const dialog=phone.querySelector('[role="dialog"]');
  if(e.key==='Tab'&&dialog){
    const controls=dialog.querySelectorAll('button:enabled,input,textarea');
    const first=controls[0],last=controls[controls.length-1];
    if(document.activeElement===(e.shiftKey?first:last)){
      e.preventDefault();
      (e.shiftKey?last:first).focus();
    }
  }
  if(e.repeat||e.isComposing)return;
  if(e.key==='Escape'){
    if(phone.querySelector('[data-action="quit"]'))openScreen(26);
    else goBack();
    return;
  }
  if(e.target.matches('input,textarea,select'))return;
  if(/^[1-4]$/.test(e.key))phone.querySelectorAll('[data-action^="answer:"],[data-action^="particle:"],[data-action^="check:"]:not([data-action="check:?"])')[Number(e.key)-1]?.click();
  if(e.altKey&&e.key==='ArrowDown'&&extra[id])openScreen(extra[id]);
});
narrow.onchange=()=>el('tools').open=!narrow.matches&&!wideProgress(id);
progressWide.onchange=()=>{
  if(id!==15&&!quickCheck(id))return;
  el('tools').open=!narrow.matches&&!wideProgress(id);
  render(true);
};
dark.onchange=()=>render(true);
let lastWidth=phone.clientWidth,lastHeight=phone.clientHeight;
new ResizeObserver(()=>{
  if(lastWidth===phone.clientWidth&&lastHeight===phone.clientHeight)return;
  lastWidth=phone.clientWidth;lastHeight=phone.clientHeight;
  if(field&&field===document.activeElement)field.scrollIntoView({block:'nearest'});
  else if(!document.activeElement.matches('input,textarea'))render(true);
}).observe(phone);
render();

