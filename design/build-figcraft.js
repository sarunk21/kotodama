#!/usr/bin/env node
// Generate native FigCraft boards and the offline prototype fixtures from one layout.
'use strict';

const fs = require('fs');
const os = require('os');
const path = require('path');
function hexToRgb(hex) {
  const clean = hex.replace('#', '');
  return [
    parseInt(clean.slice(0, 2), 16) / 255,
    parseInt(clean.slice(2, 4), 16) / 255,
    parseInt(clean.slice(4, 6), 16) / 255,
  ];
}

function luminance(hex) {
  const [r, g, b] = hexToRgb(hex).map((c) =>
    c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4)
  );
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrastRatio(fg, bg) {
  const l1 = luminance(fg);
  const l2 = luminance(bg);
  return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
}

const ICONS = {
  'Icon/Home':
    'M3 10.5L12 3L21 10.5V20A1 1 0 0 1 20 21H15V14H9V21H4A1 1 0 0 1 3 20Z',
  'Icon/BookOpen':
    'M2 5H8A4 4 0 0 1 12 9V20A3 3 0 0 0 9 17H2ZM22 5H16A4 4 0 0 0 12 9V20A3 3 0 0 1 15 17H22Z',
  'Icon/Settings':
    'M12 8.5A3.5 3.5 0 1 0 12 15.5A3.5 3.5 0 1 0 12 8.5ZM12 2V4.5M12 19.5V22M4.93 4.93L6.7 6.7M17.3 17.3L19.07 19.07M2 12H4.5M19.5 12H22M4.93 19.07L6.7 17.3M17.3 6.7L19.07 4.93',
  'Icon/ArrowLeft': 'M19 12H5M12 19L5 12L12 5',
  'Icon/X': 'M18 6L6 18M6 6L18 18',
  'Icon/Check': 'M5 12L9 16L19 6',
  'Icon/CheckCircle':
    'M12 22A10 10 0 1 0 12 2A10 10 0 1 0 12 22ZM8.5 12.5L11 15L15.5 9.5',
  'Icon/XCircle':
    'M12 22A10 10 0 1 0 12 2A10 10 0 1 0 12 22ZM15 9L9 15M9 9L15 15',
  'Icon/Flame':
    'M12 2C12 2 7 7.2 7 12.5A5 5 0 0 0 17 12.5C17 9.8 15.5 7.5 14 6C14 8 12.8 9.2 11.5 9.2C11.5 7.2 12 4.5 12 2Z',
  'Icon/Search': 'M11 19A8 8 0 1 0 11 3A8 8 0 1 0 11 19ZM21 21L16.65 16.65',
  'Icon/ChevronRight': 'M9 6L15 12L9 18',
  'Icon/Volume':
    'M11 5L6 9H2V15H6L11 19V5ZM15.54 8.46A5 5 0 0 1 15.54 15.54M19.07 4.93A10 10 0 0 1 19.07 19.07',
  'Icon/AlertTriangle':
    'M10.29 3.86L1.82 18A2 2 0 0 0 3.53 21H20.47A2 2 0 0 0 22.18 18L13.71 3.86A2 2 0 0 0 10.29 3.86ZM12 9V13M12 17H12.01',
  'Icon/BarChart': 'M6 20V12M12 20V4M18 20V9M3 20H21',
  'Icon/Headphones':
    'M3 18V12A9 9 0 0 1 21 12V18M21 19A2 2 0 0 1 19 21H18V15H21ZM3 19A2 2 0 0 0 5 21H6V15H3Z',
  'Icon/Bolt': 'M13 2L4 14H12L11 22L20 10H12Z',
};

const createBoards = require('./prototype/boards');
const app = path.resolve(__dirname, '../crates/app');
const source = fs.readFileSync(path.join(app, 'src/main.rs'), 'utf8');
const i18n = fs.readFileSync(path.join(app, 'src/i18n.rs'), 'utf8');
const layout = fs.readFileSync(path.join(__dirname, 'prototype/boards.js'), 'utf8');
const icons = Object.fromEntries(Object.entries(ICONS).map(([k,v]) => [k.slice(5),v]));
Object.assign(icons, {
  ArrowRight:'M5 12H19M12 5L19 12L12 19',
  Play:'M6 3L21 12L6 21Z', Pause:'M7 4V20M17 4V20',
  Previous:'M5 5V19M19 5L8 12L19 19Z', Next:'M19 5V19M5 5L16 12L5 19Z'
});

function palette(theme) {
  const css=source.split('.theme-'+theme+' {')[1].split('}')[0];
  return Object.fromEntries([...css.matchAll(/--([\w-]+):\s*(#[\dA-Fa-f]{6})/g)].map(m=>m.slice(1)));
}
const labels={};
for (const [,key] of layout.matchAll(/\bL\.(\w+)/g)) {
  const entry=i18n.match(new RegExp('pub const '+key+': &str =\\s*("(?:[^"\\\\]|\\\\.)*")'));
  if(!entry) throw Error('Missing i18n key: '+key);
  labels[key]=JSON.parse(entry[1]);
}
const cards=JSON.parse(fs.readFileSync(path.join(app,'assets/content.json'),'utf8'));
const examples='会う 青い 赤い 朝 足 行く 駅 学生 学校 先生 図書館 あそこ 待つ 持つ 招待 歩く 帰る 来る 食べる 水'.split(' ');
const words={};
for(const term of examples) {
  const c=cards.find(c=>c.kind==='kotoba' && c.term===term);
  if(!c) throw Error('Unknown fixture '+term);
  const example=c.example_jp?.replace(/\{([^|]+)\|[^}]+\}/g,'$1');
  words[term]={kana:c.reading_kana,romaji:c.reading_romaji,meaning:c.meaning_id,example,translation:c.example_id};
}
const kanji=cards.filter(c=>c.kind==='kanji'&&(c.deck_order<=15||[157,158,159].includes(c.deck_order)))
  .sort((a,b)=>a.deck_order-b.deck_order).map(c=>{
    const part=prefix=>c.note.split(' · ').find(s=>s.startsWith(prefix))?.slice(prefix.length).replace(/\.([ぁ-ヿ]+)/gu,'($1)')||'';
    return {term:c.term,level:c.jlpt_display,order:c.deck_order,meaning:c.meaning_id,
      kun:part('Kunyomi: '),on:part('Onyomi: '),strokes:c.reading_romaji.replace(' goresan · Radikal',' · radikal'),
      parts:c.components,mnemonic:c.mnemonic_id};
  });
const data={icons,labels,words,kanji,washi:palette('washi'),dusk:palette('dusk')};
const {screens,boards,outcomes}=createBoards(data,{},true);
const steps=[], links=[], checks=new Map(), interactions=[], targets=new Map();
const masters=new Map(), bindings=new Map(), styles=new Map(), frames={};
const ref=name=>({$ref:name});
function cmd(command,params) {
  const as='op'+steps.length;
  steps.push({command,params,as});
  return ref(as);
}
cmd('file.new',{name:'Kotodama '+labels.APP_VERSION});
cmd('page.rename',{id:1,name:'Design System'});
cmd('page.setBackground',{id:1,color:'#C7D2E3'});
const page=cmd('page.add',{name:'Screens'});
cmd('page.setBackground',{id:page,color:'#C7D2E3'});
cmd('design.configure',{radii:[0,2,3,4,6,9,10,12,14,16,18,20,22,24,40],brand:[data.washi.primary,data.dusk.primary]});
const collection=cmd('variable.createCollection',{name:'Indigo Ink',modes:['Indigo Terang','Indigo Gelap']});
const vars={};
for(const [name,light] of Object.entries(data.washi)) {
  vars[name]=cmd('variable.create',{collection,name:'color/'+name,type:'color',
    values:{'Indigo Terang':light,'Indigo Gelap':data.dusk[name]}});
}
const dimensions=cmd('variable.createCollection',{name:'Layout',modes:['390×844']});
for(const [name,value] of Object.entries({top:48,bottom:34,minTouch:48,bar:56,nav:68,gutter:20,space:8})) {
  cmd('variable.create',{collection:dimensions,name:'layout/'+name,type:'number',value});
}
function bind(id,field,key) {
  if(!key||key.startsWith('#'))return;
  if(!vars[key]) throw Error('Unknown colour '+key);
  const group=field+':'+key;
  if(!bindings.has(group))bindings.set(group,[]);
  bindings.get(group).push(id);
}
function trackTouchTarget(screen,n,x,y) {
  if(n.w<48||n.h<48||x<0||x+n.w>390||y<48||y+n.h>810)
    throw Error('Unsafe target '+[screen,n.name,x,y,n.w,n.h].join(' '));
  const others=targets.get(screen)||[];
  for(const t of others) {
    if(x<t.x+t.w && x+n.w>t.x && y<t.y+t.h && y+n.h>t.y)
      throw Error('Overlapping targets '+screen+': '+n.name+' / '+t.name);
  }
  others.push({...n,x,y});
  targets.set(screen,others);
  interactions.push(n);
}
function checkText(n,bg) {
  if(n.size<12)throw Error('Small label '+n.value);
  for(const mode of ['washi','dusk']) {
    const ratio=contrastRatio(data[mode][n.color],data[mode][bg]);
    if(!(ratio>=4.5))throw Error([mode,n.value,n.color,bg,ratio].join(' '));
    checks.set([mode,n.color,bg].join('/'),ratio);
  }
}
const textLayers=[];
function draw(n,parent,context={}) {
  const {screen=0,tx=0,ty=0,inert=false,background='bg'}=context;
  const x=parent?tx+n.x:0, y=parent?ty+n.y:0;
  const inactive=inert||n.inert;
  if(screen&&!inactive&&n.action) trackTouchTarget(screen,n,x,y);
  const dest=screen&&!inactive&&n.to&&n.to!==screen?n.to:null;
  if(dest&&!screens[dest])throw Error('Missing destination '+dest);
  const pos={parent,x:n.x,y:n.y};
  if(n.master&&!n.component) {
    const component=masters.get(n.master);
    if(!component)throw Error('Missing master '+n.master);
    const id=cmd('instance.create',{...pos,component});
    if(dest) links.push({id,dest,screen,action:n.action});
    return;
  }
  const base={...pos,name:n.name,select:false,width:n.w,height:n.h};
  let id,fill=n.fill,stroke=n.stroke;
  const props={};
  if(fill)props.fill=data.washi[fill]||fill;
  if(stroke)Object.assign(props,{stroke:data.washi[stroke],strokeWeight:1,strokeAlign:'inside'});
  if(n.radius)props.cornerRadius=n.radius;
  if(n.type==='text') {
    checkText(n,background);
    fill=n.color;
    const family=n.jp?'Yu Gothic UI':'Roboto';
    const name=family+' / '+n.size+' / '+n.weight;
    delete base.height;
    id=cmd('text.create',{...base,text:n.value,props:{fontFamily:family,fontSize:n.size,
      fontStyle:n.weight>=700?'Bold':n.weight>=500?'Medium':'Regular',
      fill:data.washi[fill],textAutoResize:'height',lineHeight:n.height,textAlign:n.align}});
    if(screen&&!inactive)textLayers.push({id,screen,text:n.value});
    if(!styles.has(name)) styles.set(name,[]);
    styles.get(name).push(id);
  } else if(n.type==='art') {
    id=cmd('vector.create',{...base,path:n.d,props});
  } else if(n.type==='icon') {
    const path=icons[n.name];
    if(!path) throw Error('Unknown icon '+n.name);
    if(n.name==='ChevronRight')base.width=n.w/2;
    if(n.name==='Play') {
      fill=n.color;
      props.fill=data.washi[fill];
    } else {
      stroke=n.color;
      Object.assign(props,{stroke:data.washi[stroke],fill:'none',strokeWeight:1.8,strokeCap:'round',strokeJoin:'round'});
    }
    id=cmd('vector.create',{...base,path,props});
  } else if(n.type==='frame') {
    id=cmd('frame.create',{...base,props:{fill:'none',...props,clip:true}});
    const paints=[];
    for(const child of n.children) {
      const cx=child.x+child.w/2, cy=child.y+child.h/2;
      const behind=paints.findLast(p=>cx>=p.x && cx<p.x+p.w && cy>=p.y && cy<p.y+p.h);
      draw(child,id,{screen,tx:x,ty:y,inert:inactive,background:behind?.fill||fill||background});
      if(['rect','circle'].includes(child.type) && child.fill && !child.fill.startsWith('#'))paints.push(child);
    }
    if(n.mode)cmd('variable.setMode',{ids:[id],collection,mode:n.mode==='dusk'?'Indigo Gelap':'Indigo Terang'});
    if(n.component) {
      cmd('component.create',{ids:[id]});
      masters.set(n.master,id);
    }
  } else id=cmd(n.type==='circle'?'shape.ellipse':'shape.rectangle',{...base,props});
  bind(id,'fill',fill);
  bind(id,'stroke',stroke);
  if(dest)links.push({id,dest,screen,action:n.action,back:n.action==='back'||n.action==='return'||(n.action==='save'&&screen!==46)||n.action==='known'});
  return id;
}
// Apply tokens while each page is active. Styles are grouped by face, size and weight.
function applyTokens() {
  for(const [name,ids] of styles) {
    const key='Tipografi / '+name;
    const style=styleRefs.get(key)||cmd('style.create',{name:key,type:'text',from:ids[0]});
    styleRefs.set(key,style);
    cmd('style.apply',{ids,style});
  }
  for(const [key,ids] of bindings) {
    const [field,color]=key.split(':');
    cmd('variable.bind',{ids,field,variable:vars[color]});
  }
  bindings.clear();
  styles.clear();
}
const styleRefs=new Map();
cmd('page.select',{id:1});
boards.forEach((b,i)=>draw({...b,x:(i%2)*1200,y:Math.floor(i/2)*980}));
applyTokens();
cmd('page.select',{id:page});
const flows=[
  [1,17,2,3,4,19,18],
  [23,24,34,35,26,28,29],
  [5,6,25,27,36,37,21],
  [11,12,39,16,41,13,14,30],
  [15,22,7,33,42,43,10,20],
  [8,9,44,45,31,32,46,38,40],
  [48,49,50,51,66], [52,53,54,55,69], [47,56,57,58,59,60,67],
  [61,62,63,64,65,68], [70,71,72,73,74,75],
  [76,77,78,79,80,81,82,83,84,85], [86,87,88,89,90,91], [92,93,94,95,96,97], [123,124,125],
  [126,127,128,129,130,131,132,133,134],
  ...[0,1,2,3].map(size=>[...outcomes].filter(([key,id])=>id>=98&&Math.floor(key/8)===size).map(([,id])=>id))
];
for(const [r,row] of flows.entries()) for(const [c,num] of row.entries()) {
  if(frames[num])throw Error('Duplicate board '+num);
  frames[num]=draw({...screens[num],x:456*c,y:948*r},null,{screen:num});
}
if(Object.keys(frames).length!==Object.keys(screens).length)throw Error('Missing board in flow map');
applyTokens();
// Native playback keeps the three-card session inside FigCraft. Each bit is
// one word in order (行く, 駅, 先生). Routes 9..15 are the one-time requeue.
const session=cmd('variable.createCollection',{name:'Sesi latihan',modes:['Prototipe']});
const variable=(name,value)=>cmd('variable.create',{collection:session,name,type:'number',value});
const homeAfterRun=variable('homeAfterRun',77);
const route=variable('routeCards',7), score=variable('scoreCards',0), paused=variable('pausedCard',0);
const questions=[2,86,92];
const feedback=[[34,23,3,35,24],[87,88,89,90,91],[93,94,95,96,97]];
const right=[23,89,93];
const set=(variable,value)=>({type:'setVariable',variable,value});
const go=dest=>({type:'navigate',dest:frames[dest]});
const when=(expression,...actions)=>({expression,actions});
const choose=blocks=>({type:'conditional',blocks});
const routeOrder=mask=>questions.filter((_,i)=>mask&(1<<i));
const results=[...outcomes].map(([key,id])=>when('scoreCards == '+key,go(id)));
const resultFor=new Map([...outcomes].map(([key,id])=>[id,key%8]));
// Keep the last action and the requeue message accurate when a feedback
// frame is visited from a retry or a different combination of first answers.
function dynamicLabel(name,type,value,accept){
  const variable=cmd('variable.create',{collection:session,name,type,value});
  const ids=textLayers.filter(accept).map(n=>n.id);
  if(!ids.length)throw Error('Missing label '+name);
  cmd('variable.bind',{ids,field:type==='string'?'characters':'visible',variable});
  return variable;
}
const responses=new Set(feedback.flat());
const responseLabel=(name,label)=>dynamicLabel(name,'string',label,
  n=>responses.has(n.screen)&&n.text===label);
const nextText=responseLabel('nextText',labels.DRILL_NEXT);
const finishText=responseLabel('finishText',labels.DRILL_FINISH);
const again=dynamicLabel('showRequeue','boolean',true,
  n=>responses.has(n.screen)&&n.text===labels.FEEDBACK_REQUEUE);
const resumeText=dynamicLabel('resumeText','string',labels.HOME_RESUME_EYEBROW_BTN,
  n=>n.screen===76&&n.text.startsWith(labels.HOME_RESUME_EYEBROW_BTN));
function answerCard(screen,dest){
  const index=questions.indexOf(screen);
  const label=dest===93?finishText:nextText;
  const finish=set(label,labels.DRILL_FINISH);
  const blocks=[];
  for(let mask=1;mask<=7;mask++){
    const order=routeOrder(mask);
    if(order.at(-1)!==screen)continue;
    blocks.push(when('routeCards == '+(8+mask),finish));
    if(dest===right[index]){
      const clean=choose([0,8*order.length].map(value=>when('scoreCards == '+value,finish)));
      blocks.push(when('routeCards == '+mask,clean));
    }
  }
  return [set(label,labels.DRILL_NEXT),choose(blocks),set(again,true),
    choose([when('routeCards > 8',set(again,false))]),go(dest)];
}
function nextCard(screen,index){
  const actions=[];
  if(screen!==right[index]){
    const increment={type:'setVariable',variable:score,expression:'scoreCards + '+(1<<index)};
    actions.push(choose([when('routeCards < 8',increment)]));
  }
  const blocks=[];
  for(let code=1;code<16;code++){
    const order=routeOrder(code);
    const current=order.indexOf(questions[index]);
    if(current>=0&&order[current+1])blocks.push(when('routeCards == '+code,go(order[current+1])));
  }
  // Do not schedule or grade a miss twice during the same session.
  blocks.push(when('routeCards > 8',choose(results)));
  for(const [key] of outcomes){
    const mask=key%8;
    if(mask)blocks.push(when('scoreCards == '+key,set(route,8+mask),go(routeOrder(mask)[0])));
  }
  blocks.push({actions:[choose(results)]});
  return [...actions,choose(blocks)];
}
function playback({action,screen,dest,back}){
  if(back)return [{type:'back'}];
  if(dest===20)return [set(homeAfterRun,screen===77?77:1),go(20)];
  if(dest===2&&screen===17)return [set(homeAfterRun,77),set(route,7),set(score,0),go(2)];
  if(dest===2&&screen===20)return [set(route,7),set(score,0),go(2)];
  if(action==='weak')return [set(homeAfterRun,screen===124?76:screen===125?77:1),set(route,5),set(score,16),go(2)];
  if(dest===77)return [choose([when('homeAfterRun == 1',go(1)),when('homeAfterRun == 76',go(76)),{actions:[go(77)]}])];
  if(action==='retry'){
    const mask=resultFor.get(screen),order=routeOrder(mask);
    return [set(route,mask),set(score,order.length*8),go(order[0])];
  }
  if(action==='quit'){
    const index=feedback.findIndex(row=>row.includes(screen));
    const card=['行く','駅','先生'][index<0?questions.indexOf(screen):index];
    const label=labels.HOME_RESUME_EYEBROW_BTN+(card?' · '+card:'');
    return [set(paused,screen),set(resumeText,label),go(dest)];
  }
  if(questions.includes(screen)&&responses.has(dest))return answerCard(screen,dest);
  if(action==='resume'){
    const origins=new Set(links.filter(l=>l.action==='quit').map(l=>l.screen));
    return [choose([...Array.from(origins,id=>when('pausedCard == '+id,go(id))),{actions:[go(2)]}])];
  }
  if(action==='advance'){
    const index=feedback.findIndex(row=>row.includes(screen));
    if(index>=0)return nextCard(screen,index);
  }
  return [go(dest)];
}
for(const link of links)cmd('proto.interaction.add',{id:link.id,actions:playback(link),
  transition:{type:'dissolve'},durationMs:140,easing:'easeOut'});
const target=path.resolve(__dirname,'kotodama.figcraft');
cmd('file.saveAs',{path:target});
const script=path.join(os.tmpdir(),'kotodama-figcraft-script.json');
const fixturesFile='// Generated by design/build-figcraft.js from the app sources. Do not edit.\nconst fixtures = '+JSON.stringify(data,null,2)+';\n';
// Keep phone testing offline even when Android opens just one downloaded file.
const prototypeDir=path.join(__dirname,'prototype');
const readText=file=>fs.readFileSync(file,'utf8').replace(/\r\n/g,'\n');
const standalone=readText(path.join(prototypeDir,'index.html'))
  .replace(/<script src="(data|boards|prototype)\.js"><\/script>/g,(_,name)=>{
    const source=name==='data'?fixturesFile:readText(path.join(prototypeDir,name+'.js'));
    return '<script>\n'+source.replace(/<\/script/gi,'<\\/script')+'\n</script>';
  });
const outputDir=path.join(__dirname,'exports');
const dataPath=path.join(prototypeDir,'data.js');
const previewPath=path.join(outputDir,'kotodama.html');
const checkOnly=process.argv.includes('--check');
if(checkOnly){
  const assert=require('node:assert/strict');
  for(const [file,expected] of [[dataPath,fixturesFile],[previewPath,standalone]]){
    assert(readText(file)===expected,'Outdated '+file+'. Run node design/build-figcraft.js');
  }
  const redirect=readText(path.join(__dirname,'redesign/index.html'));
  assert.match(redirect,/<meta http-equiv="refresh" content="0;url=\.\.\/exports\/kotodama\.html">/i);
  assert.match(redirect,/<a href="\.\.\/exports\/kotodama\.html">/i);
  for(const [folder,items] of [['screens',Object.values(screens)],['design-system',boards]]){
    const files=fs.readdirSync(path.join(outputDir,folder)).filter(name=>/\.png$/i.test(name));
    assert.deepEqual(files.sort(),items.map(item=>item.name+'.png').sort(),folder+' PNG inventory differs from boards');
  }
}else{
  fs.writeFileSync(script,JSON.stringify(steps));
  fs.writeFileSync(dataPath,fixturesFile);
  fs.mkdirSync(outputDir,{recursive:true});
  fs.writeFileSync(previewPath,standalone);
}
console.log(boards.length,'boards,',Object.keys(frames).length,'screens,',masters.size,'components,',links.length,'links');
console.log(checks.size,'AA text/background checks,',interactions.length,'safe non-overlapping targets');
if(checkOnly)console.log('Prototype data, offline HTML, redesign link and PNG names match.');
else console.log(steps.length,'FigCraft commands:',script);
