// Offline deck. With scripts disabled every section remains in source order.
(() => {
  function start() {
    const root=document.getElementById('odoc-content');
    document.body.style.margin='0';
    const slides=Array.from(root.children).filter(el=>el.tagName==='SECTION');
    if(!slides.length)return;
    const bar=document.createElement('nav');
    bar.className='odoc-controls';
    bar.setAttribute('aria-label','Presentation');
    let active=0,shown=0,playing=false;
    function button(label,fn){
      const b=document.createElement('button');
      b.type='button'; b.textContent=label; b.onclick=fn;
      bar.append(b);return b;
    }
    const previous=button('← Back',()=>step(-1));
    const counter=document.createElement('span');
    counter.setAttribute('aria-live','polite');
    bar.append(counter);
    const next=button('Next →',()=>step(1));
    const notes=button('Notes',()=>{
      root.classList.toggle('odoc-show-notes');
      notes.setAttribute('aria-pressed',String(root.classList.contains('odoc-show-notes')));
    });
    const toggle=button('Present',()=>present(!playing));
    const fragments=()=>[...slides[active].querySelectorAll('.odoc-fragment')];
    function update(){
      slides.forEach((s,i)=>{
        s.classList.toggle('odoc-current',i===active);
        s.querySelectorAll('.odoc-fragment').forEach((el,j)=>el.classList.toggle('odoc-wait',playing&&j>=shown));
      });
      counter.textContent=(active+1)+' / '+slides.length;
      previous.disabled=!active&&(!playing||!shown);
      next.disabled=active===slides.length-1&&(!playing||shown===fragments().length);
      notes.disabled=playing;
      toggle.textContent=playing?'End show':'Present';
    }
    function present(value){
      playing=value;shown=0;
      root.classList.toggle('odoc-present',playing);
      update();
      if(playing)window.scrollTo(0,0);
      else slides[active].scrollIntoView({block:'center'});
    }
    function step(dir){
      if(playing&&((dir>0&&shown<fragments().length)||(dir<0&&shown>0)))shown+=dir;
      else if(slides[active+dir]){
        active+=dir;
        shown=dir<0?fragments().length:0;
        if(!playing)slides[active].scrollIntoView({block:'center'});
      }
      update();
    }
    window.addEventListener('keydown',e=>{
      if(e.altKey||e.metaKey||e.ctrlKey)return;
      if(e.key==='Escape'&&playing)present(false);
      else if(e.key.toLowerCase()==='p')present(!playing);
      else if(['ArrowRight','PageDown','ArrowLeft','PageUp'].includes(e.key)||(e.key===' '&&e.target.tagName!=='BUTTON')){
        step(['ArrowLeft','PageUp'].includes(e.key)?-1:1);
      }else if(playing&&['Home','End'].includes(e.key)){
        active=e.key==='Home'?0:slides.length-1;shown=0;update();
      }else return;
      e.preventDefault();
    });
    slides.forEach((slide,i)=>{
      slide.dataset.slideNumber=String(i+1).padStart(2,'0');
      slide.addEventListener('click',e=>{
        if(e.target.closest('a'))return;
        if(playing)step(1);
        else{active=i;update()}
      });
    });
    root.append(bar);update();
    document.fonts.ready.then(()=>{
      for(const slide of slides){
        if(slide.scrollHeight>slide.clientHeight+2)slide.dataset.overflow='true';
      }
    });
  }
  window.addEventListener('DOMContentLoaded',start,{once:true});
})();
