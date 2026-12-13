import {chromium} from 'playwright';
import {strict as assert} from 'node:assert';
import {readFileSync as read} from 'node:fs';
import {preview} from 'vite';

// Exercise the shipped Svelte frontend. Native IO and conflicts are tested
// separately against real files by both_formats_roundtrip_and_conflict.
const server=await preview({root:'desktop',preview:{host:'127.0.0.1',port:4173}});
const browser=await chromium.launch();
try{
  for(const kind of ['web','doc']){
    const page=await browser.newPage({viewport:{width:1220,height:840}});
    page.setDefaultTimeout(4000);
    const encoded=['Caf&eacute; &mdash; 21 &','copy;'];
    const spacer='<div style="height:1700px"></div>';
    const html=read('spec/fixtures/'+kind+'-minimal.html','utf8').replace('</main>',
      spacer+'<p data-odoc="b12345">'+encoded.join('<!--note-->')+'</p></main>');
    const [,id,text]=html.match(/<p data-odoc="(\w+)">([^<]+)<\/p>/);
    await page.addInitScript(doc=>{
      let conflict=true;
      window.__TAURI_INTERNALS__={async invoke(command,args){
        if(command==='open_document')return structuredClone(doc);
        const block=doc.blocks[1];
        if(command!=='save_document'||args.id!==block.id)throw Error(command);
        if(conflict){conflict=false;throw Error('Document changed')}
        const escaped=args.text.replaceAll('&','&amp;');
        doc.html=doc.html.replace(block.encoded.join('<!--note-->'),escaped)
          .replace('</head>','<script data-selection="'+args.id+'">'+doc.focus+'</script></head>');
        block.encoded=[escaped];
        return structuredClone(doc);
      }};
    },{name:kind+'.html',kind,html,focus:read('crates/opendocs-core/src/focus.js','utf8'),
      blocks:[{id,tag:'p',encoded:[text]},{id:'b12345',tag:'p',encoded}]});
    await page.goto(server.resolvedUrls.local[0]);
    await page.keyboard.press('Control+o');
    const edit=page.locator('textarea');
    await edit.waitFor();
    assert.equal(await edit.inputValue(),text);
    assert.equal(await page.locator('iframe').getAttribute('sandbox'),'allow-scripts');
    const block=page.frameLocator('iframe').locator('[data-odoc="'+id+'"]');
    assert.equal(await block.innerText(),text);
    await page.locator('nav button').nth(1).click();
    assert.equal(await edit.inputValue(),'Café — 21 &copy;');
    await edit.fill('Draft');
    assert(await page.locator('nav button').first().isDisabled());
    await page.getByText('Discard edit').click();
    assert.equal(await edit.inputValue(),'Café — 21 &copy;');
    await edit.fill('Café — 22 &copy;');
    await page.keyboard.press('Control+s');
    await page.getByText(/Document changed/).waitFor();
    assert.equal(await edit.inputValue(),'Café — 22 &copy;');
    assert.equal(await block.innerText(),text);
    await page.keyboard.press('Meta+s');
    await page.getByText('Saved · '+kind).waitFor();
    await page.frameLocator('iframe').getByText('Café — 22 &copy;').waitFor();
    assert.equal(await block.innerText(),text);
    const saved=page.frameLocator('iframe').locator('[data-odoc="b12345"]');
    await saved.evaluate(el=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
    assert(await saved.evaluate(el=>el.getBoundingClientRect().top<innerHeight && scrollY>0));
    await page.close();
  }
  console.log('Desktop web and doc keyboard, conflict, discard and preview passed');
}finally{
  await browser.close();
  server.httpServer.close();
}
