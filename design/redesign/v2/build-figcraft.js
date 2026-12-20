// Translate measured layout into editable native FigCraft shapes, vectors and text.
const fs = require('node:fs');
const path = require('node:path');
const os = require('node:os');
const {execFileSync} = require('node:child_process');
const {launch,url} = require('./browser');
const cli = process.env.FIGCRAFT_CLI || 'C:/Program Files/ArtCraft/FigCraft/figcraft-cli.exe';
const out = path.join(__dirname,'kotodama-v2.figcraft');
const steps=[],links=[];
function add(command,params){
  const as='v'+steps.length;
  steps.push({command,params,as});
  return {$ref:as};
}
const frame = (name,x,y,width,height,props,parent)=>add('frame.create',{parent,name,x,y,width,height,props,select:false});

// Walk the rendered tree inside Chromium. Capture text per line and keep controls grouped.
function inspect(selector){
  const root=document.querySelector(selector), base=root.getBoundingClientRect();
  const hex=str=>{
    const nums=str.match(/[\d.]+/g);
    return !nums||nums[3]==='0'?'none':'#'+nums.slice(0,3).map(n=>(+n).toString(16).padStart(2,'0')).join('').toUpperCase();
  };
  // FigCraft paths retain local SVG coordinates. Translate each path to its own origin.
  function pathInBox(element,scale){
    const box=element.getBBox();
    return element.getAttribute('d').replace(/([a-z])([^a-z]*)/gi,(_,cmd,args)=>{
      const relative=cmd===cmd.toLowerCase();
      const op=cmd.toUpperCase();
      let i=0;
      return cmd+args.replace(/-?\d*\.?\d+/g,n=>{
        const index=i++;
        if(op==='A'&&index%7>=2&&index%7<5)return n;
        const y=op==='V'||(op!=='H'&&(op==='A'?index%7===6:index%2===1));
        const delta=relative||op==='A'&&index%7<2?0:y?box.y:box.x;
        return ' '+Number(((Number(n)-delta)*scale).toFixed(3))+' ';
      });
    });
  }
  const layers=[];
  const bounds=root.querySelector('main')?.getBoundingClientRect();
  const rect=r=>({x:r.x-base.x,y:r.y-base.y,width:r.width,height:r.height});
  function walk(e,parent){
    const css=getComputedStyle(e);
    const r=rect(e.getBoundingClientRect());
    if(css.display==='none'||css.visibility==='hidden')return;
    if(bounds&&e.closest('main')&&e.tagName!=='MAIN'){
      const b=e.getBoundingClientRect();
      if(b.bottom<=bounds.top||b.top>=bounds.bottom||b.left<bounds.left-0.1||b.right>bounds.right+.1)return;
      if((b.top<bounds.top-.1||b.bottom>bounds.bottom+.1)&&
        (e.matches('button, .lined, .trend, p, h2, .stack > .label')||b.height<48))return;
      if(b.bottom>bounds.bottom)r.height=bounds.bottom-b.top;
      if(b.top<bounds.top){r.height-=bounds.top-b.top;r.y=bounds.top-base.top}
    }
    if(e.matches('input[type=search]')){
      layers.push({kind:'text',parent,x:r.x,y:r.y+12,text:e.placeholder,name:'Petunjuk pencarian',
        props:{fontFamily:'Segoe UI',fontSize:15,fontStyle:'Regular',fill:hex(getComputedStyle(e,'::placeholder').color)}});
      return;
    }
    if(e.matches('svg.ill')){
      const scale=r.width/240;
      for(const part of e.children){
        const box=rect(part.getBoundingClientRect()),style=getComputedStyle(part);
        const props={fill:hex(style.fill),stroke:hex(style.stroke),strokeWeight:2*scale,strokeCap:'round',strokeJoin:'round'};
        const name='Illustration/'+part.tagName;
        if(part.tagName==='text'){
          const size=parseFloat(style.fontSize)*scale;
          layers.push({kind:'text',parent,name,x:box.x,y:box.y+box.height/2-size*.66,text:part.textContent,
            props:{fill:props.fill,fontFamily:'Yu Gothic UI',fontSize:size,fontStyle:+style.fontWeight>=600?'Bold':'Regular'}});
        }else if(part.tagName==='path'){
          if(!box.height||!box.width){
            const t=scale*2;
            layers.push({kind:'rect',parent,name,...box,width:box.width||t,height:box.height||t,props:{fill:props.stroke}});
          }else layers.push({kind:'vector',parent,name,...box,path:pathInBox(part,scale),props});
        }else{
          props.cornerRadius=part.tagName==='circle'?box.width/2:+part.getAttribute('rx')*scale;
          layers.push({kind:'rect',parent,name,...box,props});
        }
      }
      return;
    }
    if(e.tagName==='svg'){
      const line=e.querySelector('path'), size=line.getBBox();
      const s=r.width/24;
      layers.push({kind:'vector',parent,name:'Icon/'+e.dataset.icon,path:pathInBox(line,s),
        x:r.x+size.x*s,y:r.y+size.y*s,width:size.width*s,height:size.height*s,
        props:{stroke:hex(css.color),strokeWeight:1.9*s,strokeCap:'round',strokeJoin:'round',fill:'none'}});
      return;
    }
    const name=e.dataset.do||e.classList[0]||e.tagName.toLowerCase();
    const props={fill:hex(css.backgroundColor),cornerRadius:Math.min(r.width/2,r.height/2,parseFloat(css.borderTopLeftRadius)||0)};
    const uniform=css.borderWidth==='1px'||css.borderWidth==='2px'||css.borderWidth==='3px'||css.borderWidth==='6px';
    if(uniform)Object.assign(props,{stroke:hex(css.borderTopColor),strokeWeight:parseFloat(css.borderWidth),strokeAlign:'inside'});
    if(e!==root&&r.width>0&&r.height>0&&(props.fill!=='none'||uniform||e.dataset.do||['HEADER','MAIN','FOOTER','NAV'].includes(e.tagName))){
      const group=e.children.length>0||e.dataset.do||e.textContent.trim();
      const id=layers.length;
      layers.push({kind:group?'frame':'rect',name,action:e.dataset.do,parent,...r,props});
      if(group)parent=id;
    }
    if(!uniform)for(const side of ['Top','Bottom','Left']){
      const t=parseFloat(css['border'+side+'Width']);
      if(t)layers.push({kind:'rect',name:'Divider',parent,...r,
        y:r.y+(side==='Bottom'?r.height-t:0),width:side==='Left'?t:r.width,height:side==='Left'?r.height:t,
        props:{fill:hex(css['border'+side+'Color'])}});
    }
    for(const child of e.childNodes){
      if(child.nodeType===1){walk(child,parent);continue}
      if(child.nodeType!==3||!child.data.trim())continue;
      const range=document.createRange();
      const size=parseFloat(css.fontSize);
      const lines=[];
      for(let j=0;j<child.length;j++){
        range.setStart(child,j);range.setEnd(child,j+1);
        const rr=rect(range.getBoundingClientRect());
        if(!rr.width)continue;
        const last=lines.at(-1);
        if(last&&Math.abs(last.y-rr.y)<2&&rr.x-last.end<2){
          last.text+=child.data[j];last.end=rr.x+rr.width;
        }else lines.push({...rr,text:child.data[j],end:rr.x+rr.width});
      }
      for(const line of lines){
        const jp=/[\u3000-\u9fff]/.test(line.text);
        const mid=line.y+line.height/2;
        layers.push({kind:'text',parent,x:line.x,y:mid-size*(jp?.66:.61),text:line.text,name:line.text.trim().slice(0,36),
          props:{fontFamily:jp?'Yu Gothic UI':'Segoe UI',fontSize:size,fontStyle:+css.fontWeight>=650?'Bold':+css.fontWeight>=550?'SemiBold':'Regular',fill:hex(css.color)}});
      }
    }
  }
  walk(root,null);
  return {fill:hex(getComputedStyle(root).backgroundColor),width:base.width,height:base.height,layers};
}
function draw(snapshot,title,x,y,targets={}){
  const {layers,fill,width,height}=snapshot;
  const top=frame(title,x,y,width,height,{fill,cornerRadius:16,clip:true});
  const ids=[];
  for(const [i,layer] of layers.entries()){
    const {kind,parent,action,...args}=layer, anchor=layers[parent];
    args.parent=ids[parent]||top;
    args.x=+(layer.x-(anchor?.x||0)).toFixed(2);
    args.y=+(layer.y-(anchor?.y||0)).toFixed(2);
    args.select=false;
    if(kind==='frame')args.props.clip=false;
    ids.push(add(({text:'text.create',frame:'frame.create',rect:'shape.rectangle',vector:'vector.create'})[kind],args));
    if(action && targets[action])links.push({id:ids[i],dest:targets[action]});
    if(action && width===390 && (layer.width<44||layer.height<44||layer.x<0||layer.x+layer.width>390.01||layer.y<48||layer.y+layer.height>810.01))
      throw Error('Target outside safe area: '+title+' '+action+' '+JSON.stringify(layer));
  }
  return top;
}
const names={'01':'Beranda','17':'Kartu baru','02':'Latihan','03':'Umpan balik','04':'Ringkasan',
  open:'Rincian JLPT',resume:'Lanjutkan sesi',correct:'Benar',unknown:'Belum tahu',second:'Pilihan 2',fourth:'Pilihan 4',
  retry:'Ulangan',end:'Hasil ulangan',retryA:'Ulangan pilihan 1',retryC:'Ulangan pilihan 3',retryD:'Ulangan pilihan 4',
  retryUnknown:'Ulangan belum tahu',retryMiss:'Ringkasan ulangan',paused:'Lanjutkan ulangan'};
Object.assign(names,{"10":"Mode Motor","11":"Bab kotoba","12":"Partikel","13":"Detail kanji","14":"Umpan balik kanji","15":"Progres","16":"Kanji","17":"Kartu baru","18":"Pengantar","19":"Semua benar","20":"Latihan bebas","21":"Kartu lemah","22":"Progres bawah","01":"Beranda","02":"Latihan","03":"Umpan balik","04":"Ringkasan","05":"Telusuri","06":"Detail kartu","07":"Pengaturan","08":"Impor CSV","09":"Impor selesai"},{kana:'Pengenalan kana',kanaQuiz:'Latihan kana',weakNote:'Cerita kartu lemah',motorPlay:'Motor diputar',motorPause:'Motor dijeda',importList:'Hasil impor',kanjiQuiz:'Latihan kanji',kanaAnswer:'Jawaban kana',lessonList:'Daftar bab'});
const sequence=["01","17","02","03","04","18","14","19","20","21","05","11","12","16","06","13","15","22","07","08","09","10"];
const scenarios=['open','resume','correct','unknown','second','fourth','retry','end','retryA','retryC','retryD','retryUnknown','retryMiss','paused','kana','kanaQuiz','weakNote','motorPlay','motorPause','importList','kanjiQuiz','kanaAnswer','lessonList'];
const routes={
  '18':{kana:'kana',home:'01'},kana:{test:'kanaQuiz',leave:'01'},kanaQuiz:{leave:'01',pick2:'kanaAnswer'},kanaAnswer:{leave:'01',next:'19'},
  kanjiQuiz:{pick0:'14',leave:'01'},importList:{card605:'06'},lessonList:{lessonN5:'11'},
  '14':{next:'02',leave:'01'},'19':{home:'01'},'20':{home:'01',freeStart:'02'},'21':{weakNote:'weakNote',weakDrill:'02'},weakNote:{back:'21'},
  '05':{card605:'06'},'06':{back:'05'},'11':{lessonDrill:'02',lessons:'lessonList',card605:'06'},'12':{particles:'02',patterns:'02',conjugate:'02'},
  '16':{card234:'13'},'13':{back:'16'},'15':{nav15:'22'},'22':{top:'15',weakDrill:'02',pairDrill:'kanjiQuiz'},
  '07':{csv:'08'},'08':{nav07:'07',import:'09'},'09':{home:'01',viewImport:'importList'},
  '10':{play:'motorPlay'},motorPlay:{play:'motorPause'},motorPause:{play:'motorPlay'},
  '01':{route:'open',start:'17'},open:{route:'01',start:'17'},
  '17':{leave:'01',test:'02'},'02':{leave:'resume',pick0:'03',pick1:'second',pick2:'correct',pick3:'fourth',unknown:'unknown'},
  resume:{resume:'02'},'04':{home:'01',again:'retry'},
  retry:{pick0:'retryA',pick1:'end',pick2:'retryC',pick3:'retryD',unknown:'retryUnknown',leave:'paused'},
  paused:{resume:'retry'},retryMiss:{home:'01',again:'retry'},
  end:{next:'04',leave:'01'}
};
function setScene({key,night}){
  if(dark!==night)dispatch('theme');
  ui=defaults();
  if(order.includes(key))preview(key);
  else if(key==='importList'){preview('09');dispatch('viewImport')}
  else if(key==='lessonList'){preview('05');dispatch('filterKotoba')}
  else if(key==='kanjiQuiz'){newSession(confused);go('02')}
  else if(key==='kanaAnswer'){preview('18');dispatch('kana');dispatch('test');dispatch('pick2')}
  else if(key==='kana'||key==='kanaQuiz'){preview('18');dispatch('kana');if(key==='kanaQuiz')dispatch('test')}
  else if(key==='weakNote'){preview('21');openCard(weak()[0],weak())}
  else if(key.startsWith('motor')){preview('10');dispatch('play');if(key==='motorPause')dispatch('play');clearTimeout(motorTimer)}
  else if(key==='open'){preview('01');dispatch('route')}
  else if(key==='resume'){preview('02');dispatch('leave')}
  else if(key==='retryMiss'){preview('04');finished.reviewed=0;go('04')}
  else if(key.startsWith('retry')||key==='end'||key==='paused'){
    preview('02');
    session.pos=1;
    session.retry=true;
    session.misses=[{card:cards[18],pick:null},{card:cards[6],pick:cards[10]}];
    go('02');
    const action={end:'pick1',retryA:'pick0',retryC:'pick2',retryD:'pick3',retryUnknown:'unknown',paused:'leave'}[key];
    if(action)dispatch(action);
  }else{
    preview('02');
    dispatch(({correct:'pick2',second:'pick1',fourth:'pick3',unknown:'unknown'})[key]);
  }
  document.activeElement.blur();
}

// Four reference boards use the very same CSS and component functions as the prototype.
function board({index,tokens}){
  const el=document.createElement('div');
  el.id='board';
  const titles=['Warna dan tipografi','Ikon dan area aman','Komponen latihan','Papan Stasiun'];
  const caps=['Indigo Ink','Ponsel 390 × 844','Pilihan dan umpan balik','Jalur dan posisi belajar'];
  el.style.cssText='width:900px;padding:36px;background:var(--canvas)';
  const duo=(a,b)=>`<div style="display:grid;grid-template-columns:1fr 1fr;gap:28px;align-items:start"><div>${a}</div><div>${b}</div></div>`;
  const line=(a,b)=>`<div class="spread" style="min-height:43px;border-bottom:1px solid var(--edge)"><span>${a}</span><b>${b}</b></div>`;
  const space='<div style="height:20px"></div>';
  const title=text=>`<h2 style="font-size:18px;margin-bottom:12px">${text}</h2>`;
  let content='';
  if(index===0){
    const swatches=['canvas','surface','ink','muted','primary','accent','ok','bad','edge'].map(k=>{
      const [a,b]=tokens[k];
      return line(k,`<span class="flex">${[a,b].map(v=>`<i class="block" style="background:${v};width:24px;height:24px;border-radius:5px"></i><small>${v}</small>`).join('')}</span>`)
    }).join('');
    content=duo(title('Terang dan gelap')+panel(swatches,'pad'),title('Huruf sistem')+panel(
      `<div class="glyph center" lang="ja">駅</div><div class="center reading" lang="ja">えき</div>${space}<h2 class="title">Ringkasan</h2><p>Benar pada percobaan pertama</p><small>Contoh kalimat</small>${space}`+
      line('Karakter utama','68–80 px')+line('Judul layar','20 px')+line('Tombol utama','16 px')+line('Furigana dan navigasi','12 px'),'pad'));
  }
  if(index===1){
    const icons=['home','search','chart','settings','calendar','headphones','sound','close','moon','repeat','clock','book'];
    const labs=['Beranda','Telusuri','Progres','Pengaturan','Jadwal','Mode Motor','Dengar','Keluar','Tema','Ulangi','Waktu','Materi'];
    const list=icons.map((id,i)=>`<div class="flex" style="height:54px;gap:12px;color:var(--accent)">${icon(id)}<span>${labs[i]}</span></div>`).join('');
    content=duo(title('Ikon garis')+panel(`<div style="display:grid;grid-template-columns:1fr 1fr">${list}</div>`,'pad')+space+title('Navigasi')+$('#app nav').outerHTML,
      title('Susunan layar')+panel([['Status',48],['Bilah atas',56],['Konten',642],['Navigasi bawah',64],['Area gestur',34]].map(([s,n])=>`<div class="spread" style="padding:0 16px;height:${n===642?140:n}px;background:var(${n===642?'--soft':n===56||n===64?'--surface':'--alt'})"><b>${s}</b><span>${n} px</span></div>`).join(''))+space+line('Area sentuh minimum','44 × 44 px')+line('Margin konten','20 px'));
  }
  if(index===2){
    const status=(c,i,t)=>`<div class="verdict flex ${c}">${icon(i)}<b>${t}</b></div>`+space;
    content=duo(title('Tindakan')+btn('start','Mulai latihan','btn')+space+btn('test','Uji kartu ini','btn outline')+btn('unknown','Saya belum tahu','textbtn')+space+speaker()+space+
      title('Pilihan bacaan')+btn('pick','<span class="num">3</span>'+jp('えき'),'box choice')+space+panel(row('note','Cerita Saya','Tulis dengan kata-katamu sendiri.','Tulis')),
      title('Setelah menjawab')+status('','check','Benar')+status('wrong','close','Belum tepat')+status('unknown','book','Ini jawabannya')+title('Contoh dan bacaan')+example(cards[0]));
  }
  if(index===3){
    expanded=false;
    const compact=route();
    expanded=true;
    const detail=route();
    expanded=false;
    content=duo(title('Jalur ringkas')+compact+space+title('Jalur terperinci')+detail,
      title('Sesi hari ini')+$('.today').outerHTML+space+title('Progres terpisah')+
      panel(line('Sesi utama','7 dari 24')+space+track(29,'Sesi')+space+line('Ulangan','1 dari 2')+space+track(50,'Ulangan'),'pad'));
  }
  el.innerHTML=`<div class="spread" style="margin-bottom:32px"><h1 style="font-size:30px">${titles[index]}</h1><b class="accent">${caps[index]}</b></div>${content}`;
  $('#board')?.remove();
  document.body.append(el);
}
async function build(){
  const browser=await launch();
  try{
    const p=await browser.newPage({viewport:{width:1180,height:960},reducedMotion:'reduce'});
    await p.goto(url);
    await p.evaluate(()=>document.fonts.ready);
    const tokens=await p.evaluate(()=>{
      const keys='canvas surface alt ink muted edge primary band accent track soft ok okbg bad badbg focus st1 st2 st3 st4'.split(' ');
      const vars={};
      for(const mode of ['light','dark']){
        document.documentElement.dataset.theme=mode;
        for(const k of keys)(vars[k]??=[]).push(getComputedStyle(document.documentElement).getPropertyValue('--'+k).trim());
      }
      document.documentElement.dataset.theme='light';
      return vars;
    });
    add('file.new',{name:'Kotodama · Papan Stasiun v2'});
    add('page.rename',{id:1,name:'Design System'});
    const screens=add('page.add',{name:'Screens'});
    for(const id of [1,screens])add('page.setBackground',{id,color:'#DCE3EE'});
    const collection=add('variable.createCollection',{name:'Indigo Ink',modes:['Terang','Gelap']});
    for(const [name,[Terang,Gelap]] of Object.entries(tokens))add('variable.create',{collection,name,type:'color',values:{Terang,Gelap}});
    const metric=add('variable.createCollection',{name:'Ukuran',modes:['Default']});
    for(const [name,value] of Object.entries({gutter:20,gap:8,touch:44,top:48,appBar:56,bottomNav:64,bottom:34,radius:12}))
      add('variable.create',{collection:metric,name,type:'number',value});
    add('page.select',{id:1});
    for(const [index,label] of ['Warna dan tipografi','Ikon dan area aman','Komponen latihan','Papan Stasiun'].entries()){
      await p.evaluate(board,{index,tokens});
      draw(await p.evaluate(inspect,'#board'),`DS-0${index+1} ${label}`,index%2*964,Math.floor(index/2)*780);
    }
    await p.evaluate(()=>document.querySelector('#board').remove());
    add('page.select',{id:screens});
    add('proto.settings',{width:390,height:844,background:'#0E131D'});
    const frames={};
    for(const [row,keys] of [sequence,scenarios,sequence].entries()){
      for(const [i,key] of keys.entries()){
        const night=row===2;
        await p.evaluate(setScene,{key,night});
        const title=`${row===0?key:night?'Gelap '+key:'Varian '+(i+1)} ${names[key]}`;
        const snapshot=await p.evaluate(inspect,'.phone');
        const example=routes[key]||{next:key.startsWith('retry')?'retryMiss':key==='correct'?'04':'retry',leave:'01'};
        const dest={nav01:'01',nav05:'05',nav07:'07',nav15:'15',filterSemua:'05',filterKanji:'16',filterKotoba:'lessonList',
          filterPola:'12',motor:'10',free:'20',weak:'21',home:'01',stop:'01',...example};
        frames[night?'dark'+key:key]=draw(snapshot,title,i%5*450,([0,5,10][row]+Math.floor(i/5))*940,night?{}:dest);
      }
    }
    add('proto.flow.add',{start:frames['01'],name:'Contoh alur latihan'});
    add('proto.flow.add',{start:frames['18'],name:'Pengantar kana'});
    for(const {id,dest} of links){
      if(!frames[dest])throw Error(dest);
      add('proto.interaction.add',{id,dest:frames[dest],transition:{type:'dissolve'},durationMs:140,easing:'easeOut'});
    }
    add('file.saveAs',{path:out});
  }finally{await browser.close()}
  const tmp=fs.mkdtempSync(path.join(os.tmpdir(),'kotodama-v2-'));
  const script=path.join(tmp,'commands.json');
  fs.writeFileSync(script,JSON.stringify(steps));
  try{
    const result=execFileSync(cli,['run',script],{encoding:'utf8',maxBuffer:32*1024*1024,stdio:['ignore','pipe','pipe']});
    console.log(steps.length,'steps,',links.length,'links.',result.trim().split('\n').at(-1));
    for(const [page,sub,scale] of [['Screens','screens','2'],['Design System','design-system','1']]){
      execFileSync(cli,['export',out,'--page',page,'-o',path.join(__dirname,'exports',sub),'--format','png','--scale',scale],{stdio:'inherit'});
    }
  }catch(e){
    console.error(e.stderr?.toString().slice(-900),e.stdout?.toString().slice(-600));
    process.exitCode=1;
  }finally{fs.unlinkSync(script);fs.rmdirSync(tmp)}
}
build().catch(e=>{console.error(e.message);process.exitCode=1});
