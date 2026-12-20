// Render a contact sheet from the actual PNGs exported by FigCraft.
const {launch}=require('./browser');
const fs=require('node:fs'), path=require('node:path'), os=require('node:os');
const order=["01","17","02","03","04","18","14","19","20","21","05","11","12","16","06","13","15","22","07","08","09","10"];
const dir=path.join(__dirname,'exports');
async function run(){
 const browser=await launch();
 try{
  const p=await browser.newPage();
  const files=fs.readdirSync(path.join(dir,'screens')).filter(f=>f.endsWith('.png'));
  if(files.length!==67)throw Error('Unexpected number of screens');
  async function render(list,file,cols,width,sub='screens'){
   await p.setViewportSize({width:cols*(width+16)+16,height:100});
   const items=list.map(f=>{
    const png=fs.readFileSync(path.join(dir,sub,f));
    if(sub==='screens'&&(png.readUInt32BE(16)!==780||png.readUInt32BE(20)!==1688))throw Error(f);
    return '<div><b>'+f.slice(0,-4)+'</b><img src="data:image/png;base64,'+png.toString('base64')+'"></div>';
   });
   await p.setContent(`<style>body{font:15px Segoe UI,sans-serif;display:grid;grid-template-columns:repeat(${cols},1fr);margin:16px;gap:16px;background:#dce3ee;color:#152751}img{display:block;width:${width}px;border-radius:12px;margin-top:8px}</style>${items.join('')}`);
   await p.screenshot({path:file,fullPage:true});
  }
  let n=0;
  for(const prefix of ['','Gelap ','Varian ']){
   const list=prefix==='Varian '?files.filter(f=>f.startsWith(prefix)).sort((a,b)=>a.localeCompare(b,'id',{numeric:true})):order.map(id=>files.find(f=>f.startsWith(prefix+id+' ')));
   if(!prefix)await render(list,path.join(dir,'preview.png'),6,290);
   if(process.argv.includes('--inspect'))for(let i=0;i<list.length;i+=10)await render(list.slice(i,i+10),path.join(os.tmpdir(),'kd-screen-'+(n++)+'.png'),Math.min(5,list.length-i),265);
  }
  if(process.argv.includes('--inspect'))await render(fs.readdirSync(path.join(dir,'design-system')),path.join(os.tmpdir(),'kd-boards.png'),2,640,'design-system');
 }finally{await browser.close()}
}
run().catch(e=>{console.error(e);process.exitCode=1});

