<script>
  import {invoke} from '@tauri-apps/api/core';
  import mark from '../mark.svg';
  let doc=$state(null), id=$state(''), draft=$state(''), pending=$state(false), error=$state('');
  let selected=$derived(doc?.blocks.find(b=>b.id===id));
  let dirty=$derived(Boolean(selected && selected.text!==draft));

  // Let the native HTML engine resolve named references once. Only
  // scanner text enters this detached field. Literal tags stay text.
  function decode(view){
    const field=document.createElement('textarea');
    for(const block of view.blocks){
      // Preserve token boundaries so a comment cannot join two fragments
      // into a reference that never existed in the source.
      block.text=block.encoded.map(part=>{
        if(!part.includes('&'))return part;
        field.innerHTML=part.replaceAll('<','&lt;');
        return field.value;
      }).join('');
    }
    return view;
  }
  function select(block){
    if (dirty || pending) return;
    id=block.id; draft=block.text; error='';
  }
  async function open(){
    if (pending || dirty) return;
    pending=true; error='';
    try{
      const result=await invoke('open_document');
      if(result){doc=decode(result); id=doc.blocks[0]?.id??'';draft=doc.blocks[0]?.text??'';}
    }catch(e){error=String(e)}
    finally{pending=false}
  }
  async function save(){
    if(!dirty || pending) return;
    pending=true; error='';
    try{
      doc=decode(await invoke('save_document',{id,text:draft}));
      draft=doc.blocks.find(b=>b.id===id).text;
    }catch(e){error=String(e)}
    finally{pending=false}
  }
  function key(e){
    if(!e.metaKey && !e.ctrlKey) return;
    if(e.key==='s'){e.preventDefault();save()}
    if(e.key==='o'){e.preventDefault();open()}
  }
</script>
<svelte:window onkeydown={key}/>
<header><img src={mark} alt=""/>opendocs <button onclick={open} disabled={pending||dirty}>Open file</button>
  <strong>{doc?.name??''}</strong>
  {#if dirty}<button onclick={()=>{draft=selected.text;error=''}} disabled={pending}>Discard edit</button>{/if}
  <button class="primary" onclick={save} disabled={pending||!dirty}>Save</button>
</header>
{#if doc}
<main>
  <aside>
    <h2>Text blocks <span>{doc.blocks.length}</span></h2>
    <nav aria-label="Editable text blocks">
      {#each doc.blocks as b (b.id)}
        <button class:active={b.id===id} aria-pressed={b.id===id} disabled={pending||dirty} onclick={()=>select(b)}><code>{b.tag}</code>{b.text||'Empty block'}</button>
      {/each}
    </nav>
    {#if selected}
      <label for="edit">Edit text <code>{id}</code></label>
      <textarea id="edit" disabled={pending} bind:value={draft}></textarea>
      {#if selected.formatted}<small>Saving replaces inline formatting with plain text.</small>{/if}
    {:else}<p>This file has no editable text blocks.</p>{/if}
  </aside>
  <iframe sandbox="allow-scripts" title="Saved document" srcdoc={doc.html}></iframe>
</main>
{:else}
<section>
  <img src={mark} alt=""/><h1>Open a document</h1>
  <p>Choose an opendocs HTML file to read and edit on this computer.</p>
  <button class="primary" disabled={pending} onclick={open}>Choose HTML file</button>
</section>
{/if}
<footer class:problem={error} role="status">{error || (pending?'Working…':dirty?'Unsaved text · Preview shows the saved file':doc?'Saved · '+doc.kind:'Ready')}<span>Ctrl / ⌘ + O &nbsp; Open　 Ctrl / ⌘ + S &nbsp; Save</span></footer>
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
</style>
