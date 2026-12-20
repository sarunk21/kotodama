const fs=require('node:fs');
const path=require('node:path');
const os=require('node:os');
const assert=require('node:assert/strict');
const {execFileSync}=require('node:child_process');
const cli=process.env.FIGCRAFT_CLI||'C:/Program Files/ArtCraft/FigCraft/figcraft-cli.exe';
const tmp=fs.mkdtempSync(path.join(os.tmpdir(),'kotodama-check-'));
const out=path.join(tmp,'design.json');
try{
  execFileSync(cli,['convert',path.join(__dirname,'kotodama-v2.figcraft'),out]);
  const doc=JSON.parse(fs.readFileSync(out,'utf8'));
  const nodes=new Map(Object.values(doc.nodes).map(n=>[n.id,n]));
  const screens=nodes.get(doc.pages[1]);
  const frames=screens.children.map(id=>nodes.get(id));
  assert.equal(screens.flows.length,2);
  assert.equal(frames.length,67);
  const reached=new Set(),geometry=new Set();
  let interactions=0;
  for(const [index,dir] of ['design-system','screens'].entries()){
    const names=nodes.get(doc.pages[index]).children.map(id=>nodes.get(id).name+'.png');
    assert.deepEqual(fs.readdirSync(path.join(__dirname,'exports',dir)).sort(),names.sort());
  }
  function visit(id){
    if(reached.has(id))return;
    reached.add(id);
    const n=nodes.get(id);
    for(const item of n.interactions||[]){
      interactions++;
      for(const a of item.actions){assert(screens.children.includes(a.dest));visit(a.dest)}
    }
    for(const child of n.children||[])visit(child);
  }
  for(const flow of screens.flows)visit(flow.start);
  for(const frame of frames){
    assert.deepEqual([frame.width,frame.height],[390,844]);
    const pos=(frame.transform||[0,0]).slice(-2).join(',');
    assert(!geometry.has(pos));geometry.add(pos);
  }
  const missing=frames.filter(f=>!f.name.startsWith('Gelap ')&&!reached.has(f.id)).map(f=>f.name);
  assert.deepEqual(missing,[]);
  console.log('OK:',nodes.size,'nodes,',frames.filter(f=>reached.has(f.id)).length,'frames reachable,',interactions,'interactions. All exported names match.');
}finally{
  if(fs.existsSync(out))fs.unlinkSync(out);
  fs.rmdirSync(tmp);
}


