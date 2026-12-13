import {marked} from 'marked';
import {readFileSync, writeFileSync, mkdirSync, cpSync} from 'node:fs';

const read = file => readFileSync(file,'utf8');
const out = 'docs/dist/';
mkdirSync(out,{recursive:true});
cpSync('docs/assets',out,{recursive:true});
for (const [source,destination] of [
  ['desktop/mark.svg','mark.svg'],
  ['desktop/src-tauri/fonts/body.woff2','source.woff2'],
  ['desktop/src-tauri/fonts/OFL.txt','font-license.txt'],
  ['node_modules/lucide-static/LICENSE','icons-license.txt'],
  ['spec/examples/estuary-slides.html','estuary-slides.html'],
  ['spec/examples/estuary-sheets.html','estuary-sheets.html'],
  ['spec/interactive.md','interactive.md'],
  ['docs/report.html','report.html'],
  ['spec/format-v0.1.md','format-v0.1.md'],
  ['spec/reader-profile.md','reader-profile.md'],
  ['spec/mutations.md','mutations.md'],
  ['benchmarks/results.jsonl','results.jsonl'],
  ['context/01_research/2026-12-13-paired-edit-cost.md','2026-12-13-paired-edit-cost.md']
]) cpSync(source,out+destination);
const icons = new Map();
function icon(name){
  if(!icons.has(name)) icons.set(name,read(`node_modules/lucide-static/icons/${name}.svg`)
    .replace(/<!--.*?-->/,'').replace('<svg','<svg aria-hidden="true"'));
  return icons.get(name);
}
const groups = {
  'Getting started':{index:'book-open',install:'download','first-report':'rocket'},
  'Using opendocs':{desktop:'monitor',cli:'terminal',mcp:'blocks',images:'image',slides:'presentation',sheets:'sheet',transactions:'git-branch',verification:'scan-eye'},
  'How it works':{format:'layers',pagination:'files',performance:'chart-no-axes-column'},
  'Resources':{troubleshooting:'life-buoy',contributing:'git-pull-request'}
};
const pages = Object.entries(groups).flatMap(([group,items])=>Object.entries(items).map(([key,glyph])=>{
  const md=read('docs/pages/'+key+'.md');
  const [heading,lead,...rest]=md.trim().split('\n\n');
  const title=heading.slice(2);
  const toc=[];
  const render=markdown=>marked.parse(markdown)
    .replace(/href="(?:\.\.\/)+(?:[\w-]+\/)*([\w.-]+)"/g,'href="$1"')
    .replace('href="OFL.txt"', 'href="font-license.txt"')
    .replace('href="https://github.com/lucide-icons/lucide/blob/main/LICENSE"','href="icons-license.txt"')
    .replace(/href="([\w-]+)\.md(?=[#"])/g,(match,id)=>Object.values(groups).some(g=>Object.hasOwn(g,id))?'href="'+id+'.html':match)
    .replace(/<h2>(.*?)<\/h2>/g,(_,text)=>{
      const id=text.toLowerCase().replace(/[^\w ]/g,'').replaceAll(' ','-');
      toc.push({text,id});
      return `<h2 id="${id}"><a href="#${id}">${text}</a></h2>`;
    })
    .replace(/<pre><code class="language-(\w+)">([\s\S]*?)<\/code><\/pre>/g,(_,lang,source)=>
      `<section class="snippet"><div>${{sh:'Shell',html:'HTML',python:'Python',json:'JSON',diff:'Git diff'}[lang]}
      <button title="Copy code" aria-label="Copy code" class="copy">${icon('copy')}</button></div>
      <pre tabindex="0"><code>${source.trimEnd()}</code></pre></section>`)
    .replaceAll('<table>','<div class="table"><table>').replaceAll('</table>','</table></div>')
    .replace('<!-- example -->',()=>read('docs/example.html')+'<template id="report">'+read('docs/report.html').replaceAll('&','&amp;').replaceAll('<','&lt;')+'</template>');
  const body=render(rest.join('\n\n'));
  return {key,group,title,lead,leadHtml:render(lead),body,toc,glyph,md,url:key+'.html'};
}));
const search=pages.map(({title,group,url,md})=>({title,group,url,body:md.toLowerCase()}));
writeFileSync(out+'search.js','window.docPages='+JSON.stringify(search)+';');
function adjacent(page,forward){
  if(!page) return '<span></span>';
  return `<a href="${page.url}">${forward?'Next':'Previous'}<strong>${forward?'':icon('arrow-left')}${page.title}${forward?icon('arrow-right'):''}</strong></a>`;
}
for(const [i,page] of pages.entries()){
  const nav=Object.keys(groups).map(group=>`<h3>${group}</h3>`+pages.filter(p=>p.group===group)
    .map(p=>`<a href="${p.url}" ${page===p?'aria-current="page"':''}>${icon(p.glyph)}${p.title}</a>`).join('')).join('');
  const toc=page.toc.map(({id,text})=>`<a href="#${id}">${text}</a>`).join('');
  const html=`<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>${page.title} · opendocs documentation</title>
<meta name="description" content="${page.lead.replaceAll('"','&quot;')}">
<link rel="icon" href="mark.svg"><link rel="stylesheet" href="site.css">
<script>try{document.documentElement.dataset.theme=localStorage.getItem('theme')||'light'}catch{}</script>
<script src="search.js" defer></script><script src="site.js" defer></script>
</head>
<body><a class="skip" href="#main">Skip to content</a>
<header><div class="top">
<button id="menu" aria-label="Toggle navigation" aria-controls="pages" aria-expanded="false">${icon('menu')}</button>
<a class="brand" href="index.html"><img src="mark.svg" alt="">opendocs</a>
<span class="version">v0.1</span>
<button id="find">${icon('search')}<span>Search documentation</span><kbd>Ctrl K</kbd></button>
<a class="github" href="https://github.com/ClayGendron/opendocs">${icon('github')}<span>GitHub</span>${icon('arrow-up-right')}</a>
<button id="theme" aria-label="Toggle dark mode">${icon('moon')}${icon('sun')}</button>
</div></header>
<div class="layout">
<nav id="pages" aria-label="Documentation">${nav}</nav>
<main id="main">
<div class="crumb">${page.group} ${icon('chevron-right')} <span>${page.title}</span></div>
<h1>${page.title}</h1>
<div class="lead">${page.leadHtml}</div>
${page.body}
<footer>${adjacent(pages[i-1],false)}${adjacent(pages[i+1],true)}</footer>
</main>
<aside><h3>${icon('list')} On this page</h3>${toc}
<hr><a href="report.html" download>${icon('file-down')} Example report</a>
<a href="format-v0.1.md">${icon('book-text')} Format spec</a></aside>
</div>
<dialog aria-label="Search documentation"><form method="dialog">${icon('search')}<input id="query" aria-label="Search documentation" placeholder="Search documentation…" autocomplete="off"><button aria-label="Close search">Esc</button></form>
<div id="results"></div></dialog>
<div id="message" role="status"></div>
</body></html>`;
  writeFileSync(out+page.url,html);
}
console.log('Built', pages.length, 'documentation pages in', out);
