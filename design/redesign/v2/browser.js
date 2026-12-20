// Use an existing Chromium installation. No browser or package downloads at build time.
const {chromium} = require('playwright');
const path = require('node:path');
const fs = require('node:fs');
const {pathToFileURL} = require('node:url');
const url = pathToFileURL(path.join(__dirname,'prototype/index.html')).href;
async function launch(){
  const executablePath = process.env.CHROME_PATH;
  return chromium.launch(executablePath ? {executablePath} :
    fs.existsSync(chromium.executablePath()) ? {} : {channel:'chrome'});
}
module.exports={launch,url};
