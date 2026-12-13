import {chromium, firefox, webkit} from 'playwright';
import {strict as assert} from 'node:assert';
import {readFileSync} from 'node:fs';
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
  assert.equal(await slides.nth(1).getAttribute('data-slide-number'),'02');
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

async function workbook(page,js){
  await page.goto(pathToFileURL('spec/examples/estuary-sheets.html').href);
  if(!js){
    assert.equal(await page.locator('table:visible').count(),2);
    assert.equal(await page.locator('table').nth(1).locator('tbody tr').nth(1).locator('td').nth(1).innerText(),'22');
    return;
  }
  const cell=k=>page.locator('[data-cell="'+k+'"]');
  const pos=page.getByLabel('Go to cell or name');
  assert.equal(await cell('D5').innerText(),'12');
  await page.getByText('Summary',{exact:true}).click();
  await cell('B2').click();
  assert.equal(await page.getByLabel('Saved input').inputValue(),'=MAX(Salinity)-MIN(Salinity)');
  await page.keyboard.press('ArrowDown');
  assert.equal(await pos.inputValue(),'B3');
  const calc=page.locator('#odoc-calc');
  await calc.fill('=SUM(Salinity)+2*Survey!D5');
  await calc.press('Enter');
  assert.equal(await page.locator('output').innerText(),'= 68');
  for(const expr of ['=UNKNOWN(A1)','=SUM(1/0,7)','=SUM(B2:B10001)','=SUM(B2:IW4)']){
    await calc.fill(expr);await calc.press('Enter');
    assert.equal(await page.locator('output').innerText(),'Unsupported preview');
  }
  await page.getByLabel('Named ranges').selectOption('Salinity');
  assert.equal(await pos.inputValue(),'B2');
  assert.equal(await cell('B2').innerText(),'26');
  if(page.context().browser().browserType()===chromium){
    const saved=page.waitForEvent('download');
    await page.getByText('Export CSV').click();
    const csv=await saved;
    assert.equal(csv.suggestedFilename(),'Survey.csv');
    assert.match(readFileSync(await csv.path(),'utf8'),/"South breakwater, channel side"/);
  }
  // Stress the exact same runtime with 30,000 input cells.
  const source=readFileSync('spec/examples/estuary-sheets.html','utf8');
  const test=source.replace(/(<script type="application[/]json" class="odoc-sheet-data">)([^<]*)/,(_,open,json)=>{
    const t=JSON.parse(json);
    for(let i=6;i<=10000;i++){
      t.cells['A'+i]='Station '+i;t.cells['B'+i]=String(i);t.cells['C'+i]=String(i*2);
    }
    t.cells.IV10000='Far right';
    t.cells.F1="'003";t.results.F1='003';t.cells.F2='-50%';t.numbers.F2='-0.5';
    t.cells.G1='two\nlines';
    return open+JSON.stringify(t);
  });
  await page.setContent(test.replace(/(<script type="application[/]json" class="odoc-sheet-data">)([^<]*)<[/]script>\s*<table><caption>Summary/,(_,open,json)=>{
    const t=JSON.parse(json);
    t.cells={A1:'Station 1',A2:'Station 2'};t.results={};t.numbers={};
    return open+JSON.stringify(t)+'</script><table><caption>Summary';
  }));
  await page.getByText('Summary',{exact:true}).click();
  await calc.fill('=COUNT(A1:A2)');await calc.press('Enter');
  assert.equal(await page.locator('output').innerText(),'= 0');
  await page.getByText('Survey',{exact:true}).click();
  await cell('G1').click();
  assert.equal(await page.getByLabel('Saved input').inputValue(),'two\nlines');
  await calc.fill('=SUM(F1:F2)');await calc.press('Enter');
  assert.equal(await page.locator('output').innerText(),'= -0.5');
  await pos.fill('IV10000');await pos.press('Enter');
  assert.equal(await cell('IV10000').innerText(),'Far right');
  await page.keyboard.press('Home');
  assert.equal(await cell('A10000').innerText(),'Station 10000');
  await page.keyboard.press('Control+Home');
  assert.equal(await pos.inputValue(),'A1');
  assert(await page.locator('[role="rowheader"]').count()<=30);
  assert(await page.locator('[role="gridcell"]').count()<350);
  await page.setViewportSize({width:360,height:690});
  assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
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
      await workbook(page,javaScriptEnabled);
      assert.deepEqual(errors,[]);
      await page.close();
      console.log(engine.name(),{javaScriptEnabled},'passed');
    }
  }finally{await browser.close()}
}
