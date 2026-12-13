// Adapted from Paged.js Chunker.layout and Page.layout (see README).
// One top-level semantic block is the minimum breakable unit.
(() => {
  function beforePageLayout(root, page, title, number) {
    const sizes = { a4: ['210mm','297mm'], letter: ['8.5in','11in'], legal: ['8.5in','14in'] };
    let [width,height] = sizes[page.size] || [page.size.width,page.size.height];
    if (page.orientation === 'landscape') [width,height] = [height,width];
    const sheet = document.createElement('section');
    sheet.className = 'odoc-page';
    sheet.setAttribute('aria-label','Page ' + number);
    Object.assign(sheet.style,{width, minHeight:height, padding:page.margins});
    const body = document.createElement('div');
    body.className = 'odoc-flow';
    const header = document.createElement('header');
    header.textContent = title;
    header.setAttribute('aria-hidden','true');
    sheet.append(header,body);
    root.append(sheet);
    const css = getComputedStyle(sheet);
    const capacity = parseFloat(css.minHeight) - parseFloat(css.paddingTop) - parseFloat(css.paddingBottom);
    if (!(capacity > 0)) throw Error('Invalid page geometry');
    const top=parseFloat(css.paddingTop), bottom=parseFloat(css.paddingBottom);
    header.hidden=top<28;
    header.style.top=Math.max(0,(top-20)/2)+'px';
    return {sheet,body,capacity,number,bottom};
  }
  function afterPageLayout({sheet,number,bottom}) {
    const foot = document.createElement('footer');
    foot.textContent = String(number);
    foot.setAttribute('aria-hidden','true');
    foot.hidden=bottom<28;
    foot.style.bottom=Math.max(0,(bottom-20)/2)+'px';
    sheet.append(foot);
  }
  function layout(root, config, blocks) {
    let breakToken = 0, number = 0;
    while (breakToken < blocks.length) {
      const page = beforePageLayout(root,config.page,document.title,++number);
      const start = breakToken;
      while (breakToken < blocks.length) {
        const node = blocks[breakToken];
        page.body.append(node);
        if (breakToken > start && page.body.getBoundingClientRect().height > page.capacity) {
          node.remove();
          break;
        }
        breakToken++;
      }
      afterPageLayout(page);
    }
  }
  async function boot() {
    const root = document.getElementById('odoc-content');
    if (!root) return;
    const source = Array.from(root.childNodes);
    try {
      const config = JSON.parse(document.getElementById('odoc-manifest').textContent);
      if (config.type !== 'doc') return;
      await document.fonts.ready;
      const blocks = source.filter(n => n.nodeType === 1 || (n.nodeType === 3 && n.textContent.trim()));
      if (!blocks.length) blocks.push(document.createTextNode(""));
      root.replaceChildren();
      layout(root,config,blocks);
      root.dataset.paginated = 'true';
    } catch {
      const restored=document.createDocumentFragment();
      for(const node of source) restored.append(node);
      root.replaceChildren(restored);
      root.dataset.paginated = 'restored';
    }
  }
  if (document.readyState === 'complete') boot();
  else window.addEventListener('load',boot,{once:true});
})();
