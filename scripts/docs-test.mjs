import {chromium} from 'playwright';
import {strict as assert} from 'node:assert';
import {readFileSync as read,readdirSync} from 'node:fs';
import {pathToFileURL,fileURLToPath} from 'node:url';

const browser=await chromium.launch();
const errors=[];
const root=pathToFileURL('docs/dist/');
try{
  const page=await browser.newPage();
  page.setDefaultTimeout(4000);
  page.on('pageerror',e=>errors.push(e.message));
  page.on('requestfailed',req=>errors.push(req.url()));
  const files=readdirSync('docs/pages').map(f=>f.replace(/\.md$/,'.html'));
  assert(files.length>=13);
  for(const file of files){
    await page.goto(new URL(file,root).href);
    assert.equal(await page.locator('nav a').count(),files.length);
    assert.equal(await page.locator('nav a[aria-current]').getAttribute('href'),file);
    const urls=await page.locator('a').evaluateAll(links=>links.map(a=>a.href));
    for(const link of urls){
      const url=new URL(link);
      if(url.protocol==='https:')continue;
      assert(link.startsWith(root.href),link);
      const target=read(fileURLToPath(url),'utf8');
      if(url.hash)assert(target.includes(`id="${url.hash.slice(1)}"`),file+' → '+link);
    }
    for(const width of [1350,880,390,320]){
      await page.setViewportSize({width,height:820});
      const overflow=await page.evaluate(async()=>{
        await document.fonts.ready;
        return document.documentElement.scrollWidth-window.innerWidth;
      });
      assert.equal(overflow,0,`${file} at ${width}px`);
    }
  }
  await page.goto(new URL('index.html',root).href);
  await page.locator('#menu').click();
  assert(await page.locator('nav').isVisible());
  await page.keyboard.press('Escape');
  assert(!await page.locator('nav').isVisible());
  await page.locator('#change').click();
  assert.deepEqual(await page.locator('.art mark').allTextContents(),['22','22']);
  const download=page.waitForEvent('download');
  await page.locator('figcaption a').click();
  const saved=await download;
  assert.equal(saved.suggestedFilename(),'revised.html');
  assert.equal(read(await saved.path(),'utf8'),read('docs/report.html','utf8').replace('21 nesting','22 nesting'));
  await page.locator('#change').click();
  assert.equal(await page.locator('figcaption a').getAttribute('href'),'report.html');
  await page.locator('#theme').click();
  assert.equal(await page.locator('html').getAttribute('data-theme'),'dark');
  await page.keyboard.press('Control+k');
  await page.locator('#query').fill('MCP for agents');
  await page.keyboard.press('Enter');
  await page.waitForURL('**/mcp.html');
  await page.locator('.copy').first().click();
  await page.locator('#message:not(:empty)').waitFor();
  assert.match(await page.locator('#message').innerText(),/Copied|selected/);
  await page.goto(new URL('report.html',root).href);
  await page.locator('.odoc-page').waitFor();
  assert.match(await page.locator('[data-odoc="n7nah1"]').innerText(),/21 nesting/);
  assert.deepEqual(errors,[]);
  console.log(files.length,'offline pages, links, layouts, search, download and copy passed');
}finally{await browser.close()}
