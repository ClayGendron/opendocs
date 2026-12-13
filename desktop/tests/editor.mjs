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
  for(const kind of ['slide','sheet']){
    const page=await browser.newPage({viewport:{width:1120,height:760}});
    const errors=[];
    page.on('pageerror',err=>errors.push(err.message));
    page.setDefaultTimeout(4000);
    const html=read('spec/examples/estuary-'+kind+'s.html','utf8');
    await page.addInitScript(({kind,html})=>{
      let doc;
      window.calls=[];
      window.__TAURI_INTERNALS__={async invoke(command,args){
        window.calls.push([command,args]);
        if(command==='create_document'){
          const root=new DOMParser().parseFromString(html,'text/html');
          const blocks=kind==='slide'?[...root.querySelectorAll('[data-odoc]')].map(b=>({
            tag:b.localName,id:b.dataset.odoc,slide:b.closest('section').dataset.odoc,
            token:b.className,encoded:[b.localName==='section'?'':b.alt||b.textContent]
          })):[];
          const tabs=[...root.querySelectorAll('.odoc-sheet-data')].map(n=>JSON.parse(n.textContent));
          doc={name:args.title+'.html',kind,html,blocks,tabs};
        }else if(command==='select_block'){
          doc.selected=args.id;
        }else if(command==='edit_sheet'){
          const edit=args.edit;
          if(edit.op==='set'){
            if(edit.range!=='Summary!B2'||edit.values[0][0]!=='=2+3')throw Error('wrong cell');
            doc.tabs[1].cells.B2='=2+3';doc.tabs[1].results.B2='5';
          }else if(edit.op==='add'){
            doc.tabs.push({id:'aaaaaa',name:edit.name,cells:{},names:{},results:{}});
            doc.selected='aaaaaa';
          }else throw Error('unexpected edit');
        }else if(command==='export_file'){
          return true;
        }else if(command==='edit_blocks'){
          const slides=doc.blocks.filter(b=>b.tag==='section');
          const edit=args.edit;
          if(edit.op!=='move'||edit.before!==slides[0].id||edit.id!==slides[1].id||edit.after)throw Error('wrong move');
          doc.blocks=[...doc.blocks.filter(b=>b.slide===edit.id),...doc.blocks.filter(b=>b.slide!==edit.id)];
          doc.selected=edit.id;
        }else throw Error(command);
        return structuredClone(doc);
      }};
    },{kind,html});
    await page.goto(server.resolvedUrls.local[0]);
    await page.getByText(kind==='slide'?'New slides':'New workbook').click();
    await page.locator('dialog input').fill('Sample');
    await page.getByRole('button',{name:'Continue'}).click();
    await page.getByText('Saved · '+kind).waitFor();
    if(kind==='slide'){
      const notes=page.locator('nav button').filter({hasText:'aside'}).first();
      await notes.click();
      assert.match(await page.locator('#edit').inputValue(),/Start with/);
      await page.locator('nav button').filter({hasText:'Three stations at high tide'}).click();
      await page.locator('nav button').filter({hasText:'img'}).click();
      await page.getByText('Replace image').waitFor();
      await page.getByLabel('Move slide up').click();
      assert.equal(await page.evaluate(()=>calls.at(-1)[1].edit.op),'move');
      assert.match(await page.locator('nav button').first().innerText(),/Three stations at high tide/);
      await page.getByText('Slide PNG').click();
      await page.getByText(/PNG exported/).waitFor();
      await page.getByText('Expand').click();
      const frame=page.frameLocator('iframe');
      await frame.getByText('Present',{exact:true}).click();
      assert.equal(await frame.locator('section:visible').count(),1);
      await page.getByText('Back to editor').click();
    }else{
      await page.getByText('Summary',{exact:true}).click();
      await page.locator('[data-cell="B2"]').dblclick();
      const input=page.getByLabel('Cell input');
      assert.match(await input.inputValue(),/^=MAX/);
      await input.fill('=2+3');
      await page.locator('[data-cell="A1"]').click();
      assert.equal(await page.getByLabel('Go to cell or name').inputValue(),'B2');
      await page.getByText('Discard edit').click();
      assert.match(await input.inputValue(),/^=MAX/);
      await input.fill('=2+3');await input.press('Enter');
      await page.locator('[data-cell="B2"]').filter({hasText:/^5$/}).waitFor();
      await page.getByText('+ Tab').click();
      await page.locator('dialog input').fill('June');
      await page.getByRole('button',{name:'Continue'}).click();
      await page.getByRole('grid',{name:'June'}).waitFor();
      await page.getByText('Export CSV').click();
      await page.getByText(/CSV exported/).waitFor();
      assert.equal(await page.evaluate(()=>calls.at(-1)[1].target),'June');
    }
    assert.deepEqual(errors,[]);
    await page.close();
    console.log(kind,'desktop controls passed');
  }
  console.log('Desktop web and doc keyboard, conflict, discard and preview passed');
}finally{
  await browser.close();
  server.httpServer.close();
}
