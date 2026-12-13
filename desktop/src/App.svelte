<script>
  import {invoke} from '@tauri-apps/api/core';
  import mark from '../mark.svg';
  import '../../runtime/sheet.js';
  import '../../runtime/sheet.css';
  let doc=$state(null), id=$state(''), draft=$state(''), pending=$state(false), error=$state(''), notice=$state('');
  let mode=$state(''), name=$state(''), ratio=$state('16:9'), range=$state(''), grid;
  let tab=$state(''), cell=$state('A1'), original=$state(''), expand=$state(false);
  let sheet=$derived(doc?.kind==='sheet'), deck=$derived(doc?.kind==='slide');
  let selected=$derived(doc?.blocks.find(b=>b.id===id));
  let dirty=$derived(sheet ? draft!==original : Boolean(selected && selected.text!==draft));
  let busy=$derived(pending||dirty);
  let slides=$derived(doc?.blocks.filter(b=>b.tag==='section')??[]);
  let slide=$derived(selected?.slide);
  let index=$derived(slides.findIndex(b=>b.id===slide));
  let siblings=$derived(doc?.blocks.filter(b=>b.slide===slide&&b.tag!=='section')??[]);
  let where=$derived(siblings.findIndex(b=>b.id===id));
  let names=$derived(doc?.tabs?.flatMap(t=>Object.keys(t.names))??[]);
  const titles={
    slide:'New presentation',sheet:'New workbook',web:'New web page',doc:'New paged document',
    section:'Add slide',p:'Add paragraph',aside:'Add speaker notes',image:'Add image',replace:'Replace image',
    remove:'Remove selected block?',delete:'Remove slide and all its contents?',add:'Add tab',rename:'Rename tab',
    drop:'Delete this tab and its data?',define:'Name a range',undefine:'Remove a defined name',paste:'Paste a range'
  };
  function decode(view){
    const field=document.createElement('textarea');
    for(const block of view.blocks){
      block.text=block.encoded.map(part=>{
        if(!part.includes('&'))return part;
        field.innerHTML=part.replaceAll('<','&lt;');
        return field.value;
      }).join('');
    }
    return view;
  }
  function load(result,reset=false){
    doc=decode(result);error='';notice='';mode='';original='';draft='';
    if(sheet){
      if(reset){cell='A1';tab=doc.tabs[0].name}
      if(!doc.tabs.some(t=>t.name===tab))tab=doc.tabs[0].name;
      return;
    }
    const chosen=doc.blocks.find(b=>b.id===result.selected)??doc.blocks[0];
    const b=chosen?.tag==='section'?doc.blocks.find(b=>b.slide===chosen.id&&b.tag==='h1'):chosen;
    id=b?.id??'';draft=b?.text??'';
  }
  async function perform(command,args,reset=false){
    if(pending)return;
    pending=true;error='';notice='';
    try{
      const result=await invoke(command,args);
      if(result)load(result,reset);
      else mode='';
      return result;
    }catch(e){error=String(e)}
    finally{pending=false}
  }
  function select(block){
    if(busy)return;
    error='';notice='';
    if(deck&&slide!==block.slide){perform('select_block',{id:block.id});return}
    id=block.id;draft=block.text;
  }
  function open(){if(!busy)perform('open_document',{},true)}
  function edit(edit){return perform('edit_blocks',{edit})}
  function sheetEdit(edit){return perform('edit_sheet',{edit})}
  function save(){
    if(!dirty||pending)return;
    if(sheet)sheetEdit({op:'set',range:tab+'!'+cell,values:[[draft]]});
    else perform('save_document',{id,text:draft});
  }
  function discard(){
    draft=sheet?original:selected.text;error='';
    if(sheet)grid.reset();
  }
  async function exportFile(kind,target){
    if(busy)return;
    pending=true;error='';notice='';
    try{if(await invoke('export_file',{kind,target}))notice=kind.toUpperCase()+' exported · Open the file to check it'}
    catch(e){error=String(e)}
    finally{pending=false}
  }
  function workbook(node,view){
    function mount(v){
      grid=window.odocGrid(node,v.tabs,v.name,{
        tab,cell,
        busy:()=>busy,
        select:(t,c,raw)=>{tab=t;cell=c;original=draft=raw;error='';notice=''},
        input:v=>draft=v,save,export:t=>exportFile('csv',t)
      });
    }
    mount(view);
    return {update(next){if(next!==view){view=next;grid.destroy();mount(next)}},destroy(){grid.destroy()}};
  }
  function show(node){node.showModal()}
  function dialog(action){
    mode=action;name=action==='rename'?tab:action==='replace'?selected.text:action==='undefine'?names[0]:'';
    range=cell;error='';
  }
  function move(list,i,dir){
    const block=list[i],anchor=list[i+dir];
    if(block&&anchor)edit({op:'move',id:block.id,[dir<0?'before':'after']:anchor.id});
  }
  async function submit(event){
    event.preventDefault();
    if(pending)return;
    const action=mode;
    if(['slide','sheet','web','doc'].includes(action)){
      await perform('create_document',{kind:action,title:name,ratio},true);
    }else if(['add','rename','drop','define','undefine','paste'].includes(action)){
      const args={op:action};
      if(action==='drop'||action==='rename')args.tab=tab;
      if(action!=='drop'&&action!=='paste')args.name=name;
      if(action==='define'||action==='paste')args.range=tab+'!'+range;
      if(action==='paste'){
        args.op='set';args.values=name.replace(/\r?\n$/,'').split(/\r?\n/).map(row=>row.split('\t'));
      }
      const result=await sheetEdit(args);
      if(result&&['add','rename','drop'].includes(action)){
        const current=result.tabs.find(t=>t.id===result.selected);
        tab=current?.name??result.tabs[0].name;cell='A1';
        doc={...doc};
      }
    }else if(action==='delete'||action==='remove'){
      await edit({op:'remove',id:action==='delete'?slide:id});
    }else if(action==='replace'||action==='image'){
      await perform('choose_image',{id,alt:name,replace:action==='replace'});
    }else{
      await edit({op:'insert',tag:action,text:name,after:action==='section'?slide:action==='aside'?siblings.at(-1).id:id});
    }
  }
  function key(e){
    if(e.key==='Escape'&&!pending){mode='';expand=false}
    if(mode||(!e.metaKey&&!e.ctrlKey))return;
    if(e.key==='s'){e.preventDefault();save()}
    if(e.key==='o'){e.preventDefault();open()}
  }
</script>
<svelte:window onkeydown={key}/>
<header><img src={mark} alt=""/>opendocs
  <button onclick={open} disabled={busy}>Open file</button>
  <select aria-label="Create a file" disabled={busy} onchange={e=>{dialog(e.currentTarget.value);e.currentTarget.value=''}}>
    <option value="">New…</option><option value="slide">Slides</option><option value="sheet">Sheet</option>
    <option value="doc">Paged document</option><option value="web">Web page</option>
  </select>
  <strong>{doc?.name??''}</strong>
  {#if dirty}<button onclick={discard} disabled={pending}>Discard edit</button>{/if}
  <button class="primary" onclick={save} disabled={pending||!dirty}>Save</button>
</header>
{#if doc}
{#if sheet}
  <div class="book">
    <div class="tools">
      <button disabled={busy} onclick={()=>dialog('add')}>+ Tab</button>
      <button disabled={busy} onclick={()=>dialog('rename')}>Rename</button>
      <button disabled={busy||doc.tabs.length===1} onclick={()=>dialog('drop')}>Delete tab</button>
      <button disabled={busy} onclick={()=>dialog('define')}>Name range</button>
      <button disabled={busy||!names.length} onclick={()=>dialog('undefine')}>Remove name</button>
      <button disabled={busy} onclick={()=>dialog('paste')}>Paste range</button>
    </div>
    <div id="odoc-content" inert={pending} use:workbook={doc}></div>
  </div>
{:else}
<main class:expand>
  <aside class:deck>
    {#if deck}
      <div class="tools">
        <button disabled={busy} onclick={()=>dialog('section')}>+ Slide</button>
        <button aria-label="Move slide up" disabled={busy||index<1} onclick={()=>move(slides,index,-1)}>↑</button>
        <button aria-label="Move slide down" disabled={busy||index===slides.length-1} onclick={()=>move(slides,index,1)}>↓</button>
        <button disabled={busy||slides.length<2} onclick={()=>dialog('delete')}>Delete</button>
      </div>
    {:else}
    <h2>Text blocks <span>{doc.blocks.length}</span></h2>
    {/if}
    <nav aria-label="Editable text blocks">
      {#each doc.blocks as b (b.id)}
        {#if b.tag!=='section' && (!deck || b.tag==='h1'|| b.slide===slide)}
          <button class:active={b.id===id} class:heading={deck&&b.tag==='h1'} aria-pressed={b.id===id} disabled={busy} onclick={()=>select(b)}>
            <code>{deck&&b.tag==='h1'?String(slides.findIndex(s=>s.id===b.slide)+1).padStart(2,'0'):b.tag}</code>{b.text||'Empty block'}
          </button>
        {/if}
      {/each}
    </nav>
    {#if selected}
      {#if deck}
        <div class="tools">
          <button disabled={busy} onclick={()=>dialog('p')}>+ Text</button>
          <button disabled={busy} onclick={()=>dialog('image')}>+ Image</button>
          <button disabled={busy||siblings.some(b=>b.tag==='aside')} onclick={()=>dialog('aside')}>+ Notes</button>
          <select aria-label="Slide theme" disabled={busy} value={slides[index]?.token||'odoc-slide'} onchange={e=>edit({op:'restyle',id:slide,token:e.currentTarget.value})}>
            <option value="odoc-slide">Light slide</option><option value="odoc-cover">Dark slide</option>
          </select>
          {#if selected.tag!=='h1'&&selected.tag!=='aside'}
            <select aria-label="Block style" disabled={busy} value={selected.token||'odoc-slide'} onchange={e=>edit({op:'restyle',id,token:e.currentTarget.value})}>
              <option value="odoc-slide">Normal</option><option value="odoc-fragment">Reveal</option><option value="odoc-lead">Lead</option><option value="odoc-callout">Callout</option>
            </select>
          {/if}
        </div>
      {/if}
      {#if selected.tag==='img'}
        <p>{selected.text}</p><button class="primary" disabled={busy} onclick={()=>dialog('replace')}>Replace image</button>
      {:else}
        <label for="edit">{selected.tag==='aside'?'Speaker notes':'Edit text'} <code>{id}</code></label>
        <textarea id="edit" disabled={pending} bind:value={draft}></textarea>
        {#if selected.formatted}<small>Saving replaces inline formatting with plain text.</small>{/if}
      {/if}
      {#if deck}
        {#if selected.tag!=='h1'}
        <div class="tools">
          <button disabled={busy||where<2} onclick={()=>move(siblings,where,-1)}>↑ Earlier</button>
          <button disabled={busy||where===siblings.length-1} onclick={()=>move(siblings,where,1)}>↓ Later</button>
          <button disabled={busy} onclick={()=>dialog('remove')}>Remove</button>
        </div>
        {/if}
        <div class="tools exports">
          <button disabled={busy} onclick={()=>exportFile('png',slide)}>Slide PNG</button>
          <button disabled={busy} onclick={()=>exportFile('pdf','')}>Deck PDF</button>
          <button disabled={busy} onclick={()=>expand=true}>Expand</button>
        </div>
      {/if}
    {:else}<p>This file has no editable text blocks.</p>{/if}
  </aside>
  <iframe sandbox="allow-scripts" title="Saved document" srcdoc={doc.html}></iframe>
  {#if expand}<button class="back primary" onclick={()=>expand=false}>Back to editor</button>{/if}
</main>
{/if}
{:else}
<section>
  <img src={mark} alt=""/><h1>Open a document</h1>
  <p>Choose an opendocs HTML file to read and edit on this computer.</p>
  <button class="primary" disabled={pending} onclick={open}>Choose HTML file</button>
  <div class="tools welcome">
    <button disabled={pending} onclick={()=>dialog('slide')}>New slides</button>
    <button disabled={pending} onclick={()=>dialog('sheet')}>New workbook</button>
  </div>
</section>
{/if}
<footer class:problem={error} role="status">{error || (pending?'Working…':dirty?(sheet?'Unsaved cell · Enter to save':'Unsaved text · Preview shows the saved file'):notice||(doc?.earlier?'Older reader · Check calculations and numbering before sharing':doc?'Saved · '+doc.kind:'Ready'))}<span>Ctrl / ⌘ + O &nbsp; Open　 Ctrl / ⌘ + S &nbsp; Save</span></footer>
{#if mode}
  <dialog use:show aria-label={titles[mode]} oncancel={e=>{e.preventDefault();if(!pending)mode=''}}>
    <form onsubmit={submit}>
      <h2>{titles[mode]}</h2>
      {#if mode==='slide'}
        <label>Aspect ratio<select bind:value={ratio}><option>16:9</option><option>4:3</option></select></label>
      {/if}
      {#if mode==='define'||mode==='paste'}
        <label>Range on {tab}<input required bind:value={range} placeholder="A1:B2"/></label>
      {/if}
      {#if mode==='undefine'}
        <select aria-label="Name" bind:value={name}>{#each names as n}<option>{n}</option>{/each}</select>
      {:else if mode==='paste'||mode==='aside'||mode==='p'}
        <label>{mode==='paste'?'Tab-separated rows':'Text'}<textarea required bind:value={name}></textarea></label>
      {:else if !['delete','remove','drop'].includes(mode)}
        <label>{mode==='image'||mode==='replace'?'Image description':deck&&mode==='section'?'Slide title':'Name'}<input required bind:value={name}/></label>
      {:else}
        <p>This will save the change to disk immediately.</p>
      {/if}
      {#if error}<small>{error}</small>{/if}
      <div class="tools">
        <button type="button" disabled={pending} onclick={()=>{mode='';error=''}}>Cancel</button>
        <button class="primary" disabled={pending}>{mode==='image'||mode==='replace'?'Choose image':'Continue'}</button>
      </div>
    </form>
  </dialog>
{/if}
<style>

  @font-face{font-family:Source;src:url('../src-tauri/fonts/body.woff2')}
  :global(#app){font:16px Source,sans-serif;height:100vh;display:grid;grid-template-rows:56px 1fr auto;color:#183632;background:#f6f8f6}
  header,footer{display:flex;align-items:center;gap:14px;padding:0 18px;background:#122e2b;color:white}
  header{font-weight:650;font-size:20px}header img{width:34px;margin-right:-8px}strong{margin:auto;font-size:15px;font-weight:500;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
  button{font:600 15px Source,sans-serif;color:inherit;background:#ffffff19;border:1px solid #ffffff33;padding:7px 16px;border-radius:6px;cursor:pointer}
  button:hover:not(:disabled){filter:brightness(.93)}button:disabled{opacity:.55;cursor:default}
  .primary{color:#183632;background:#c8ef87}
  main{display:grid;grid-template-columns:300px 1fr;min-height:0}
  aside{display:flex;flex-direction:column;padding:20px;min-height:0;border-right:1px solid #dce4e0}
  h2,label{margin:0 0 14px;display:flex;justify-content:space-between;font-weight:650;font-size:16px}
  nav{flex:1;overflow:auto;margin-bottom:20px}
  nav button{display:block;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;width:100%;text-align:left;font-weight:400;border:0;padding:9px}
  nav button:hover,nav button.active{background:#dfeae1}code{font:12px monospace;color:#496b61;margin-right:10px}
  textarea{font:16px/1.45 Source,sans-serif;min-height:140px;height:30%;resize:vertical;padding:12px;border:1px solid #c5d7ce;border-radius:6px;color:inherit}
  small{color:#93521d;margin-top:8px}iframe{width:100%;height:100%;border:0;background:white}
  section{text-align:center;align-self:center}section img{width:84px}h1{font-size:36px;margin:16px 0 0}
  section p{max-width:330px;margin:10px auto 28px;color:#50675e}
  footer{font-size:14px;padding-block:5px;justify-content:space-between}footer.problem{background:#8a391e}

  header select{background:#254440;color:white;border-color:#49645f;max-width:110px}
  .book{display:grid;grid-template-rows:auto 1fr;min-height:0;padding:0 12px 10px}
  #odoc-content{min-height:0;font-family:Source,sans-serif}
  .tools{display:flex;align-items:center;flex-wrap:wrap;gap:6px;padding:8px 0}
  .tools button, select, form input{font:600 14px Source,sans-serif;border:1px solid #c9d8d0;border-radius:6px;background:white;color:#173732;padding:6px 10px}
  .tools button.primary{background:#c8ef87}
  .welcome,.exports{justify-content:center}
  .deck{padding:6px 12px;overflow:auto}
  .deck textarea{height:18%;min-height:82px}
  .deck nav{min-height:82px;margin:0;border-block:1px solid #d8e2db}
  .deck nav button{padding:6px 10px 6px 25px}
  .deck nav .heading{font-weight:650;padding:8px 4px}
  .deck label{margin:6px 0}
  .expand{display:block;position:fixed;inset:0;z-index:4}
  .expand aside{display:none}
  .back{position:absolute;right:12px;top:10px}
  dialog{border:0;padding:0;border-radius:12px;color:inherit}dialog::backdrop{background:#071e1c70}
  form{background:white;border-radius:12px;width:360px;padding:25px;box-shadow:0 16px 80px #05191033}
  form h2{font-size:22px}
  form label{display:grid;justify-content:stretch;gap:6px}
  form .tools{justify-content:flex-end}
  form input{font-size:16px;padding:10px}
  form textarea{height:130px}
  footer span{white-space:nowrap}
</style>
