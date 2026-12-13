import {chromium, firefox, webkit} from 'playwright';
import {strict as assert} from 'node:assert';
import {pathToFileURL} from 'node:url';

async function deck(page,js){
  await page.goto(pathToFileURL('spec/examples/estuary-slides.html').href);
  const slides=page.locator('section'),fragment=page.locator('.odoc-fragment').first();
  assert.equal(await slides.count(),3);
  for(const width of [390,1152]){
    await page.setViewportSize({width,height:800});
    assert(await slides.evaluateAll(items=>items.every(s=>s.offsetWidth>0 &&
      s.scrollHeight<=s.clientHeight+2 && s.scrollWidth<=s.clientWidth+2 &&
      Math.abs(s.clientWidth*9/16-s.offsetHeight)<2)));
    assert(await page.locator('img').evaluate(el=>el.complete && el.naturalWidth>0 && Math.abs(el.width*218/840-el.height)<2));
  }
  assert(await fragment.isVisible());
  const note=page.locator('aside').first();
  assert(!await note.isVisible());
  if(!js)return;
  await page.getByText('Notes',{exact:true}).click();
  assert(await note.isVisible());
  await page.getByText('Present',{exact:true}).click();
  assert(!await note.isVisible());
  assert.equal(await page.locator('section:visible').count(),1);
  await page.keyboard.press('ArrowRight');
  assert(await slides.nth(1).isVisible());
  await page.keyboard.press('PageDown');
  assert(!await fragment.isVisible());
  await page.keyboard.press('ArrowRight');
  assert(await fragment.isVisible());
  assert(!await page.locator('.odoc-fragment').last().isVisible());
  await page.keyboard.press('ArrowLeft');
  assert(!await fragment.isVisible());
  await page.emulateMedia({media:'print'});
  assert.equal(await page.locator('section:visible').count(),3);
  assert(await fragment.isVisible());
  assert(!await note.isVisible());
  await page.emulateMedia({media:'screen'});
  await page.keyboard.press('Escape');
  assert(await note.isVisible());
}

for(const engine of [chromium,firefox,webkit]){
  const browser=await engine.launch(process.env.LOCAL_WEBKIT && engine===webkit?{executablePath:engine.executablePath()}:{});
  try{
    for(const javaScriptEnabled of [true,false]){
      const page=await browser.newPage({javaScriptEnabled});
      page.setDefaultTimeout(4000);
      const errors=[];
      page.on('pageerror',err=>errors.push(err.message));
      await deck(page,javaScriptEnabled);
      assert.deepEqual(errors,[]);
      await page.close();
      console.log(engine.name(),{javaScriptEnabled},'passed');
    }
  }finally{await browser.close()}
}
