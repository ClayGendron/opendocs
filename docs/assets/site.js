const one = selector => document.querySelector(selector);
const all = selector => [...document.querySelectorAll(selector)];
const nav = one('#pages');
const dialog = one('dialog');
const query = one('#query');
const menu = one('#menu');
function toggleNav(open) {
  nav.classList.toggle('open',open);
  menu.setAttribute('aria-expanded',String(open));
}
menu.onclick = () => toggleNav(!nav.classList.contains('open'));
document.addEventListener('click',event=>{
  if(!menu.contains(event.target) && !nav.contains(event.target)) toggleNav(false);
});
one('#theme').onclick = () => {
  const theme = document.documentElement.dataset.theme==='dark' ? 'light' : 'dark';
  document.documentElement.dataset.theme=theme;
  try { localStorage.setItem('theme',theme); } catch {}
};
function search(){
  const term=query.value.toLowerCase().trim();
  const terms=term.split(/\s+/);
  const matches=window.docPages.filter(page=>terms.every(word=>page.body.includes(word)));
  const results=one('#results');
  results.replaceChildren();
  matches.sort((a,b)=>Number(b.title.toLowerCase().includes(term))-Number(a.title.toLowerCase().includes(term)));
  for(const {title,group,url} of matches){
    const link=document.createElement('a');
    link.textContent=title;
    link.href=url;
    const category=document.createElement('small');
    category.textContent=group;
    link.append(category);
    results.append(link);
  }
  if(!matches.length)results.textContent='No matching pages. Try “edit” or “render”.';
}
query.oninput=search;
one('#find').onclick=()=>{
  query.value='';
  search();
  dialog.showModal();
  query.focus();
};
if(navigator.platform.includes('Mac'))one('kbd').textContent='⌘ K';
dialog.onclick=e=>{ if(e.target===dialog)dialog.close(); };
document.addEventListener('keydown',event=>{
  if(dialog.open){
    const links=all('#results a');
    const index=links.indexOf(document.activeElement);
    if(event.key==='Enter' && document.activeElement===query){
      event.preventDefault();
      links[0]?.click();
    }else if(['ArrowDown','ArrowUp'].includes(event.key)){
      event.preventDefault();
      const next=index+(event.key==='ArrowDown'?1:-1);
      (links[next]||query).focus();
    }
    return;
  }
  if(event.key==='Escape')toggleNav(false);
  if(event.key==='/'||((event.ctrlKey||event.metaKey)&&event.key==='k')){
    event.preventDefault();
    one('#find').click();
  }
});
let timer;
for(const button of all('.copy')){
  button.onclick=async()=>{
    const code=button.closest('section').querySelector('code');
    try{
      await navigator.clipboard.writeText(code.textContent);
      one('#message').textContent='Copied code';
    }catch{
      const range=document.createRange();
      range.selectNodeContents(code);
      window.getSelection().removeAllRanges();
      window.getSelection().addRange(range);
      one('#message').textContent='Text selected. Press Ctrl C or ⌘ C to copy.';
    }
    clearTimeout(timer);
    timer=setTimeout(()=>one('#message').textContent='',2200);
  };
}
const change=one('#change');
if(change) {
  // Apply the one-line diff to the real local file for a matching download.
  const download=one('figcaption a');
  let editedURL;
  change.onclick=()=>{
    const changed=change.getAttribute('aria-pressed')==='false';
    change.setAttribute('aria-pressed',String(changed));
    for(const mark of all('.art mark'))mark.textContent=changed?'22':'21';
    change.lastChild.textContent=changed?' Undo edit':' Edit count';
    one('figcaption span').textContent=changed?'21 → 22 · Same ID':'One block, one line in Git';
    if(changed && !editedURL){
      const source=one('#report').content.textContent.replace('21 nesting pairs','22 nesting pairs');
      editedURL=URL.createObjectURL(new Blob([source],{type:'text/html'}));
    }
    download.href=changed?editedURL:'report.html';
    download.download=changed?'revised.html':'report.html';
  };
}
const anchors=all('aside a[href^="#"]');
function highlight(){
  const current=anchors.filter(a=>one(a.hash).getBoundingClientRect().top<140).at(-1);
  for(const a of anchors)a.classList.toggle('active',a===current);
}
highlight();
document.addEventListener('scroll',highlight,{passive:true});
