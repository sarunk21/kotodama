/* One scene graph for editable FigCraft layers and the offline HTML prototype. */
'use strict';

function createBoards(data, state = {}, native = false) {
  const { labels: L, words, kanji } = data;
  const screens = {};
  const boards = [];
  const tabs = [1, 5, 15, 7];
  const front = 'on-primary';
  const soft = 'on-primary-muted';
  const blue = 'accent-text';
  const good = 'ok-text';
  const bad = 'err-text';
  const run=state.run;
  const termNow=run?.queue[run.at]||'行く';
  const choices=run?.options||['帰る','行く','来る','歩く'];
  const index=choices.indexOf(termNow);
  const ordinal=run?run.at+1:1;
  const nQuestions=run?.queue.length||3;
  const library = ['会う', '青い', '赤い', '朝', '足', '行く', '駅', '学生', '学校', '先生', '図書館','待つ'];
  const selected = state.word || '先生';
  const symbol = state.symbol || '待';
  const stages = ['Baru','Tahap 1 dari 5','Tahap 2 dari 5','Tahap 3 dari 5','Tahap 4 dari 5','Dikuasai'];

  function layer(p, type, name, x, y, w, h, props) {
    const item = { type, name, x, y, w, h, ...props };
    if (p) p.children.push(item);
    return item;
  }
  function group(p, name, x, y, w, h, fill, radius = 0, stroke) {
    return layer(p, 'frame', name, x, y, w, h, { fill, radius, stroke, children: [] });
  }
  function rect(p, name, x, y, w, h, fill, radius = 0) {
    return layer(p, 'rect', name, x, y, w, h, { fill, radius });
  }
  function dot(p, name, cx, cy, d, fill) {
    return layer(p, 'circle', name, cx-d/2, cy-d/2, d, d, { fill });
  }
  function line(p, y, x = 0, w = p.w - 2*x, color = 'border') {
    rect(p, 'Pemisah', x, y, w, 1, color);
  }
  // y is the top of the line box, never the alphabetic baseline.
  function text(p, value, x, y, w, size = 14, color = 'ink', weight = 400, align = 'left', name) {
    if (!value) throw Error('Missing copy in ' + p.name);
    // Eight roles, shared between guides, examples and live cards.
    size=size<=12?12:size<=14?14:size<=18?16:size<=22?20:
      size<=27?24:size<=38?32:size<=56?48:72;
    weight=weight>=700&&size!==20?700:weight>=500?500:400;
    const height = Math.ceil(size * 1.32);
    return layer(p, 'text', name || value.split('\n')[0], x, y, w, height * value.split('\n').length,
      { value, size, color, weight, align, height, jp: /^[\u3000-\u9fffー、。々（）・？！]+$/u.test(value) });
  }
  function mid(p, value, y, size, color = 'ink', weight = 600, x = 0, w = p.w-2*x) {
    return text(p, value, x, y, w, size, color, weight, 'center');
  }
  function right(p, value, y, size, color = 'muted', weight = 500, inset = 0, w = p.w/2) {
    return text(p, value, p.w-inset-w, y, w, size, color, weight, 'right');
  }
  function icon(p, name, x, y, size = 20, color = blue) {
    return layer(p, 'icon', name, x, y, size, size, {color});
  }
  function hit(p, name, x, y, w, h, to, action, fill, radius, stroke) {
    const b = group(p, name, x, y, w, h, fill, radius, stroke);
    b.action = action || 'go';
    b.to = to;
    return b;
  }
  function button(p, label, y, to, style = 'primary', action, x = 20, w = p.w-2*x, h = 56) {
    const solid = style === 'primary', outline = style === 'outline';
    const b = hit(p, label, x,y,w,h,to,action,solid?'primary':outline?'surface':undefined,16,outline?'line-strong':undefined);
    mid(b,label,(h-22)/2,16,solid?front:blue,700);
    if (solid) icon(b,'ArrowRight',w-40,h/2-9,18,front);
    return b;
  }
  function iconButton(p, glyph, label, x,y,to, action, color=blue) {
    const b = hit(p,label,x,y,48,48,to,action);
    icon(b,glyph,14,14,20,color);
    return b;
  }
  function listen(p,x,y,term,inv=false) {
    const b=hit(p,L.ACTION_LISTEN,x,y,104,48,null,'speak:'+term,inv?front:'learn-bg',24);
    icon(b,'Volume',14,15,18,inv?'band':blue);
    text(b,L.ACTION_LISTEN,40,14,62,14,inv?'band':blue,700);
    b.master=inv?'Suara invers':'Suara';
  }
  function row(p, y, title, sub, go, to, action, h=64, color='ink', divider=true) {
    const b=hit(p,title,0,y,p.w,h,to,action);
    const start=16;
    if(divider) line(b,0,16);
    const multi=sub?.includes('\n');
    const titleY=Math.floor((h-(sub?multi?60:40:21))/2);
    text(b,title,start,titleY,p.w-32-(go?66:0),16,color,600);
    if(sub) text(b,sub,start,titleY+24,p.w-32-(go?54:0),13,'muted');
    if(go) right(b,go,(h-19)/2,14,blue,700,16,100);
    return b;
  }
  function segments(p,x,y,w,labels,key,initial,targets=[]) {
    const s=group(p,key,x,y,w,48,'alt',12);
    const chosen=state[key]??initial;
    labels.forEach((label,i)=>{
      const left=Math.round(i*w/labels.length), width=Math.round((i+1)*w/labels.length)-left;
      const b=hit(s,label,left,0,width,48,targets[i],'set:'+key+':'+i);
      b.pressed=i===chosen;
      if(b.pressed) group(b,'Pilihan aktif',2,2,width-4,44,'surface',10,'indicator');
      mid(b,label,14,14,b.pressed?blue:'muted',b.pressed?700:500);
    });
  }
  function toggle(p, y, label, key, initial) {
    const on=state[key]??initial;
    const b=hit(p,label,0,y,p.w,52,null,'toggle:'+key);
    b.pressed=on;
    line(b,0,16);
    text(b,label,16,16,p.w-90,15,'ink',500);
    rect(b,'Sakelar',p.w-68,10,52,32,on?'primary':'muted',16);
    dot(b,'Posisi',p.w-(on?32:52),26,24,front);
  }
  function meter(p,x,y,w,ratio,invert=false) {
    rect(p,'Lintasan',x,y,w,6,invert?soft:'alt',3);
    if(ratio) rect(p,'Capaian',x,y,Math.round(w*ratio),6,invert?front:'indicator',3);
  }
  function stage(p,x,y,n) {
    const s=group(p,stages[n],x,y,108,44);
    right(s,stages[n],2,12,n===5?blue:'muted',600,0,108);
    for(let i=0;i<5;i++) rect(s,'Tahap '+(i+1),40+i*14,24,11,7,i<n?'st4':'st0',2);
  }
  function screen(id,title,inv=false) {
    const name=String(id).padStart(2,'0')+' '+title;
    const a=group(null,name,0,0,390,844,'bg',0);
    screens[id]=a;
    a.id=id;
    if(inv) rect(a,'Latar atas',0,0,390,104,'band');
    const col=inv?front:'ink';
    const status=group(a,'Sistem',0,0,390,48,inv?'band':'bg');
    text(status,'9:41',24,15,64,14,col,700);
    [4,7,10,13].forEach((h,i)=>rect(status,'Sinyal '+(i+1),313+5*i,30-h,3,h,col,1));
    rect(status,'Baterai',342,18,23,12,col,3);
    rect(status,'Kutub',366,21,2,6,col,1);
    rect(status,'Sisa daya',344,20,16,8,inv?'band':'bg',0);
    rect(status,'Daya',345,21,14,6,col,0);
    return a;
  }
  function heading(p,title,back,meta,inv=false) {
    const b=group(p,'Judul',0,48,390,56,inv?'band':'bg');
    if(back) iconButton(b,'ArrowLeft',L.ACTION_BACK,8,4,back,'back',inv?front:'ink');
    text(b,title,back?60:20,13,208,back?20:22,inv?front:'ink',700);
    if(meta) right(b,meta,18,14,inv?front:blue,600,20,143);
  }
  function nav(p,active) {
    const n=group(p,'Navigasi utama',0,742,390,102,'surface');
    line(n,0);
    tabs.forEach((id,i)=>{
      const label=[L.NAV_HOME,L.NAV_BROWSE,L.NAV_PROGRESS,L.NAV_SETTINGS][i];
      const x=3+i*96, on=active===id;
      const b=hit(n,label,x,0,96,68,id);
      b.current=on;
      if(on) rect(b,'Tab aktif',19,6,58,32,'learn-bg',16);
      icon(b,['Home','Search','BarChart','Settings'][i],37,11,22,on?blue:'muted');
      mid(b,label,41,12,on?blue:'muted',on?700:500);
      b.master='Tab '+label+(on?' aktif':'');
    });
  }
  function dock(p,label,to,secondary,alt,action,altAction) {
    const y=secondary?672:728;
    const b=group(p,'Aksi sesi',0,y,390,844-y,'surface');
    line(b,0);
    button(b,label,12,to,'primary',action);
    if(secondary) button(b,secondary,72,alt,'link',altAction,20,350,48);
  }
  function tool(p,step=1,total=3) {
    const b=group(p,'Posisi sesi',0,48,390,56);
    iconButton(b,'X',L.DRILL_CLOSE_LABEL,8,4,26,'quit','ink');
    const len=202;
    if(total<=6){
      const span=(len-8*(total-1))/total;
      for(let i=0;i<total;i++)
        rect(b,'Soal '+(i+1),66+i*(span+8),24,span,8,i<step?'indicator':'st0',4);
    }else meter(b,66,25,len,step/total);
    const pos=66+Math.round(len*step/total)-4;
    dot(b,'Stasiun',pos,28,16,'indicator');
    dot(b,'Sekarang',pos,28,6,'surface');
    right(b,step+' dari '+total,17,15,'ink',700,20,92);
  }
  function panel(p,name,y,h) {
    return group(p,name,20,y,350,h,'surface',16);
  }
  function sheet(p,base,y,title) {
    p.children.length=0;
    const bg=group(p,'Di belakang lembar',0,0,390,844);
    bg.children=screens[base].children;
    bg.inert=true;
    const shade=rect(p,'Peredup',0,0,390,844,'#11182791');
    shade.dismiss=base;
    const s=group(p,title,0,y,390,844-y,'surface',16);
    rect(s,'Pegangan',171,12,48,5,'line-strong',3);
    s.dialog=true;
    return s;
  }
  // Vector station furniture. The same track anchors the daily load and arrival.
  function train(p,x,y,night=false) {
    const g=group(p,'Kereta komuter',x,y,162,84);
    const ink=night?front:blue, body=night?'band':'surface', glass=night?soft:'learn-bg';
    rect(g,'Kabel',0,10,162,1,ink);
    rect(g,'Tiang',142,0,2,70,ink);
    rect(g,'Penyangga',122,5,22,2,ink);
    rect(g,'Atap',47,15,32,6,ink,2);
    rect(g,'Ventilasi',100,15,23,6,ink,2);
    for(const cx of [37,52,117,132]) dot(g,'Roda',cx,64,10,ink);
    group(g,'Gerbong',19,20,141,44,body,9,ink);
    rect(g,'Lajur warna',20,50,139,5,ink);
    for(const cx of [27,75,95,135]) rect(g,'Jendela',cx,29,15,14,glass,3);
    for(const cx of [49,115]) {
      group(g,'Pintu',cx,26,15,35,body,2,ink);
      rect(g,'Kaca pintu',cx+3,29,9,12,glass,2);
      rect(g,'Sambungan',cx+7,26,1,34,ink);
    }
    dot(g,'Lampu depan',25,58,4,ink);
    rect(g,'Rel kereta',1,69,161,2,ink);
    rect(g,'Rel bawah',10,77,152,1,ink);
    for(let i=0;i<13;i++) rect(g,'Bantalan '+(i+1),13+12*i,71,5,6,ink);
  }
  function sign(p,x,y) {
    const g=group(p,'Papan nama stasiun',x,y,302,176);
    for(const left of [54,244]) rect(g,'Tiang',left,90,4,77,blue);
    const b=group(g,'Nama stasiun',4,14,294,110,'surface',10,blue);
    dot(b,'Lingkaran level',36,38,38,'band');
    mid(b,'N5',28,15,front,700,17,38);
    mid(b,'ことだま',10,32,'ink',700);
    mid(b,'kotodama',50,14,'muted',500);
    rect(b,'Jalur',0,74,294,36,'band');
    icon(b,'ArrowLeft',16,84,16,front);
    text(b,'かな',42,81,66,15,front,600);
    right(b,'かんじ',81,15,front,600,42,72);
    icon(b,'ArrowRight',262,84,16,front);
    line(g,167,0,302,'muted');
    for(let i=0;i<23;i++) rect(g,'Tepi peron '+(i+1),4+i*13,174,6,1,'muted');
  }

  // The skyline is drawn with editable vector paths, independent of the train.
  // Keep the mountain to the right of the count. Only the bridge runs under it.
  function skyline(p){
    const g=group(p,'Lintasan',0,p.h-176,390,176);
    g.part='skyline';
    const art=(label,d,x,y,w,h,fill)=>layer(g,'art',label,x,y,w,h,{d,fill});
    dot(g,'Matahari',341,36,50,soft);
    art('Gunung','M0 81 L32 65 L56 44 L77 13 L92 13 L115 45 L139 65 L170 79 L170 94 L0 94 Z',220,0,170,94,'st2');
    art('Salju','M0 31 L21 0 L36 0 L59 32 L44 23 L37 30 L29 17 L20 28 L14 22 Z',276,13,59,32,front);
    for(const [x,y,w] of [[236,23,34],[260,17,16],[309,50,42],[343,44,24]])rect(g,'Awan',x,y,w,2,soft,1);
    art('Bukit','M0 45 L47 26 L71 28 L106 13 L166 35 L239 2 L267 15 L298 10 L335 20 L390 0 L390 69 L0 69 Z',0,66,390,69,'st3');
    art('Lembah','M0 0 L48 9 L113 3 L160 19 L221 8 L271 26 L317 19 L390 4 L390 41 L0 41 Z',0,99,390,41,'band');
    for(const x of [28,144,260,376]){
      rect(g,'Tiang',x,67,2,70,soft);
      rect(g,'Lengan',x-12,72,25,2,soft);
      rect(g,'Penyangga',x-9,142,20,8,soft,2);
      rect(g,'Pilar',x-4,149,10,27,soft);
    }
    rect(g,'Kawat',0,78,390,1,soft);
    rect(g,'Rel atas',0,135,390,2,front);
    rect(g,'Gelagar',0,140,390,5,soft);
    train(g,192,66,true);
  }
  function homeRoute(p,unset){
    const r=group(p,'Jalur ujian',0,416,390,182,'surface');
    r.part='route';
    const head=group(r,'Tujuan',20,28,350,48);
    head.part='route-title';
    text(head,'Jalur ke JLPT N5',0,11,192,20,'ink',700).part='route-name';
    if(unset){
      const change=hit(head,L.ROUTE_SET_DATE,216,0,134,48,33);
      change.part='set-date';
      right(change,L.ROUTE_SET_DATE,14,14,blue,700,0,134).part='route-label';
    }else{
      const status=group(head,L.ROUTE_ON_TRACK,224,0,126,48);
      status.part='route-status';
      icon(status,'CheckCircle',0,15,18,good).part='check';
      right(status,L.ROUTE_ON_TRACK,14,14,good,600,0,103).part='route-label';
    }
    const rail=group(r,'Empat stasiun',0,92,390,24);
    rail.part='stops';
    rect(rail,'Jalur',40,10,310,4,'st1',2);
    rect(rail,'Telah dicapai',40,9,98,6,'indicator',3);
    const names=group(r,'Nama stasiun',0,124,390,24);
    names.part='stations';
    ['Kana','Kanji','Kotoba','Ujian'].forEach((label,i)=>{
      const x=[40,138,246,350][i];
      if(i===3)rect(rail,'Tujuan',x-8,4,16,16,'st2',4);
      else dot(rail,'Stasiun '+label,x,12,i===1?22:16,i<2?'indicator':'st2');
      if(i>0)dot(rail,'Inti '+label,x,12,i===1?14:8,'surface');
      if(i===1)dot(rail,'Aktif',x,12,7,'indicator');
      mid(names,label,0,14,i===1?blue:'muted',i===1?700:500,x-40,80).part='stop';
    });
    return r;
  }
  const homes=[[1,'Beranda',123],[76,'Lanjutkan sesi',124],[77,'Semua beres',125],[78,'Tanpa tanggal ujian',123]];
  for(const [id,name,menu] of homes){
    const p=screen(id,name,true);
    p.fill='surface';
    const paused=id===76,done=id===77;
    const b=group(p,'Papan hari ini',0,48,390,368,'band');
    b.part='day';
    skyline(b);
    const bar=group(b,'Kotodama',20,8,350,48);
    bar.part='mast';
    const mark=group(bar,'Stasiun',0,13,22,22);
    mark.part='mark';
    dot(mark,'Lingkaran',11,11,22,front);
    dot(mark,'Cincin',11,11,13,'band');
    dot(mark,'Pusat',11,11,5,front);
    text(bar,L.APP_NAME,32,11,145,20,front,700).part='brand';
    right(bar,L.TODAY_TITLE+' · 18 Des',14,14,soft,500,0,154).part='date';
    const load=group(b,'Beban latihan',20,92,210,136);
    load.part='load';
    text(load,done?L.TODAY_ALL_DONE:'3 kartu',0,done?20:0,210,done?32:48,front,700).part=done?'finished':'count';
    text(load,done?(state.completed||3)+' jawaban hari ini':'2 ulangan · 1 baru',0,72,210,16,front,500).part='mix';
    text(load,done?L.BAND_NEXT_TOMORROW:'Sekitar 1 menit',0,98,210,14,soft,400).part='time';
    homeRoute(p,id===78);
    const other=hit(p,L.HOME_MORE_LABEL,20,598,350,56,menu,'more-practice','bg',16);
    other.part='practice';
    const glyph=group(other,'Pilihan latihan',16,18,20,20);
    glyph.part='tiles';
    // Empty frame strokes can disappear in FigCraft's PNG export.
    for(const x of [0,11])for(const y of [0,11]){
      rect(glyph,'Pilihan',x,y,8,8,blue,2);
      rect(glyph,'Bagian dalam',x+1,y+1,6,6,'bg',1);
    }
    text(other,L.HOME_MORE_LABEL,48,17,244,16,'ink',600).part='other-label';
    icon(other,'ChevronRight',312,18,20,blue).part='more-arrow';
    const primary=group(p,'Mulai sesi',0,660,390,82,'surface');
    const saved=state.paused?.run;
    const resume=saved?.kind==='weak'?L.HOME_RESUME_LEECH:
      saved?.kind==='free'?L.HOME_RESUME_FREE:
      saved?.review?L.HOME_RESUME_MISSED:
      L.HOME_RESUME_EYEBROW_BTN+' · '+(saved?saved.at+1:1)+' / '+(saved?.queue.length||3);
    button(primary,paused?resume:done?L.HOME_FREE_PRACTICE:L.HOME_START_DRILL,10,paused?2:done?20:17,'primary',paused?'resume':done?'go':'start').homeAction=true;
    nav(p,1);
  }
  for(const [id,base,title] of [[123,1,'Latihan lain'],[124,76,'Latihan lain, sesi tertunda'],[125,77,'Latihan lain, sesi selesai']]){
    const p=screen(id,title);
    const s=sheet(p,base,376,L.HOME_MORE_LABEL);
    text(s,L.HOME_MORE_LABEL,24,36,272,24,'ink',700);
    iconButton(s,'X',L.ACTION_CLOSE,324,28,base,'return','ink');
    const choices=[
      [L.FREE_SOURCE_WEAK,'Contoh 2 dari 8 kartu',2,'weak','Bolt'],
      [L.HOME_QUICK_COMMUTE,L.ROW_COMMUTE_SUB,10,'go','Headphones'],
      [L.ROW_GRAMMAR,L.ROW_GRAMMAR_SUB,12,'go','BookOpen'],
      [L.FREE_TITLE,L.FREE_ROW_SUB,20,'go','Play']
    ];
    if(base===76)choices[3]=[L.HOME_START_NEW,null,17,'start','ArrowRight'];
    if(base===77)choices[3]=[L.HOME_ADD_QUOTA,null,17,'bonus','ArrowRight'];
    choices.forEach(([label,sub,dest,action,glyph],i)=>{
      const a=hit(s,label,12,90+84*i,366,76,dest,action);
      if(i)line(a,0,12);
      icon(a,glyph,12,27,22,blue);
      text(a,label,52,sub?14:26,264,16,'ink',700);
      if(sub)text(a,sub,52,40,276,14,'muted');
      icon(a,'ChevronRight',330,28,18,'muted');
    });
  }
  if(state.homeOnly)return {screens,boards,library};
  function example(p,y,word,label=L.DRILL_EXAMPLE_EYEBROW) {
    const c=words[word];
    if(!c?.example) return;
    const g=panel(p,label,y,138);
    text(g,label,16,15,260,14,blue,700);
    iconButton(g,'Volume',L.DRILL_SPEAK_LABEL,298,2,null,'speak:'+c.example);
    const size=c.example.length>19?14:c.example.length>14?16:20;
    text(g,c.example,16,54,318,size,'ink',500);
    if(word==='先生') {
      [['こうちょう',4,60],['せんせい',66,48],['うし',121,24],['はい',180,24]].forEach(([value,x,w])=>mid(g,value,34,12,'muted',500,x,w));
    }
    text(g,c.translation,16,89,318,c.translation.length>40?12:14,'muted');
  }
  function story(p,y,word,other) {
    const g=panel(p,L.DETAIL_USER_NOTE_EYEBROW,y,80);
    // A live session reuses the feedback board for every term.
    const term=word||(p.id===17?'行く':selected);
    const editor=p.id===14?71:term==='駅'?85:term==='先生'?27:70;
    row(g,0,word?'Cerita Saya untuk '+word:L.DETAIL_USER_NOTE_EYEBROW,
      other?'Tulis cara membedakannya dari '+other:'Belum ada. Tulis dengan\nkata-katamu sendiri.',
      L.DETAIL_USER_NOTE_WRITE,editor,'note:'+term,80,'ink',false);
  }
  function drill(id,term,options,counter,total,question,correct,targets) {
    const p=screen(id,id===2?'Drill':id===28?'Latihan kana':id===86?'Bacaan eki':id===92?'Bacaan sensei':'Latihan kanji');
    tool(p,counter,total);
    const g=group(p,'Soal',20,112,350,272,'surface',16);
    const level=group(g,'Tahap belajar',16,16,180,32);
    for(let j=0;j<5;j++)rect(level,'Tahap '+(j+1),j*11,11,8,8,j===0&&id!==28?'indicator':'st0',2);
    text(level,id===28?stages[0]:stages[1],66,5,112,14,'muted',500);
    line(g,200,20,310);
    if(id===28) listen(g,230,12,term);
    mid(g,term,term.length>4?91:64,term.length>4?32:88,'ink',500);
    mid(g,question,222,16,blue,700);
    const grid=id===30||id===47;
    options.forEach((item,i)=>{
      const b=hit(p,item,grid?20+i%2*180:20,grid?410+Math.floor(i/2)*136:404+78*i,grid?170:350,grid?126:68,targets?targets[i]:((i===correct)?23:3),
        'answer:'+id+':'+i,'surface',12,'line-strong');
      const key=group(b,'Nomor',14,grid?12:20,28,28,'learn-bg',14);
      mid(key,String(i+1),5,14,blue,700);
      mid(b,item,grid?32:17,grid?48:24,'ink',500);
    });
    button(p,L.DRILL_UNKNOWN,730,({2:24,28:51,30:55,47:60,86:91,92:97})[id],'link','unknown:'+id);
  }
  drill(2,termNow,choices.map(k=>words[k].kana),ordinal,nQuestions,L.INS_READING,index,[34,23,3,35]);
  drill(28,'あ',['i','u','a','e'],1,10,'Apa romaji huruf hiragana ini?',2,[48,49,29,50]);
  drill(30,'menunggu',['持','待','寺','会'],4,16,L.INS_PICK_KANJI,1,[14,52,53,54]);
  drill(47,kanji[0].meaning,['二','四','一','三'],1,10,L.INS_PICK_KANJI,2,[56,57,58,59]);
  function verdict(p,kind,spoken) {
    const positive=kind==='right',unknown=kind==='unknown';
    const title=positive?L.DRILL_CORRECT:unknown?L.FEEDBACK_UNKNOWN_TITLE:L.DRILL_WRONG;
    const color=positive?good:unknown?blue:bad;
    const b=group(p,'Hasil jawaban',0,104,390,88,positive?'ok-bg':unknown?'learn-bg':'err-bg');
    if(!unknown) icon(b,positive?'CheckCircle':'XCircle',20,positive?29:17,24,color);
    text(b,title,unknown?20:55,positive?25:14,252,20,color,700);
    iconButton(b,'Volume',L.DRILL_SPEAK_LABEL,334,16,null,'speak:'+(spoken||(p.id===14?'待':p.id===29?'あ':termNow)),color);
    if(!positive) text(b,L.FEEDBACK_REQUEUE,unknown?20:55,45,279,13,color);
  }
  function compare(p,correct,chosen,large=false) {
    const g=panel(p,'Perbandingan',208,186);
    if(chosen) rect(g,'Pemisah',174,16,1,154,'border');
    [correct,chosen].forEach((side,i)=>{
      if(!side) return;
      const x=i*175,w=chosen?175:350;
      mid(g,i?L.FEEDBACK_CHOICE_LABEL:L.FEEDBACK_ANSWER_LABEL,15,14,i?bad:good,700,x,w);
      mid(g,side[0],large?37:45,large?48:side[0].length>4?24:32,i?'ink':good,700,x,w);
      mid(g,side[1],large?111:100,18,'muted',500,x,w);
      mid(g,side[2],144,side[2].length>18?13:15,'ink',500,x,w);
    });
  }
  for(const [id,choice] of [[3,2],[34,0],[35,3],[23,1],[24,-1]]) {
    const ok=choice===1,unknown=choice<0;
    const other=unknown||ok?null:(choices[run?.choice]||choices[choice]);
    const p=screen(id,({3:'Drill — Umpan Balik',23:'Jawaban benar',24:'Saya belum tahu',34:'Pilihan kaeru',35:'Pilihan aruku'})[id]);
    tool(p,ordinal,run?nQuestions:ok?3:4);
    verdict(p,ok?'right':unknown?'unknown':'wrong');
    const side=k=>[words[k].kana,k,words[k].meaning];
    if(ok){
      const g=panel(p,'Kartu yang diingat',208,186);
      text(g,termNow,20,20,200,48,'ink',600);
      text(g,words[termNow].kana+' · '+words[termNow].romaji,22,94,195,16,'muted');
      text(g,words[termNow].meaning,22,126,195,20,'ink',700);
      stage(g,222,22,2);
      listen(g,226,114,termNow);
    } else compare(p,side(termNow),unknown?null:side(other));
    example(p,410,termNow);
    story(p,564,termNow,other);
    if(run&&run.at>=run.first.length){
      const banner=p.children.find(n=>n.name==='Hasil jawaban');
      banner.children=banner.children.filter(n=>n.value!==L.FEEDBACK_REQUEUE);
    }
    dock(p,run&&ordinal===nQuestions?L.DRILL_FINISH:L.DRILL_NEXT,86,null,null,'advance');
  }
  {
    const p=screen(14,'Drill Kanji — Umpan Balik');
    tool(p,4,17);
    verdict(p,'wrong');
    compare(p,['待','ま(つ)','menunggu'],['持','も(つ)','memegang, memiliki'],true);
    const g=panel(p,L.DRILL_RELATED_KOTOBA_EYEBROW,404,146);
    text(g,L.DRILL_RELATED_KOTOBA_EYEBROW,16,12,260,14,blue,700);
    ['待つ','招待'].forEach((k,i)=>{
      const b=hit(g,k,0,38+52*i,350,52,null,'speak:'+k);
      if(i) line(b,0,16);
      text(b,k,16,8,62,24,'ink',500);
      text(b,words[k].kana,88,3,196,14,'muted');
      text(b,words[k].meaning,88,24,216,14);
      icon(b,'Volume',314,16,19);
    });
    story(p,560,'待','持');
    const a=panel(p,L.CONFUSER_AI,650,68);
    row(a,0,L.CONFUSER_AI,'Bandingkan 待 dengan 持',L.LESSON_ROW_MAKE,32,'ai',68,'ink',false);
    dock(p,L.DRILL_NEXT,30,null,null,'advance');
  }
  {
    const p=screen(17,'Kartu baru');
    tool(p,1,3);
    const g=group(p,L.INTRO_NEW_CARD,20,112,350,230,'band',16);
    dot(g,'Level',38,35,38,front);
    mid(g,'N5',24,16,'band',700,16,44);
    text(g,L.MODE_KOTOBA,70,24,120,16,front,500);
    listen(g,230,12,'行く',true);
    mid(g,'行く',65,64,front,500);
    line(g,178,18,314,soft);
    text(g,L.INTRO_NEW_CARD,18,192,180,16,front,700);
    right(g,'1 dari 1',192,16,soft,500,18,105);
    const f=panel(p,L.INTRO_READING,354,104);
    text(f,L.DETAIL_MEANING,16,15,86,15,'muted');
    text(f,words['行く'].meaning,120,14,200,17,'ink',600);
    line(f,51,16);
    text(f,L.INTRO_READING,16,66,86,15,'muted');
    text(f,'いく',120,63,210,18);
    example(p,470,'行く',L.INTRO_EXAMPLE);
    story(p,620);
    dock(p,L.INTRO_TEST,2);
  }
  // FigCraft uses finite snapshots. HTML renders the current result directly.
  // Bits 0..2 identify missed routeOrder. Higher bits hold the size of a retry.
  const outcomes=new Map([[0,19],[3,4]]);
  const sessionTerms=['行く','駅','先生'];
  const termsIn=mask=>sessionTerms.filter((_,i)=>mask & (1<<i));
  if(native){
    let next=98;
    for(let size=0;size<=3;size++)for(let mask=0;mask<8;mask++){
      if(size&&termsIn(mask).length>size)continue;
      const key=size*8+mask;
      if(!outcomes.has(key))outcomes.set(key,next++);
    }
  }
  for(const [key,id] of outcomes) {
    const mask=key%8, size=Math.floor(key/8);
    const ok=mask===0;
    const report=state.result||(size?{review:true,count:size}:null);
    const missed=ok?[]:(report?.missed?.length?report.missed:termsIn(mask).map(term=>[term,null]));
    const total=report?.count||3;
    const description=(size?'Ulangan '+size:'Sesi')+' — '+(ok?'semua benar':termsIn(mask).join(' dan '));
    const p=screen(id,id===19?'Ringkasan, semua benar':id===4?'Ringkasan Sesi':description,true);
    heading(p,L.SUMMARY_TITLE,null,null,true);
    const g=group(p,'Hasil sesi',0,104,390,174,'band');
    text(g,(total-missed.length)+' dari '+total,20,12,197,48,front,700);
    text(g,'benar',22,76,133,20,front,500);
    train(g,204,12,true);
    text(g,(report?.minutes||1)+' menit.'+(report?.review?'':' 1 kartu baru sudah dikenalkan.'),20,115,360,14,soft,500);
    const r=panel(p,'Kemajuan',258,114);
    text(r,'Kotoba N5',18,14,134,16,'ink',700);
    right(r,L.ROUTE_ON_TRACK,16,14,good,700,18,160);
    meter(r,18,55,314,148/674);
    dot(r,'Sekarang',87,58,14,'indicator');
    dot(r,'Posisi',87,58,6,'surface');
    text(r,'148 dari 674 dikuasai',18,70,304,20,blue,700);
    if(report?.review) {
      r.children.length=0;
      mid(r,L.SUMMARY_FREE_NOTE,44,14,'muted',500,8,334);
    }
    if(!ok) {
      const list=panel(p,L.SUMMARY_MISSED_HEADER,384,46+missed.length*60);
      text(list,L.SUMMARY_MISSED_HEADER+' ('+missed.length+')',16,12,318,16,'ink',700);
      missed.forEach(([term,other],i)=>{
        const item=words[term];
        const b=hit(list,term,0,44+60*i,350,60,term==='行く'?74:term==='待つ'?75:term==='先生'?6:83,'word:'+term);
        line(b,0,16);
        text(b,term,16,12,86,24,'ink',600);
        text(b,item.kana,104,7,196,14,blue,700);
        text(b,item.meaning+(other?' · tertukar dengan '+other:''),104,30,211,12,'muted');
        icon(b,'ChevronRight',316,22,16,blue);
      });
    }
    const msg=ok?'Besok sekitar 20 kartu.':'Besok sekitar 20 kartu. '+missed.length+' kartu di atas ikut masuk.';
    if(!report?.review)text(p,msg,20,ok?413:444+missed.length*60,350,14,'muted');
    if(ok)dock(p,L.SUMMARY_TO_HOME,77);
    else dock(p,'Ulangi '+missed.length+' kartu salah',2,L.SUMMARY_TO_HOME,77,'retry');
  }
  {
    const p=screen(18,'Pengantar');
    sign(p,44,168);
    mid(p,L.WELCOME_TITLE,406,30,'ink',700);
    mid(p,'Kotodama melatih kana, kanji, kotoba,\ndan pola. Semua latihan jalan tanpa\ninternet.',470,17,'muted',400);
    dock(p,L.WELCOME_START,28,L.WELCOME_SKIP,1);
  }
  {
    const p=screen(29,'Kana benar');
    tool(p,1,10);
    verdict(p,'right');
    const g=panel(p,'Hiragana',216,304);
    mid(g,'あ',30,96,'ink',500);
    mid(g,'a',165,28,blue,600);
    listen(g,123,232,'あ');
    dock(p,L.DRILL_FINISH,66,null,null,'advance');
  }
  {
    const p=screen(26,'Keluar dari latihan');
    const s=sheet(p,2,502,L.QUIT_TITLE);
    text(s,L.QUIT_TITLE,20,46,350,24,'ink',700);
    text(s,'Jawabanmu tersimpan. Sesi ini bisa\ndilanjutkan dari Beranda.',20,94,350,16,'muted');
    button(s,L.QUIT_CONTINUE,166,2,'primary','return');
    button(s,L.QUIT_SAVE,226,76,'link','exit');
  }
  {
    const p=screen(20,'Latihan bebas');
    const s=sheet(p,1,270,L.FREE_TITLE);
    text(s,L.FREE_TITLE,20,38,288,24,'ink',700);
    iconButton(s,'X',L.ACTION_CLOSE,324,30,1,'return','ink');
    [[L.FREE_COUNT,['5 soal','10 soal','20 soal'],'count',1],[L.FREE_TYPE,[L.FREE_TYPE_NORMAL,L.FREE_TYPE_LISTEN],'type',0],
      [L.FREE_SOURCE,[L.FREE_SOURCE_ALL,L.FREE_SOURCE_WEAK],'source',0]].forEach(([label,items,key,initial],i)=>{
      text(s,label,20,94+i*98,350,15,'ink',600);
      segments(s,20,123+i*98,350,items,key,initial);
    });
    button(s,L.HOME_START_DRILL,456,2,'primary','free');
  }
  {
    const p=screen(21,'Kartu lemah, ajakan cerita');
    const s=sheet(p,1,218,'Kartu lemah');
    iconButton(s,'X',L.ACTION_CLOSE,324,22,1,'return','ink');
    mid(s,'まつ',52,18,'muted');
    mid(s,'待つ',77,62,'ink',600);
    mid(s,'menunggu',164,17,'muted',500);
    const book=group(s,'Buku cerita',131,212,128,80);
    for(const x of [0,64]) group(book,'Halaman',x,0,64,76,'surface',4,blue);
    mid(book,'言',15,32,blue,500,0,64);
    for(let i=0;i<4;i++) rect(book,'Tulisan',74,16+i*13,40-i*3,2,'st2');
    mid(s,'8 kali salah',318,24,'ink',700);
    mid(s,'Ulangan yang sama belum menolong.\nTulis cerita pendek dengan kata-katamu\nsendiri.',369,16,'muted',400);
    button(s,L.WEAK_NOTE_WRITE,464,72,'primary','note:待つ');
    button(s,L.WEAK_NOTE_LATER,528,1,'link');
  }
  function browse(id,name,count) {
    const p=screen(id,name);
    heading(p,L.BROWSE_TITLE,null,count);
    if(id!==12){
      const field=hit(p,L.BROWSE_SEARCH_PLACEHOLDER,20,110,350,48,null,'search','surface',12,'line-strong');
      icon(field,'Search',16,14,20,'muted');
      text(field,state.query||L.BROWSE_SEARCH_PLACEHOLDER,50,14,290,15,'muted');
    }
    const y=id===12?108:168;
    const filters=[['Semua',5,64],['Kana',36,54],['Kanji',16,54],['Kotoba',11,66],['Pola',12,50],['Lemah',37,62]];
    let x=20;
    for(const [label,to,w] of filters){
      const on=id===to;
      const b=hit(p,label,x,y,w,48,to,'filter');
      b.pressed=on;
      if(on) rect(b,'Filter aktif',0,6,w,36,'band',18);
      mid(b,label,14,14,on?front:'muted',on?700:500);
      x+=w;
    }
    nav(p,5);
    return p;
  }
  function wordList(p,items,y,levels) {
    const g=panel(p,'Daftar kata',y,items.length*71);
    items.forEach((word,i)=>{
      const c=words[word];
      const b=hit(g,word,0,i*71,350,71,word==='先生'?6:word==='行く'?74:word==='待つ'?75:word==='駅'?83:null,'word:'+word);
      if(i)line(b,0,16);
      text(b,word,16,5,122,23,'ink',600);
      text(b,c.kana,24+word.length*24,13,130,14,'muted');
      text(b,c.meaning,16,40,214,14,'muted');
      stage(b,226,16,levels[i]||0);
    });
  }
  function legend(p,y) {
    [L.LESSON_LEGEND_MASTERED,L.LESSON_LEGEND_LEARNING,L.LESSON_LEGEND_NEW].forEach((label,i)=>{
      const x=[16,146,260][i];
      rect(p,label,x,y+4,11,11,['st4','st2','st0'][i],2);
      text(p,label,x+18,y,80,13,'muted',500);
    });
  }
  {
    const p=browse(5,'Telusuri','990 kartu');
    const items=state.query?library.filter(k=>[k,...Object.values(words[k])].join(' ').toLowerCase().includes(state.query.toLowerCase())).slice(0,6):
      ['足','行く','駅','学生','学校','先生'];
    if(items.length) text(p,items.length?words[items[0]].kana[0]+' – '+words[items.at(-1)].kana[0]:'',20,230,140,15,blue,700,'left','Rentang bacaan');
    right(p,L.BROWSE_BY_READING,232,14,'muted',500,20);
    if(items.length) wordList(p,items,270,[0,1,0,5,2,1]);
    else mid(p,'Tidak ada kartu yang cocok.\nCoba kata atau arti lain.',350,17,'muted');
  }
  {
    const p=browse(37,'Kartu lemah','8 kartu');
    wordList(p,['行く','学生','先生','待つ','学校','図書館','駅'],232,[2,1,3,2,3,1,2]);
  }
  {
    const p=browse(36,'Telusuri — Kana','46 kartu');
    segments(p,20,232,350,[L.KANA_HIRA,L.KANA_KATA],'script',0);
    segments(p,20,292,350,[L.KANA_GROUP_BASIC,L.KANA_GROUP_DAKUTEN,L.KANA_GROUP_YOON],'group',0);
    text(p,'12/46 hafal · +3 belajar',20,366,350,15,blue,600);
    button(p,'Latih Hiragana · Dasar',404,28);
    const chars=[...'あいうえおかきくけこさしすせそ'];
    chars.forEach((k,i)=>{
      const b=hit(p,k,20+i%5*72,490+Math.floor(i/5)*78,62,68,i===0?28:null,'kana:'+k,i<5?'learn-bg':'surface',10);
      mid(b,k,11,32,'ink',500);
    });
  }
  {
    const p=browse(11,'Telusuri — Bab Kotoba','674 kartu');
    const b=hit(p,L.BROWSE_ALL_LESSONS,20,220,212,48,null,'lessons');
    text(b,L.BROWSE_ALL_LESSONS,0,13,208,14,blue,600);
    const head=group(p,'Bab aktif',20,272,350,104,'band',14);
    dot(head,'Level',44,52,50,front);
    mid(head,'N5',40,18,'band',700,19,50);
    text(head,'OpenJLPT N5',88,19,248,24,front,700);
    text(head,'674 kata · 148 dikuasai',88,59,248,15,soft,500);
    const detail=panel(p,'Progress bab',388,244);
    meter(detail,16,18,318,148/674);
    legend(detail,36);
    button(detail,L.LESSON_CTA,68,2,'primary','start',16);
    row(detail,130,L.LESSON_MARK_ALL,L.LESSON_MARK_ALL_SUB,L.LESSON_ROW_PICK,null,'select',52);
    row(detail,182,L.LESSON_HELP_ROW,'Tambah kartu, buat cerita untuk 674\nkata di pelajaran ini',L.LESSON_ROW_OPEN,38,null,62);
    wordList(p,['会う'],644,[2]);
  }
  {
    const p=browse(12,'Telusuri — Partikel N5','36 soal');
    const a=panel(p,L.PARTICLE_EYEBROW,170,224);
    text(a,L.PARTICLE_EYEBROW,16,14,318,21,'ink',700);
    text(a,'36 soal isi partikel dalam kalimat.',16,48,318,15,'muted');
    button(a,L.PARTICLE_CTA,84,39,'primary','particles',16);
    row(a,150,L.PARTICLE_AI_ROW,'Kalimat baru dari kata yang sudah\nkamu pelajari',L.PARTICLE_AI_GO,32,'ai',74);
    const b=panel(p,L.GRAMMAR_EYEBROW,406,166);
    text(b,L.GRAMMAR_EYEBROW,16,14,310,15,blue,700);
    row(b,42,L.CONJ_ROW,L.CONJ_ROW_SUB,L.ROW_PRACTICE,null,'conjugation',60);
    row(b,102,L.PATTERN_ROW,L.PATTERN_ROW_SUB,L.ROW_PRACTICE,null,'pattern',60);
    text(p,L.PARTICLE_GUIDE_EYEBROW,20,596,350,16,'ink',700);
    const g=panel(p,'Panduan は',628,100);
    const ex=hit(g,'は',0,0,292,100,null,'guide');
    text(ex,'は',16,20,60,40,blue,500);
    text(ex,'dibaca wa',88,21,191,15,'muted');
    text(ex,'Penanda topik kalimat',88,50,201,15,'ink',600);
    iconButton(g,'Volume',L.DRILL_SPEAK_LABEL,298,26,null,'speak:わ');
  }
  {
    const p=browse(16,'Telusuri — Kanji','108 kartu');
    const g=panel(p,'Kanji N5',228,274);
    text(g,'41 dari 108 dikuasai',16,16,184,15,'ink',700);
    right(g,L.KANJI_ORDER_NOTE,18,13,'muted',500,16,135);
    meter(g,16,53,318,41/108);
    legend(g,72);
    button(g,L.KANJI_CTA_N5,104,47,'primary','kanji',16);
    row(g,167,L.LESSON_MARK_ALL,L.KANJI_MARK_ALL_SUB,L.LESSON_ROW_PICK,null,'select',56);
    row(g,223,'Cerita AI kanji (108)',null,L.LESSON_ROW_MAKE,40,null,50);
    const cells=group(p,'Urutan kartu fisik',20,518,350,208);
    kanji.slice(0,15).forEach(({term,order},i)=>{
      const b=hit(cells,term,i%5*72,Math.floor(i/5)*72,62,64,term==='一'?41:null,'symbol:'+term,
        i<5?'band':i<9?'learn-bg':'surface',10,i<5?undefined:i<9?'st2':'border');
      mid(b,term,3,26,i<5?front:'ink',600);
      mid(b,'#'+order,41,12,i<5?front:'muted',500);
    });
  }
  function cardHeader(p,selected) {
    heading(p,L.DETAIL_TITLE,5);
    iconButton(p,'ArrowLeft',L.DETAIL_PREV,191,4+48,null,'step:-1');
    mid(p,(library.indexOf(selected)+1)+' dari '+library.length,66,14,'muted',500,238,86);
    iconButton(p,'ArrowRight',L.DETAIL_NEXT,328,52,null,'step:1');
  }
  for(const [id,word] of [[6,selected],[74,'行く'],[75,'待つ'],[83,'駅']]) {
    const p=screen(id,id===6?'Detail Kartu':'Detail kartu — '+word);
    cardHeader(p,word);
    const c=words[word];
    const g=group(p,'Kosakata',0,112,390,194,'surface');
    mid(g,c.kana,12,18,blue,500);
    mid(g,word,42,54,'ink',600);
    mid(g,c.romaji,116,15,'muted',500);
    listen(g,143,142,word);
    text(p,L.DETAIL_MEANING,20,324,110,15,'muted',500);
    text(p,c.meaning,124,320,246,18,'ink',700);
    example(p,362,word);
    const notes=panel(p,'Catatan dan bantuan',512,136);
    row(notes,0,L.DETAIL_USER_NOTE_EYEBROW,'Belum ada. Tulis dengan\nkata-katamu sendiri.',L.DETAIL_USER_NOTE_WRITE,id===6?27:id===74?81:id===83?85:82,'note:'+word,72,'ink',false);
    row(notes,72,L.DETAIL_AI_ROW,L.DETAIL_AI_ROW_SUB,L.DETAIL_AI_ROW_GO,31,null,64);
    text(p,L.DETAIL_STATUS,20,664,214,15,'ink',600);
    text(p,state.known?L.DETAIL_NOT_SCHEDULED:'Dilatih 3 kali, salah 1 kali',20,690,350,14,'muted');
    stage(p,262,667,state.known?5:1);
    dock(p,state.known?L.DETAIL_UNMARK_KNOWN:L.DETAIL_MARK_KNOWN,({6:25,74:79,75:80,83:84})[id]);
  }
  function kanjiDetail(id,item) {
    const p=screen(id,id===13?'Detail Kanji':'Detail Kanji N5');
    const a=kanji.indexOf(item);
    heading(p,L.DETAIL_TITLE_KANJI,16,'#'+item.order+' dari '+(item.level==='N5'?108:307));
    const g=panel(p,'Papan kanji',112,258);
    dot(g,'Level',39,39,42,'band');
    mid(g,item.level,28,16,front,700,18,42);
    mid(g,item.term,4,84,'ink',500);
    mid(g,item.meaning,119,19,'ink',700);
    listen(g,123,155,item.term);
    const strip=group(g,'Pindah kartu',0,208,350,50,'band');
    for(const dir of [-1,1]){
      const next=kanji[a+dir];
      if(!next||Math.abs(next.order-item.order)!==1)continue;
      const b=hit(strip,next.term,dir<0?0:192,0,158,50,null,'symbol:'+next.term);
      icon(b,dir<0?'ArrowLeft':'ArrowRight',dir<0?16:124,16,18,front);
      mid(b,next.term,10,21,front,600);
    }
    const f=panel(p,'Bacaan dan goresan',382,134);
    [[L.KANJI_KUN,item.kun],[L.KANJI_ON,item.on],[L.KANJI_STROKES,item.strokes]].forEach(([label,value],i)=>{
      text(f,label,16,12+i*43,80,15,'muted');
      text(f,value||'–',116,11+i*43,218,16,'ink',500);
      if(i)line(f,i*43,16);
    });
    const c=panel(p,L.DETAIL_COMPONENTS_EYEBROW,528,120);
    text(c,L.DETAIL_COMPONENTS_EYEBROW,16,12,300,14,blue,700);
    item.parts.slice(0,3).forEach((part,i)=>{
      const b=hit(c,part.glyph,6+i*113,36,112,82,null,'speak:'+part.reading_kana);
      mid(b,part.glyph,0,28,'ink',500);
      mid(b,part.name_id,46,12,'muted',500);
    });
    const story=panel(p,L.DETAIL_BUILTIN_MNEMONIC_EYEBROW,658,64);
    row(story,0,L.DETAIL_BUILTIN_MNEMONIC_EYEBROW,L.KANJI_BUILTIN_SUB,L.DETAIL_AI_ROW_GO,null,'mnemonic',64,'ink',false);
    dock(p,L.WEAK_NOTE_WRITE,id===41?73:71,null,null,'note:'+item.term);
  }
  kanjiDetail(13,kanji.find(k=>k.term===symbol));
  kanjiDetail(41,kanji[0]);
  for(const [id,base] of [[25,6],[79,74],[80,75],[84,83]]){
    const p=screen(id,id===25?'Konfirmasi hafal':'Konfirmasi hafal '+({79:'行く',80:'待つ',84:'駅'})[id]);
    const s=sheet(p,base,484,L.DETAIL_MARK_KNOWN);
    text(s,state.known?L.UNKNOWN_ONE_TITLE:L.KNOWN_ONE_TITLE,20,44,350,22,'ink',700);
    text(s,state.known?'Kartu kembali jadi kartu baru dan muncul\nlagi di latihan.':'Kartu ini tidak akan muncul lagi di latihan.\nBisa dibatalkan kapan saja.',20,96,350,15,'muted');
    button(s,state.known?L.DETAIL_UNMARK_KNOWN:L.DETAIL_MARK_KNOWN,184,base,'primary','known');
    button(s,L.ACTION_CANCEL,246,base,'link','return');
  }
  for(const [id,base,term] of [[27,6,selected],[70,3,'行く'],[71,13,'待'],[72,21,'待つ'],[73,41,'一'],[81,74,'行く'],[82,75,'待つ'],[85,83,'駅']]){
    const p=screen(id,id===27?'Cerita Saya':'Cerita Saya — '+term);
    const s=sheet(p,base,384,L.DETAIL_USER_NOTE_EYEBROW);
    text(s,L.DETAIL_USER_NOTE_EYEBROW,20,40,250,22,'ink',700);
    right(s,id===27?(state.noteTerm||term):term,40,20,blue,700,20,100);
    const field=hit(s,L.DETAIL_USER_NOTE_EYEBROW,20,92,350,142,null,'editor','bg',12,'line-strong');
    text(field,'Tulis satu kalimat cerita untuk\nmengingat kartu ini…',16,16,318,16,'muted');
    right(s,'0/360',244,14,'muted',500,20);
    button(s,L.DETAIL_USER_NOTE_SAVE,294,base,'primary','save');
    button(s,L.ACTION_CLOSE,354,base,'link','return');
  }
  function pref(p,y,title,value,to,action) {
    const b=hit(p,title,0,y,p.w,50,to,action);
    if(y) line(b,0,16);
    text(b,title,16,14,230,15,'ink',500);
    if(value) right(b,value,15,14,blue,600,36,174);
    icon(b,'ChevronRight',b.w-25,19,10,blue);
  }
  {
    const p=screen(7,'Pengaturan');
    heading(p,L.SETTINGS_TITLE,null,'v'+L.APP_VERSION);
    text(p,L.SETTINGS_SECTION_TARGET,20,114,350,16,blue,700);
    const target=panel(p,L.SETTINGS_SECTION_TARGET,146,160);
    row(target,0,L.SETTINGS_EXAM_TARGET,'Jalur ke JLPT N5 · 4 Jul 2027',L.SETTINGS_EXAM_CHANGE,33,null,64,'ink',false);
    line(target,64,16);
    text(target,L.SETTINGS_NEW_PER_DAY,16,74,316,15,'ink',500);
    segments(target,16,102,318,['5','10','15','20'],'quota',1);
    text(p,L.SETTINGS_SECTION_DAILY,20,324,350,16,blue,700);
    const s=panel(p,L.SETTINGS_SECTION_DAILY,356,258);
    text(s,L.SETTINGS_SESSION_SIZE,16,12,316,15,'ink',500);
    segments(s,16,44,318,['10','15','20','30'],'session',3);
    toggle(s,104,L.SETTINGS_AUTO_TTS,'auto',true);
    toggle(s,156,L.SETTINGS_NOTIF_ENABLE,'notify',false);
    pref(s,208,L.SETTINGS_REST,L.SETTINGS_REST_NONE,null,'rest');
    text(p,L.SETTINGS_SECTION_OTHER,20,636,350,16,blue,700);
    const more=panel(p,L.SETTINGS_SECTION_OTHER,670,50);
    pref(more,0,L.SETTINGS_SECTION_LOOK,[L.SETTINGS_THEME_AUTO,L.SETTINGS_THEME_WASHI,L.SETTINGS_THEME_DUSK][state.theme||0],42);
    nav(p,7);
  }
  {
    const p=screen(42,'Pengaturan lanjutan');
    heading(p,L.SETTINGS_TITLE,null,'v'+L.APP_VERSION);
    text(p,L.SETTINGS_SECTION_OTHER,20,116,350,17,blue,700);
    const a=panel(p,L.SETTINGS_SECTION_OTHER,150,424);
    pref(a,0,L.SETTINGS_SECTION_LOOK,L.FOLD_CLOSE,7);
    segments(a,16,58,318,[L.SETTINGS_THEME_AUTO,L.SETTINGS_THEME_WASHI,L.SETTINGS_THEME_DUSK],'theme',0);
    pref(a,122,L.SETTINGS_PICK_VOICE,L.SETTINGS_VOICE_DEFAULT,null,'voice');
    pref(a,172,L.SETTINGS_SECTION_ADVANCED,'Klasik · Pilihan',null,'advanced');
    pref(a,222,L.SETTINGS_AI,'Opsional',32);
    pref(a,272,L.SETTINGS_DATA,L.SETTINGS_FOLD_OPEN,43);
    pref(a,322,L.SETTINGS_ABOUT,L.SETTINGS_FOLD_OPEN,null,'about');
    pref(a,372,L.UPDATE_CHECK_NOW,L.SETTINGS_FOLD_OPEN,null,'update');
    nav(p,7);
  }
  {
    const p=screen(43,'Data dan backup');
    heading(p,L.SETTINGS_TITLE,null,'v'+L.APP_VERSION);
    const g=panel(p,L.SETTINGS_DATA,112,596);
    pref(g,0,L.SETTINGS_DATA,L.FOLD_CLOSE,42);
    row(g,50,L.PACK_INSTALL,L.PACK_NONE,L.PACK_PICK,44,null,78);
    row(g,128,L.SETTINGS_IMPORT_CSV,'0 kartu',L.CSV_PICK,8,null,78);
    pref(g,206,L.SETTINGS_EXPORT_CSV,'',null,'export');
    toggle(g,256,L.AUTO_BACKUP_TOGGLE,'backup',true);
    text(g,'Tersimpan di folder Dokumen/Kotodama,\n3 berkas terakhir. API key tidak ikut.',16,328,318,14,'muted');
    text(g,L.AUTO_BACKUP_NEVER,16,388,318,13,'muted');
    button(g,L.AUTO_BACKUP_NOW,428,null,'outline','backup',16,318,48);
    pref(g,486,L.SETTINGS_EXPORT_JSON,'',null,'export');
    pref(g,536,L.SETTINGS_IMPORT_JSON,'',null,'import');
    nav(p,7);
  }
  {
    const p=screen(33,'Target ujian JLPT');
    const s=sheet(p,7,164,L.JLPT_EYEBROW);
    text(s,L.JLPT_EYEBROW,20,42,350,22,'ink',700);
    right(s,'198 hari lagi',49,13,blue,600,20,110);
    segments(s,20,94,350,['N5','N4','N3','N2','N1'],'level',0);
    text(s,'Tanggal ujian N5',20,172,240,15,'muted');
    const cal=group(s,'Kalender',20,207,350,334,'bg',12);
    iconButton(cal,'ArrowLeft',L.DATE_PREV_MONTH,6,2,null,'month:-1');
    mid(cal,'Juli 2027',14,17,'ink',700);
    iconButton(cal,'ArrowRight',L.DATE_NEXT_MONTH,296,2,null,'month:1');
    ['Sen','Sel','Rab','Kam','Jum','Sab','Min'].forEach((label,i)=>mid(cal,label,58,13,'muted',500,i*50,50));
    for(let i=0;i<31;i++){
      const cell=hit(cal,String(i+1),((i+3)%7)*50,88+Math.floor((i+3)/7)*48,50,48,7,'day:'+(i+1));
      if(i===3)dot(cell,'Tanggal ujian',25,23,42,'primary');
      mid(cell,String(i+1),13,15,i===3?front:'ink',600);
    }
    text(s,'550 dari 990 kartu belum dipelajari',20,552,350,16,'ink',600);
    button(s,L.JLPT_CLEAR,592,7,'link','clear',20,350,48);
  }
  {
    const p=screen(8,'Impor CSV');
    heading(p,L.CSV_TITLE,43,L.CSV_BADGE_LOCAL);
    const g=panel(p,'File lokal',116,210);
    text(g,'koleksi_n5_anki.csv',16,16,318,21,'ink',700);
    text(g,'477 KB · 698 baris data · 47 pelajaran',16,54,318,14,'muted');
    line(g,94,16);
    [[L.CSV_STAT_UNIQUE,'623',L.CSV_STAT_UNIQUE_SUB],[L.CSV_STAT_MERGED,'75',L.CSV_STAT_MERGED_SUB],[L.CSV_STAT_ERROR,'0',L.CSV_STAT_ERROR_SUB]].forEach(([label,n,desc],i)=>{
      const x=4+114*i;
      mid(g,label,112,13,'muted',500,x,114);
      mid(g,n,134,26,i? 'ink':blue,700,x,114);
      mid(g,desc,174,13,'muted',400,x,114);
    });
    const warn=group(p,L.CSV_WARN_TITLE,20,346,350,144,'err-bg',14);
    icon(warn,'AlertTriangle',16,22,20,bad);
    text(warn,L.CSV_WARN_TITLE,50,19,290,16,bad,700);
    text(warn,'Kalau lisensi file ini belum jelas, pakai\nuntuk dirimu sendiri. Impor tidak\nmenimpa progres lama.',50,56,288,15,bad);
    const card=panel(p,L.CSV_PREVIEW_EYEBROW,510,138);
    text(card,L.CSV_PREVIEW_EYEBROW,16,16,318,14,blue,600);
    text(card,'学生 (がくせい) → pelajar, mahasiswa',16,50,322,16,'ink',600);
    text(card,'GUID: kotodama:kotoba:custom:gakusei:id',16,96,322,13,'muted');
    dock(p,'Impor 623 kartu',9,L.CSV_CANCEL,43);
  }
  {
    const p=screen(9,'Impor Selesai');
    heading(p,L.CSV_DONE_TITLE,null,L.CSV_BADGE_LOCAL);
    sign(p,44,202);
    mid(p,'623 kartu ditambahkan',430,28,'ink',700);
    mid(p,'Kartu tersimpan di HP.\nProgres lama tetap utuh.',494,17,'muted',400);
    dock(p,L.CSV_DONE_START,17);
  }
  {
    const p=screen(10,'Mode Motor (Shadowing)',true);
    heading(p,L.COMMUTE_TITLE,1,'20 kartu',true);
    const g=group(p,'Pemutar',0,104,390,316,'band');
    const word=state.playWord||'あそこ';
    mid(g,state.playing?L.COMMUTE_PHASE_JP:L.COMMUTE_PHASE_READY,8,14,soft,600);
    mid(g,word,42,48,front,600);
    mid(g,words[word].meaning,114,19,front,600);
    mid(g,words[word].example,148,16,soft,500);
    const prev=iconButton(g,'Previous',L.ACTION_PREVIOUS,72,211,null,'track:-1',front);
    prev.disabled=!state.playing;
    const play=hit(g,state.playing?L.MINI_PAUSE:L.MINI_PLAY,155,195,80,80,null,'play',front,40);
    icon(play,state.playing?'Pause':'Play',28,27,26,'band');
    const next=iconButton(g,'Next',L.ACTION_NEXT,270,211,null,'track:1',front);
    next.disabled=!state.playing;
    mid(g,L.COMMUTE_BACKGROUND_NOTE,288,13,front,400);
    const options=panel(p,L.COMMUTE_FOLLOW_LABEL,432,236);
    text(options,L.COMMUTE_FOLLOW_LABEL,16,12,318,15,'ink',600);
    segments(options,16,42,318,[L.COMMUTE_FOLLOW_OFF,L.COMMUTE_FOLLOW_ON],'follow',0);
    text(options,L.COMMUTE_FOLLOW_HINT,16,102,320,13,'muted');
    text(options,L.COMMUTE_SOURCE,16,138,310,15,'ink',600);
    segments(options,16,170,318,[L.COMMUTE_SOURCE_LEARNED,L.COMMUTE_SOURCE_LESSON,L.COMMUTE_SOURCE_LEECH],'motorSource',0);
    const audio=panel(p,L.COMMUTE_OPTIONS,680,104);
    pref(audio,0,L.COMMUTE_OPTIONS,'1,0× JP · 1,2× ID · 2,5 dtk',null,'audio');
    pref(audio,50,L.COMMUTE_VOICES,'Ganti',null,'voice');
  }
// Two editable views of a single progress page. The same groups reflow in HTML.
  function section(p,name,y,h,flow,fill='surface'){
    const g=group(p,name,0,y,390,h,fill);
    g.flow=flow;
    return g;
  }
  function progressLink(p,y,label,detail,to,action,primary=false){
    const b=hit(p,label,20,y,350,76,to,action,primary?'primary':'surface',16);
    b.flow='shortcut';
    text(b,label,16,14,286,16,primary?front:'ink',700);
    text(b,detail,16,42,286,14,primary?front:'muted',400);
    icon(b,primary?'ArrowRight':'ChevronRight',314,28,20,primary?front:blue);
    return b;
  }
  {
    const p=screen(15,'Progres',true);
    const board=section(p,'Tujuan ujian',48,164,'destination','band');
    text(board,L.NAV_PROGRESS,20,16,164,20,front,700);
    right(board,'4 Jul 2027',20,14,soft,500,20,166);
    text(board,'JLPT N5',20,64,180,32,front,700);
    text(board,'198 hari lagi',20,112,174,16,soft,500);
    train(board,208,62,true);
    const path=section(p,'Capaian per materi',212,228,'mastery');
    const columns=[
      ['Materi','Dikuasai','Baru/hari'],
      ['Kana','208/208','Selesai'],
      ['Kanji','41/108','1'],
      ['Kotoba','148/674','3']
    ];
    columns.forEach(([subject,amount,pace],i)=>{
      const r=group(path,subject,20,8+i*42,350,42);
      r.flow='subject';
      if(i)line(r,0);
      text(r,subject,0,11,100,i?16:14,i?'ink':'muted',i?600:500);
      right(r,amount,11,i?16:14,i?'ink':'muted',500,116,124);
      right(r,pace,11,14,i===1?good:i?blue:'muted',i?700:500,0,110);
    });
    const more=hit(path,'Telusuri semua kartu',20,176,350,52,5);
    more.flow='levels';
    line(more,0);
    text(more,'Telusuri semua',0,16,116,14,blue,700);
    right(more,'N4 · 0/630 kata · 0/199 kanji',16,14,'muted',500,28,204);
    icon(more,'ChevronRight',332,17,18,blue);
    progressLink(p,460,'Latih kartu lemah','Contoh 2 dari 8 kartu',2,'weak',true);
    progressLink(p,544,'Bedakan 2 pasang kata','行く dan 来る  ·  待つ dan 持つ',126,'pairs');
    const stats=hit(p,'Statistik latihan',20,636,350,80,22,'stats',undefined,12);
    stats.flow='disclosure';
    icon(stats,'BarChart',0,28,24,blue);
    text(stats,stats.name,40,16,268,16,'ink',700);
    text(stats,'Jadwal, partikel dan aktivitas',40,44,268,14,'muted');
    icon(stats,'ChevronRight',330,30,20,blue);
    nav(p,15);
  }
  {
    const p=screen(22,'Progres, bagian bawah');
    heading(p,'Statistik latihan',15);
    const stats=section(p,'Jadwal dan retensi',104,246,'forecast');
    text(stats,'Jatuh tempo 7 hari',20,12,350,16,'ink',700);
    const chart=group(stats,'Jadwal',20,46,350,118);
    chart.flow='bars';
    const due=[3,20,17,5,12,21,8];
    const peak=Math.max(...due,1);
    due.forEach((v,i)=>{
      const day=['Hari ini','Sab','Min','Sen','Sel','Rab','Kam'][i];
      const col=group(chart,day+' · '+v+' kartu',50*i,0,50,118);
      col.flow='bar';
      const h=Math.round(63*v/peak);
      mid(col,String(v),70-h,14,i?'ink':blue,700);
      rect(col,'Jatuh tempo',12,92-h,26,h,i?'st3':'primary',4).fraction=v/peak;
      mid(col,day,100,12,i?'muted':blue,i?500:700);
    });
    const recap=group(stats,'Rekap',20,178,350,64);
    recap.flow='recap';
    for(const [i,label,value] of [[0,'Kemarin','18 jawaban'],[1,L.PROGRESS_RETENTION,'87% dari 112 jawaban']]){
      text(recap,label,0,i*28,150,14,'muted');
      right(recap,value,i*28,14,'ink',500,0,195);
    }
    const g=section(p,L.PROGRESS_PARTICLES,362,128,'particles');
    text(g,L.PROGRESS_PARTICLES,20,24,130,16,'ink',700);
    button(g,'Latih は',10,132,'outline','particles',242,128,48);
    for(const [i,k,v] of [[0,'は','7/12 · 58%'],[1,'が','9/12 · 75%'],[2,'を','11/12 · 92%']]){
      const score=group(g,'Partikel '+k,20+i*120,64,110,54);
      score.flow='score';
      mid(score,k,0,16,'ink',700);
      mid(score,v,28,14,'muted',500);
    }
    const heat=section(p,L.PROGRESS_ACTIVITY,502,228,'activity');
    text(heat,L.PROGRESS_ACTIVITY,20,14,350,16,'ink',700);
    text(heat,'6 hari berturut · terbaik 14 hari',20,42,350,14,'muted');
    const grid=group(heat,'Riwayat latihan',20,76,350,110);
    grid.flow='heat';
    let active=0;
    ['Sen','Rab','Jum'].forEach((day,i)=>text(grid,day,0,i*32,36,12,'muted'));
    for(let t=0;t<110;t++){
      const n=t===103||t<28?0:t>=104?1+t%4:
        t===57||t===72||t===101?0:t>57&&t<72?1+t%4:((t*73+t*t*11)%41)%5;
      if(n)active++;
      const x=46+Math.floor(t/7)*19,y=t%7*16;
      if(n)rect(grid,'Hari '+(t+1),x,y,16,13,'st'+n,3);
      else dot(grid,'Tanpa latihan',x+8,y+6,5,'st1');
    }
    const key=group(heat,'Skala aktivitas',20,194,350,22);
    key.flow='legend';
    text(key,active+' hari aktif',0,0,132,14,blue,500);
    text(key,'Sedikit',146,2,50,12,'muted');
    for(let i=1;i<=4;i++)rect(key,'Skala '+i,190+18*i,4,14,12,'st'+i,3);
    right(key,'Banyak',2,12,'muted',400,0,65);
    nav(p,15);
  }

  // Short, self-contained examples. Never touch today's queue or its score.
  const checks=[
    [126,'Pasangan 1 dari 2','Mana yang berarti “pergi”?',['行く','来る'],0,'行く berarti pergi.\n来る berarti datang.',129],
    [129,'Pasangan 2 dari 2','Mana yang berarti “membawa”?',['待つ','持つ'],1,'持つ berarti membawa.\n待つ berarti menunggu.',15],
    [132,'Contoh partikel','私（　）インドネシアから来ました。',['を','で','は','へ'],2,'は menandai topik kalimat,\nyaitu 私.',15]
  ];
  for(const [base,title,prompt,options,answer,explain,next] of checks){
    const q=screen(base,title);
    heading(q,title,15);
    const ask=panel(q,'Soal',124,234);
    mid(ask,prompt,100,base===132?18:20,'ink',500,8,334);
    if(base===132){
      mid(ask,L.INS_PARTICLE,52,16,blue,700);
      mid(ask,'Saya berasal dari Indonesia.',150,14,'muted');
    }
    options.forEach((v,i)=>{
      const x=20+180*(i%2),y=(options.length===2?512:400)+Math.floor(i/2)*116;
      const b=hit(q,v,x,y,170,104,base+(i===answer?1:2),'check:'+i,'surface',16,'line-strong');
      mid(b,v,28,32,'ink',500);
    });
    button(q,L.DRILL_UNKNOWN,648,base+2,'link','check:?');
    for(const ok of [true,false]){
      const f=screen(base+(ok?1:2),title+' — '+(ok?'benar':'pembahasan'));
      heading(f,title,15);
      const detail=panel(f,'Pembahasan',140,304);
      mid(detail,ok?L.DRILL_CORRECT:'Jawaban',32,16,ok?good:blue,700);
      mid(detail,options[answer],86,48,'ink',600);
      mid(detail,explain,194,16,'ink',500);
      dock(f,next===15?'Kembali ke Progres':'Pasangan berikutnya',next);
    }
  }
  {
    const p=screen(31,'Bantuan AI');
    const s=sheet(p,6,394,L.DETAIL_AI_ROW);
    text(s,'Bantuan AI untuk '+selected,20,44,350,21,'ink',700);
    row(s,104,L.AI_HELP_STORY,'Draf untuk Cerita Saya. Kamu cek dulu\nsebelum disimpan.',L.LESSON_ROW_MAKE,46,null,90);
    row(s,194,L.AI_HELP_EXAMPLE,L.AI_HELP_EXAMPLE_SUB,L.LESSON_ROW_MAKE,32,'ai',78);
    text(s,'Memakai API key DeepSeek-mu. Kata,\nbacaan, dan arti kartu ini dikirim ke DeepSeek.',20,304,350,15,'muted');
  }
  {
    const p=screen(32,'Pengaturan AI');
    heading(p,L.SETTINGS_AI,42);
    text(p,'Fitur AI tidak wajib. Tanpa key, semua\nlatihan tetap jalan tanpa internet.',20,132,350,17,'muted');
    const key=panel(p,L.AI_KEY_FIELD,222,204);
    text(key,L.AI_KEY_FIELD,16,18,314,16,'ink',600);
    const field=hit(key,L.AI_KEY_FIELD,16,60,318,48,null,'key','bg',10,'line-strong');
    text(field,'sk-…',16,13,240,16,'muted');
    button(key,L.SETTINGS_AI_SAVE,128,null,'primary','key',16);
    const privacy=panel(p,L.AI_KNOW_TAB,450,250);
    text(privacy,L.AI_KNOW_TAB,16,20,318,18,blue,600);
    text(privacy,'Key hanya disimpan di HP ini dan tidak\nikut Backup JSON.',16,68,318,16);
    text(privacy,'Saat kamu memakai fitur AI, data kartu\nyang diminta dikirim ke DeepSeek.\nBiayanya ditagih DeepSeek ke akunmu.',16,140,318,16);
  }
  {
    const p=screen(38,'Tambah kartu');
    heading(p,L.AI_CARDS_TITLE,11);
    const g=panel(p,L.AI_CARDS_TITLE,124,330);
    text(g,'OpenJLPT N5',16,20,318,21,'ink',700);
    text(g,'Tema (opsional)',16,84,318,15,'ink',600);
    const input=hit(g,L.AI_CARDS_THEME,16,116,318,52,null,'topic','bg',10,'line-strong');
    text(input,L.LESSON_AI_HINT_PLACEHOLDER,16,14,288,15,'muted');
    text(g,L.AI_CARDS_COUNT,16,204,318,15,'ink',600);
    segments(g,16,242,318,[L.LESSON_AI_COUNT_5,L.LESSON_AI_COUNT_10],'aiCount',0);
    dock(p,L.LESSON_AI_SUBMIT,32,null,null,'ai');
  }
  {
    const p=screen(39,'Latihan partikel');
    tool(p,1,10);
    const g=panel(p,L.PARTICLE_EYEBROW,116,260);
    text(g,L.DRILL_PARTICLE_CLOZE_BADGE,16,18,318,15,blue,700);
    text(g,L.INS_PARTICLE,16,62,318,18,'ink',600);
    text(g,'私　　インドネシアから来ました。',16,128,318,19);
    text(g,'わたし',14,108,60,12,'muted');
    text(g,'き',215,108,32,12,'muted');
    rect(g,'Rumpang',40,149,29,3,'indicator');
    text(g,'Saya berasal dari Indonesia.',16,194,318,16,'muted');
    ['を','で','は','へ'].forEach((t,i)=>{
      const b=hit(p,t,20+(i%2)*180,408+Math.floor(i/2)*134,170,122,61+i,'particle:'+t,'surface',14,'line-strong');
      mid(b,String(i+1),12,12,'muted',600,8,26);
      mid(b,t,31,42,'ink',500);
    });
    button(p,L.DRILL_UNKNOWN,730,65,'link','particle:?');
  }
  {
    const p=screen(40,'Cerita AI');
    heading(p,L.AI_BATCH_TITLE,16);
    const g=panel(p,L.AI_BATCH_TITLE,120,174);
    text(g,'Kanji N5',16,18,166,20,'ink',700);
    right(g,'5 dari 108',22,16,blue,600,16);
    meter(g,16,72,318,5/108);
    text(g,'Membuat cerita untuk kata yang belum\npunya Cerita Saya.',16,104,318,15,'muted');
    const list=panel(p,L.AI_BATCH_NOW,310,348);
    kanji.slice(0,6).forEach((c,i)=>{
      if(i) line(list,i*58,16);
      text(list,c.term,16,10+i*58,48,26,'ink',600);
      text(list,c.meaning,78,19+i*58,136,15);
      right(list,i<5?L.AI_BATCH_SAVED:L.AI_BATCH_NOW,20+i*58,14,i<5?good:blue,600,16);
    });
    button(p,L.AI_BATCH_STOP,692,16,'outline','stop');
    mid(p,L.AI_BATCH_KEEP,764,14,'muted',400);
  }
  {
    const p=screen(44,'Paket data');
    heading(p,L.PACK_TITLE,43);
    text(p,'Pilih file CSV dari deck Anki Nihongo to\nJapan, N5 sampai N1. Boleh sekaligus.\nCukup sekali.',20,132,350,17);
    const g=panel(p,'File pilihan',248,212);
    row(g,0,'1 file dipilih',null,L.PACK_CHANGE_FILES,null,'file',62,'ink',false);
    line(g,62,16);
    text(g,'Kotoba N5',16,90,248,21,'ink',700);
    text(g,'623 kartu · 47 pelajaran',16,130,318,15,'muted');
    text(g,'koleksi_n5_anki.csv',16,164,318,14,'muted');
    icon(g,'CheckCircle',298,92,26,good);
    text(p,L.PACK_LOCAL_TITLE,20,500,350,18,blue,700);
    text(p,'Paket tidak ikut Backup JSON. Kalau pindah\nHP, pasang lagi dari file yang sama.',20,544,350,16,'muted');
    dock(p,'Pasang 623 kartu',45,L.ACTION_LATER,43);
  }
  {
    const p=screen(45,'Paket terpasang');
    heading(p,L.PACK_DONE_TITLE,43);
    sign(p,44,126);
    mid(p,'623 kata terpasang',332,27,'ink',700);
    mid(p,'Kotoba N5 siap. Kata yang sama digabung\njadi satu kartu, dan progres lama tetap utuh.',384,16,'muted',400);
    const g=panel(p,L.PACK_DONE_TITLE,462,238);
    text(g,L.PACK_MATCHED,16,15,266,15);
    right(g,'600',15,15,blue,700,16);
    text(g,L.PACK_ADDED,16,52,244,15);
    right(g,'23',52,15,blue,700,16);
    row(g,88,L.PACK_TARGET,'Jalur ke JLPT N5 · 4 Jul 2027',L.DETAIL_STORY_CHANGE,33,null,72);
    row(g,160,L.PACK_SEE_LESSONS,'47 pelajaran di tab Kotoba',L.PACK_OPEN,11,null,74);
    dock(p,L.PACK_START,17);
  }
  {
    const p=screen(46,'Draf cerita');
    heading(p,L.DETAIL_USER_NOTE_EYEBROW,31);
    const card=panel(p,'Kata',120,108);
    text(card,selected,16,20,158,36,'ink',600);
    text(card,words[selected].meaning+' · '+words[selected].kana,16,72,318,14,'muted');
    const g=panel(p,L.AI_DRAFT_TAB,244,354);
    row(g,0,L.AI_DRAFT_TAB,null,L.AI_DRAFT_REDO,null,'ai',60,'ink',false);
    const field=hit(g,L.AI_DRAFT_TAB,16,70,318,172,null,'editor','bg',10,'line-strong');
    text(field,'Tulis satu kalimat cerita untuk\nmengingat kartu ini…',14,16,290,15,'muted');
    text(g,'Ubah sesukamu. Baru tersimpan\nsetelah kamu menekan Simpan.',16,266,252,14,'muted');
    right(g,'0/360',267,14,'muted',500,16,64);
    dock(p,L.AI_DRAFT_SAVE,6,L.AI_DRAFT_DISCARD,31,'save');
  }
  // State-specific destinations keep the chosen option visible in native playback.
  // Directly selectable examples for the remaining two daily cards.
  for(const [base,term,opts,step] of [[86,'駅',['学校','朝','駅','足'],2],[92,'先生',['先生','学生','図書館','学校'],3]]){
    drill(base,term,opts.map(k=>words[k].kana),step,3,L.INS_READING,opts.indexOf(term),opts.map((_,i)=>base+i+1));
    for(const [i,other] of [...opts,null].entries()){
      const correct=other===term;
      const last=step===3;
      const p=screen(base+1+i,term+' — '+(other?words[other].kana:L.DRILL_UNKNOWN));
      tool(p,step,correct?3:4);
      verdict(p,correct?'right':other?'wrong':'unknown',term);
      const side=k=>[words[k].kana,k,words[k].meaning];
      compare(p,side(term),other&&!correct?side(other):null);
      example(p,410,term);
      story(p,564,term,correct?null:other);
      dock(p,last&&correct?L.DRILL_FINISH:L.DRILL_NEXT,last?(correct?19:4):92,null,null,'advance');
    }
  }
  for(const [id,source,answer,options] of [
    [48,28,'a',['i','u','e',null]], [52,30,'待',['待','寺','会',null]],
    [56,47,'一',['二','四','一','三',null]], [61,39,'は',['を','で','は','へ',null]]
  ]) {
    const name=({28:'Kana',30:'Kanji N4',47:'Kanji N5',39:'Partikel'})[source];
    const prompt=({28:'あ',30:'menunggu',47:'satu',39:'私はインドネシアから来ました。'})[source];
    const spoken=({28:'あ',30:'待',47:'一',39:'私はインドネシアから来ました。'})[source];
    for(const [i,pick] of options.entries()){
      const correct=pick===answer;
      const p=screen(id+i,name+' — '+(pick||L.DRILL_UNKNOWN));
      tool(p,source===30?4:1,(source===30?16:10)+Number(!correct));
      verdict(p,correct?'right':pick?'wrong':'unknown',spoken);
      const g=panel(p,'Pertanyaan dan jawaban',210,354);
      mid(g,prompt,32,source===39?18:source===30?34:60,'ink',500);
      line(g,136,20);
      if(pick&&!correct)rect(g,'Pemisah',174,164,1,156,'border');
      const w=pick&&!correct?175:350;
      mid(g,L.FEEDBACK_ANSWER_LABEL,175,16,good,700,0,w);
      mid(g,answer,206,60,'ink',600,0,w);
      if(w===175) {
        mid(g,L.FEEDBACK_CHOICE_LABEL,175,16,bad,700,175,w);
        mid(g,pick,206,60,'ink',500,175,w);
      }
      if(source===39)mid(p,'Saya berasal dari Indonesia.',590,16,'muted',500);
      dock(p,correct?L.DRILL_FINISH:L.DRILL_NEXT,correct?({28:66,30:69,47:67,39:68})[source]:source,null,null,'advance');
    }
  }
  for(const [id,label,again,back] of [[66,'Kana',28,36],[67,'Kanji N5',47,16],[68,'Partikel',39,12],[69,'Kanji N4',30,13]]) {
    const p=screen(id,'Ringkasan — '+label,true);
    heading(p,L.SUMMARY_TITLE,null,null,true);
    const g=group(p,'Hasil sesi',0,104,390,292,'band');
    train(g,114,18,true);
    mid(g,id===69?'16 dari 16 benar':'10 dari 10 benar',132,32,front,700);
    mid(g,'4 menit.',200,16,soft,500);
    button(p,id===68?L.SUMMARY_AGAIN_PARTICLE:L.SUMMARY_AGAIN_GROUP,594,again,'outline');
    dock(p,L.SUMMARY_BACK_BROWSE,back,L.SUMMARY_HOME,1);
  }
  // Component masters live on the boards, outside the mobile flows.
  function board(name,title,subtitle) {
    const p=group(null,name,0,0,1120,900,'bg');
    boards.push(p);
    const bar=group(p,'Judul papan',0,0,1120,146,'band');
    text(bar,title,44,32,856,34,front,700);
    text(bar,subtitle,44,92,966,17,soft);
    right(bar,'Kotodama  /  v'+L.APP_VERSION,47,16,front,600,44,240);
    return p;
  }
  {
    const p=board('DS-01 Tokens & Typography','Indigo Ink','Warna dan tipografi untuk latihan dalam dua kondisi cahaya.');
    const keys=['bg','surface','alt','ink','muted','border','primary','accent-text','band','indicator','ok-text','err-text'];
    for(const [i,mode] of ['washi','dusk'].entries()) {
      const g=group(p,'Palet '+mode,44+i*526,184,506,380,'surface',16);
      g.mode=mode;
      text(g,i?'Indigo Gelap':'Indigo Terang',24,20,420,22,'ink',700);
      keys.forEach((token,j)=>{
        const x=24+(j%4)*116,y=72+Math.floor(j/4)*100;
        group(g,token,x,y,104,36,token,6,'line-strong');
        text(g,token,x,y+42,113,14,'ink',600);
        text(g,data[mode][token],x,y+64,113,13,'muted');
      });
    }
    text(p,'Font sistem',44,610,450,23,'ink',700);
    text(p,'Roboto di Android. Huruf Jepang mengikuti font perangkat.',44,656,800,16,'muted');
    text(p,'先生',44,716,220,74,'ink',600);
    text(p,'せんせい',50,698,192,17,blue,500);
    text(p,'Judul layar',320,712,300,22,'ink',700);
    text(p,'Tombol dan baris',320,766,300,16,blue,700);
    text(p,'Isi dan arti kartu',320,814,300,15);
    text(p,'20 px  /  medium',688,718,300,16,'muted');
    text(p,'16 px  /  tebal',688,767,300,16,'muted');
    text(p,'16 px  /  normal',688,813,300,16,'muted');
  }
  {
    const p=board('DS-02 Icons & Safe Layout','Ikon dan area sentuh','Area atas 48 px, area bawah 34 px. Setiap tombol punya bidang sentuh minimal 48 × 48 px.');
    const icons=Object.keys(data.icons);
    icons.forEach((k,i)=>{
      const x=44+i%4*164,y=190+Math.floor(i/4)*80;
      icon(p,k,x,y,24,blue);
      text(p,k,x,y+40,154,14,'muted',500);
    });
    const g=group(p,'Anatomi layar',744,186,276,610,'surface',16,'line-strong');
    [[0,36,'Area atas · 48','alt'],[36,44,'Judul · 56','learn-bg'],[80,454,'Konten · 638','surface'],
      [534,52,'Menu · 68','learn-bg'],[586,24,'Area bawah · 34','alt']].forEach(([y,h,name,c])=>{
        rect(g,name,0,y,276,h,c);
        mid(g,name,y+(h-19)/2,14,blue,600);
      });
    text(p,'390 × 844 px',746,816,308,19,'ink',600);
    rect(p,'Ikon aplikasi',44,716,100,100,'primary',24);
    mid(p,'あ',728,56,front,600,44,100);
    text(p,'Ikon aplikasi',176,730,476,20,'ink',700);
    text(p,'Huruf あ putih pada dasar indigo.',176,774,494,16,'muted');
  }
  {
    const p=board('DS-03 Components','Kontrol dan navigasi','Komponen utama untuk tab, suara, jawaban, pilihan tunggal, dan tindakan sesi.');
    const masters=new Map();
    function collect(n) {
      if(n.master&&!masters.has(n.master))masters.set(n.master,n);
      n.children?.forEach(collect);
    }
    Object.values(screens).forEach(collect);
    const strip=group(p,'Empat tab',44,198,416,214,'surface',14);
    text(strip,'Menu bawah',16,18,372,19,'ink',700);
    [true,false].forEach((active,j)=>tabs.forEach((id,i)=>{
      const key='Tab '+[L.NAV_HOME,L.NAV_BROWSE,L.NAV_PROGRESS,L.NAV_SETTINGS][i]+(active?' aktif':'');
      strip.children.push({...masters.get(key),name:key,x:16+96*i,y:58+72*j,component:true});
    }));
    const s=group(p,'Tindakan',44,444,416,382,'surface',14);
    text(s,'Tindakan',20,24,336,19,'ink',700);
    button(s,L.HOME_START_DRILL,80);
    button(s,L.DETAIL_MARK_KNOWN,156,25,'outline');
    button(s,L.DRILL_UNKNOWN,230,24,'link');
    s.children.push({...masters.get('Suara'),component:true,x:20,y:308});
    group(s,'Latar invers',196,292,168,76,'band',14);
    listen(s,228,308,'行く',true);
    s.children.at(-1).component=true;
    const c=group(p,'Pilihan',510,198,566,628,'surface',14);
    text(c,'Pilihan',24,18,450,19,'ink',700);
    segments(c,24,70,518,[L.SETTINGS_THEME_AUTO,L.SETTINGS_THEME_WASHI,L.SETTINGS_THEME_DUSK],'theme',0);
    toggle(c,146,L.SETTINGS_AUTO_TTS,'auto',true);
    toggle(c,198,L.SETTINGS_NOTIF_ENABLE,'notify',false);
    text(c,'Status jawaban',24,290,440,19,'ink',700);
    [L.DRILL_CORRECT,L.DRILL_WRONG,L.FEEDBACK_UNKNOWN_TITLE].forEach((title,i)=>{
      const g=group(c,title,24,350+i*82,518,66,['ok-bg','err-bg','learn-bg'][i],10);
      if(i<2) icon(g,i?'XCircle':'CheckCircle',20,21,24,i?bad:good);
      text(g,title,62,20,370,18,[good,bad,blue][i],700);
    });
  }
  {
    const p=board('DS-04 Papan Stasiun','Papan stasiun','Jalur ujian menunjukkan posisi. Pita pada kanji menghubungkan dua kartu di sisi kiri dan kanan.');
    const rail=group(p,'Jalur',44,194,390,192,'surface',16);
    homeRoute(rail,false).y=5;
    const sample=screens[13].children.find(n=>n.name==='Papan kanji');
    p.children.push({...sample,x:64,y:418});
    text(p,'Posisi dalam sesi',44,736,380,19,'ink',700);
    const toolSample=group(p,'Contoh posisi',44,748,390,108);
    tool(toolSample);
    const art=group(p,'Ilustrasi',484,194,592,634,'surface',16);
    text(art,'Pengantar dan paket data',28,28,536,19,'ink',700);
    sign(art,145,86);
    line(art,304,28);
    text(art,'Beban hari ini dan akhir sesi',28,338,530,19,'ink',700);
    const scene=group(art,'Papan hari ini',101,378,390,176,'band');
    skyline(scene);
    mid(art,'Garis, jendela, pintu, roda, dan rel tetap bisa diedit.',568,16,'muted',400);
  }
  return {screens,boards,library,outcomes};
}
if (typeof module!=='undefined') module.exports=createBoards;
