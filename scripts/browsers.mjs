import {chromium, firefox, webkit} from 'playwright';
import {readFileSync as read, readdirSync} from 'node:fs';
import {strict as assert} from 'node:assert';
import {pathToFileURL} from 'node:url';

const font = read('node_modules/@fontsource-variable/source-sans-3/files/source-sans-3-latin-wght-normal.woff2').toString('base64');
const fixtures = readdirSync('spec/fixtures').filter(f=>f.endsWith('.html'));
assert(fixtures.length >= 3);
const sample = read('spec/fixtures/doc-minimal.html','utf8');
const long = sample.replace(/<main[^>]*>[\s\S]*?<\/main>/, '<main id="odoc-content">'+
  Array.from({length:60},(_,i)=>'<p data-odoc="'+i.toString(36).padStart(6,'0')+'">Paragraph '+i+'. A stable page boundary matters when two people read a report on different machines. Each person should see the same decisions on this page.</p>').join('\n')+'</main>');

// Record actual line starts in text-node coordinates. Keep inline changes
// distinct without depending on absolute page offsets or subpixel placement.
function measure(){
  const main=document.querySelector('#odoc-content');
  const pages=[...main.querySelectorAll('.odoc-page')];
  const rows=[...main.querySelectorAll('[data-odoc]')].map(el=>{
    const rect=el.getBoundingClientRect();
    if(!rect.width || !rect.height || getComputedStyle(el).visibility!=='visible') throw Error(el.outerHTML.slice(0,100));
    if(el.tagName==='IMG' && !el.naturalWidth) throw Error('missing image');
    const it=document.createTreeWalker(el,NodeFilter.SHOW_TEXT);
    const range=document.createRange();
    const starts=[];
    let top,offset=0;
    for(let n=it.nextNode();n;n=it.nextNode()){
      if(n.parentElement.closest('[data-odoc]')!==el) continue;
      for(let i=0;i<n.length;i++){
        if(/\s/.test(n.data[i])) continue;
        range.setStart(n,i);range.setEnd(n,i+1);
        // WebKit includes the preceding zero-width newline in the range.
        const rect=[...range.getClientRects()].at(-1);
        if(top===undefined || Math.abs(rect.top-top)>10){starts.push(offset+i);top=rect.top;}
      }
      offset+=n.length;
    }
    return [el.dataset.odoc,pages.indexOf(el.closest('.odoc-page')),starts,el.textContent.trim()];
  });
  return {rows,count:pages.length};
}

const reference = {};
for (const browserType of [chromium,firefox,webkit]){
  const engine=browserType.name();
  const browser=await browserType.launch(process.env.LOCAL_WEBKIT && engine==='webkit'?{executablePath:browserType.executablePath()}:{});
  try {
    for (const name of [...fixtures,'multipage']){
      const path='spec/fixtures/'+name;
      const src=name==='multipage'?long:read(path,'utf8');
      const paged=src.includes('id="odoc-runtime"');
      const snapshots={};
      for (const mode of ['original','stripped','reader']){
        const page=await browser.newPage({viewport:{width:1100,height:1000}});
        const errors=[];
        page.on('pageerror',e=>errors.push(e.message));
        if(mode==='stripped'){
          await page.setContent(src.replace(/<script\b[\s\S]*?<\/script>/gi,''));
        }else if(mode==='reader'){
          const style='<style>@font-face{font-family:"Source Sans 3";src:url(data:font/woff2;base64,'+font+') format("woff2");font-weight:200 900}</style>';
          await page.setContent(src.replace('</head>',style+'</head>'));
          assert(await page.evaluate(async()=> (await document.fonts.load('16px "Source Sans 3"')).length>0));
        }else if(name==='multipage') await page.setContent(src);
        else await page.goto(pathToFileURL(path).href);
        if(paged && mode!=='stripped') await page.waitForSelector('[data-paginated="true"]',{timeout:5000});
        await page.evaluate(()=>document.fonts.ready);
        snapshots[mode]=await page.evaluate(measure);
        assert.deepEqual(errors,[]);
        assert(snapshots[mode].rows.length>0);
        if(paged && mode!=='stripped')assert(snapshots[mode].count>=(name==='multipage'?2:1));
        else assert.equal(snapshots[mode].count,0);
        await page.close();
      }
      const content=mode=>snapshots[mode].rows.map(([id,,,text])=>[id,text]);
      assert.deepEqual(content('original'),content('stripped'));
      assert.deepEqual(content('original'),content('reader'));
      console.log(engine,name,content('reader').length,'blocks',snapshots.reader.count,'pages');
      if(engine==='chromium') reference[name]=snapshots.reader;
      if(engine==='webkit') assert.deepEqual(snapshots.reader,reference[name],name+' reader line or page breaks');
    }
    const small=await browser.newPage();
    await small.setContent(sample.replaceAll('25mm','5mm'));
    await small.waitForSelector('[data-paginated=true]');
    assert.equal(await small.locator('.odoc-page header').isVisible(),false);
    await small.setContent(sample.replace(/<p data-odoc=.*?<\/p>/,''));
    await small.waitForSelector('[data-paginated=true]');
    assert.equal(await small.locator('.odoc-page').count(),1);
    await small.close();
    const crash=await browser.newPage();
    await crash.setContent(sample.replace('<head>','<head><script>const create=document.createElement.bind(document);document.createElement=t=>{if(t==="footer")throw Error("layout");return create(t)}</script>'));
    await crash.waitForSelector('[data-paginated="restored"] p',{timeout:5000});
    assert.equal(await crash.locator('.odoc-page').count(),0);
    assert.equal(await crash.locator('main p').count(),1);
  }finally{await browser.close()}
}
