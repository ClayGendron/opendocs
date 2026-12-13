// Standalone viewer and the desktop grid use exactly the same viewport.
(() => {
  const col=n=>n>26?col(Math.floor((n-1)/26))+col((n-1)%26+1):String.fromCharCode(64+n);
  const key=(r,c)=>col(c)+r;
  const coords=s=>{
    const m=/^([A-Z]{1,2})([1-9]\d{0,4})$/.exec(s.toUpperCase());
    if(!m)return null;
    const c=[...m[1]].reduce((n,ch)=>n*26+ch.charCodeAt(0)-64,0);
    return c<=256 && +m[2]<=10000?[+m[2],c]:null;
  };
  const value=(t,k)=>t.results[k]??t.cells[k]??'';
  function resolve(tabs,tab,s){
    for(const t of tabs){
      for(const [name,range] of Object.entries(t.names)){
        if(name.toUpperCase()===s.toUpperCase())return [t,range];
      }
    }
    const i=s.indexOf('!');
    if(i<0)return [tab,s];
    const name=s.slice(0,i).replace(/^'|'$/g,'').toUpperCase();
    return [tabs.find(t=>t.name.toUpperCase()===name),s.slice(i+1)];
  }

  // An explicit scratch calculator over saved values. Never persist an
  // approximation or run formula text as JavaScript.
  function calculate(tabs,tab,text){
    let s=text.trim().replace(/^=/,'');
    const fail=()=>{throw Error('Use the desktop editor for this formula')};
    function take(re){
      const m=re.exec(s.trimStart());
      if(m)s=s.trimStart().slice(m[0].length);
      return m?.[0];
    }
    const scalar=n=>Number.isFinite(n)?n:fail();
    function primary(){
      if(take(/^\(/)){const n=expr();if(!take(/^\)/))fail();return n}
      if(take(/^-/))return -scalar(primary());
      const literal=take(/^(?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?/i);
      if(literal)return +literal;
      const id=take(/^(?:(?:'[^']+'|[A-Za-z]\w*)!)?\$?[A-Za-z][\w$]*(?::\$?[A-Za-z]+\$?\d+)?/);
      if(!id)fail();
      if(take(/^\(/)){
        let items=[];
        do{items=items.concat(expr())}while(take(/^,/));
        if(!take(/^\)/))fail();
        if(items.some(n=>n!==null&&!Number.isFinite(n)))fail();
        const nums=items.filter(Number.isFinite);
        const sum=nums.reduce((a,b)=>a+b,0);
        switch(id.toUpperCase()){
          case 'SUM':return sum;
          case 'COUNT':return nums.length;
          case 'AVERAGE':return sum/nums.length;
          case 'MIN':return nums.reduce((a,b)=>Math.min(a,b),Infinity);
          case 'MAX':return nums.reduce((a,b)=>Math.max(a,b),-Infinity);
          default:fail();
        }
      }
      const [t,range]=resolve(tabs,tab,id.replaceAll('$',''));
      const [a,b]=range.split(':').map(coords);
      if(!t||!a||(range.includes(':')&&!b))fail();
      function num(r,c){
        const k=key(r,c);
        if(value(t,k).startsWith('#'))fail();
        // Numeric-looking text stays text. Use unrounded IronCalc values.
        if(Object.hasOwn(t.numbers??{},k))return scalar(Number(t.numbers[k]));
        if(!t.numbers && t.cells[k] && !t.cells[k].startsWith("'") && /[0-9]/.test(value(t,k)))fail();
        return null;
      }
      if(!b)return num(...a)??fail();
      if(b[0]<a[0]||b[1]<a[1]||(b[0]-a[0]+1)*(b[1]-a[1]+1)>100000)fail();
      const values=[];
      for(let r=a[0];r<=b[0];r++)for(let c=a[1];c<=b[1];c++)values.push(num(r,c));
      return values;
    }
    function product(){
      let n=primary(),op;
      while((op=take(/^[*/]/)))n=op==='*'?scalar(n)*scalar(primary()):scalar(n)/scalar(primary());
      return n;
    }
    function expr(){
      let n=product(),op;
      while((op=take(/^[+-]/)))n=op==='+'?scalar(n)+scalar(product()):scalar(n)-scalar(product());
      return n;
    }
    const n=expr();
    if(s.trim())fail();
    return scalar(n);
  }
  function mount(root,tabs,title,editor){
    const el=(tag,parent,label,cls)=>{
      const e=document.createElement(tag);
      if(label!=null)e.textContent=label;
      if(cls)e.className=cls;
      parent.append(e);return e;
    };
    const size=t=>{
      let rows=1,cols=1;
      for(const k of Object.keys(t.cells)){
        const p=coords(k);
        if(p){rows=Math.max(rows,p[0]);cols=Math.max(cols,p[1])}
      }
      return [rows,cols];
    };
    const app=el('div',root,null,'odoc-book');
    const top=el('header',app);
    el('strong',top,title);
    const count=el('span',top);
    const csv=el('button',top,'Export CSV');
    const bar=el('div',app,null,'odoc-formula');
    const pos=el('input',bar);
    pos.setAttribute('aria-label','Go to cell or name');
    const names=el('select',bar);
    names.setAttribute('aria-label','Named ranges');
    el('option',names,'Names').value='';
    for(const t of tabs)for(const name of Object.keys(t.names))el('option',names,name).value=name;
    names.hidden=names.options.length===1;
    el('b',bar,'ƒx');
    const raw=el('textarea',bar);raw.rows=1;
    raw.setAttribute('aria-label',editor?'Cell input':'Saved input');
    raw.readOnly=!editor;
    function resetInput(){
      raw.value=tab.cells[key(row,column)]??'';
      raw.rows=Math.min(4,raw.value.split('\n').length);
    }
    const pane=el('div',app,null,'odoc-grid');
    pane.tabIndex=0;
    pane.setAttribute('role','grid');
    const sheet=el('div',pane,null,'odoc-surface');
    const bottom=el('nav',app);
    const scratch=el('form',app);
    el('label',scratch,'Try a calculation').htmlFor='odoc-calc';
    const calc=el('input',scratch);
    calc.id='odoc-calc';calc.placeholder='=SUM(B2:B12)';
    el('button',scratch,'Calculate');
    const result=el('output',scratch);
    const H=34,W=144,L=60;
    let tab,rows,cols,row=1,column=1,raf;
    function draw(){
      const first=Math.floor(pane.scrollTop/H)+1;
      const left=Math.floor(pane.scrollLeft/W)+1;
      const last=Math.min(rows,first+Math.ceil(pane.clientHeight/H)+1);
      const right=Math.min(cols,left+Math.ceil(pane.clientWidth/W)+1);
      const frag=document.createDocumentFragment();
      function cell(r,c){
        const k=r&&c?key(r,c):'';
        const label=k?value(tab,k):r|| (c?col(c):'');
        const e=el('div',frag,label,k?'odoc-cell':'odoc-header');
        e.style.transform='translate('+(c?L+(c-1)*W:pane.scrollLeft)+'px,'+(r?r*H:pane.scrollTop)+'px)';
        e.style.width=(c?W:L)+'px';e.style.height=H+'px';
        e.setAttribute('role',k?'gridcell':r?'rowheader':'columnheader');
        if(k){
          e.dataset.cell=k;e.title=label;
          e.setAttribute('aria-selected',String(r===row&&c===column));
          if(label!==''&&Number.isFinite(+label))e.classList.add('odoc-number');
          if(tab.cells[k]?.startsWith('='))e.classList.add('odoc-computed');
          e.onclick=()=>select(r,c);
          if(editor)e.ondblclick=()=>{raw.focus();raw.select()};
        }else if(!r&&!c)e.style.zIndex='3';
      }
      for(let r=first;r<=last;r++){
        for(let c=left;c<=right;c++)cell(r,c);
        cell(r,0);
      }
      for(let c=left;c<=right;c++)cell(0,c);
      cell(0,0);
      sheet.replaceChildren(frag);
    }
    function schedule(){cancelAnimationFrame(raf);raf=requestAnimationFrame(draw)}
    pane.onscroll=schedule;
    const observer=new ResizeObserver(schedule);
    observer.observe(pane);
    function select(r,c,focus=true){
      if(editor?.busy())return;
      row=Math.max(1,Math.min(r,rows));column=Math.max(1,Math.min(c,cols));
      const k=key(row,column);
      pos.value=k;resetInput();
      editor?.select(tab.name,k,raw.value);
      if(row*H<pane.scrollTop+H)pane.scrollTop=(row-1)*H;
      if((row+1)*H>pane.clientHeight+pane.scrollTop)pane.scrollTop=(row+1)*H-pane.clientHeight;
      if((column-1)*W<pane.scrollLeft)pane.scrollLeft=(column-1)*W;
      if(L+column*W>pane.scrollLeft+pane.clientWidth)pane.scrollLeft=L+column*W-pane.clientWidth;
      if(focus)pane.focus({preventScroll:true});
      draw();
    }
    function activate(t,r=1,c=1,focus=true){
      if(editor?.busy())return;
      tab=t;
      const [nr,nc]=size(t);
      rows=editor?10000:Math.max(32,nr);cols=editor?256:Math.max(9,nc);
      pane.setAttribute('aria-label',t.name);
      count.textContent=nr+' rows × '+nc+' columns';
      sheet.style.width=L+W*cols+'px';sheet.style.height=(rows+1)*H+'px';
      for(const btn of bottom.children)btn.setAttribute('aria-pressed',String(btn.textContent===t.name));
      result.textContent='';calc.value='';
      select(r,c,focus);
    }
    function jump(s){
      const [t,range]=resolve(tabs,tab,s.trim());
      const point=coords(range.split(':')[0]);
      const [nr,nc]=t?size(t):[0,0];
      if(t&&point&&(editor||(point[0]<=Math.max(32,nr)&&point[1]<=Math.max(9,nc))))activate(t,...point);
      else{pos.value=key(row,column);pos.select()}
    }
    for(const t of tabs)el('button',bottom,t.name).onclick=()=>activate(t);
    pos.onkeydown=e=>{if(e.key==='Enter')jump(pos.value)};
    names.onchange=()=>{if(names.value)jump(names.value);names.value=''};
    pane.onkeydown=e=>{
      const steps={ArrowRight:[0,1],ArrowLeft:[0,-1],ArrowUp:[-1,0],ArrowDown:[1,0],
        PageDown:[Math.floor(pane.clientHeight/H)-1,0],PageUp:[1-Math.floor(pane.clientHeight/H),0]};
      if(e.key==='Home')select(e.ctrlKey?1:row,1);
      else if(e.key==='End')select(...(e.ctrlKey?size(tab):[row,cols]));
      else if(steps[e.key]){const [r,c]=steps[e.key];select(row+r,column+c)}
      else if(editor&&e.key==='Enter'){raw.focus();raw.select()}
      else return;
      e.preventDefault();
    };
    if(editor){
      raw.oninput=()=>{raw.rows=Math.min(4,raw.value.split('\n').length);editor.input(raw.value)};
      raw.onkeydown=e=>{if(e.key==='Enter'&&!e.shiftKey){e.preventDefault();editor.save()}};
    }
    scratch.onsubmit=e=>{
      e.preventDefault();
      try{result.textContent='= '+calculate(tabs,tab,calc.value)}
      catch{result.textContent='Unsupported preview'}
    };
    csv.onclick=()=>{
      if(editor)return editor.export(tab.name);
      const [nr,nc]=size(tab),lines=[];
      for(let r=1;r<=nr;r++){
        const line=[];
        for(let c=1;c<=nc;c++){
          const v=value(tab,key(r,c));
          line.push(/[",\r\n]/.test(v)?'"'+v.replaceAll('"','""')+'"':v);
        }
        lines.push(line.join(',')+'\r\n');
      }
      const link=document.createElement('a');
      link.href=URL.createObjectURL(new Blob(lines,{type:'text/csv;charset=utf-8'}));
      link.download=tab.name+'.csv';link.click();
      setTimeout(()=>URL.revokeObjectURL(link.href),5000);
    };
    const start=tabs.find(t=>t.name===editor?.tab)??tabs[0];
    activate(start,...(coords(editor?.cell??'A1')??[1,1]),false);
    root.classList.add('odoc-ready');
    return {destroy(){observer.disconnect();cancelAnimationFrame(raf);app.remove()},reset:resetInput};
  }
  window.odocGrid=mount;
  window.addEventListener('DOMContentLoaded',()=>{
    const root=document.getElementById('odoc-content');
    if(!root)return;
    const tabs=[...root.querySelectorAll('.odoc-sheet-data')].map(e=>JSON.parse(e.textContent));
    if(tabs.length)mount(root,tabs,document.title);
  },{once:true});
})();
