
/*! Derived from Paged.js
The MIT License (MIT)

Copyright (c) 2018 Adam Hyde

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
*/
(()=>{function g(n,o,t,e){const i={a4:["210mm","297mm"],letter:["8.5in","11in"],legal:["8.5in","14in"]};let[d,r]=i[o.size]||[o.size.width,o.size.height];o.orientation==="landscape"&&([d,r]=[r,d]);const a=document.createElement("section");a.className="odoc-page",a.setAttribute("aria-label","Page "+e),Object.assign(a.style,{width:d,minHeight:r,padding:o.margins});const l=document.createElement("div");l.className="odoc-flow";const c=document.createElement("header");c.textContent=t,c.setAttribute("aria-hidden","true"),a.append(c,l),n.append(a);const s=getComputedStyle(a),p=parseFloat(s.minHeight)-parseFloat(s.paddingTop)-parseFloat(s.paddingBottom);if(!(p>0))throw Error("Invalid page geometry");const u=parseFloat(s.paddingTop),y=parseFloat(s.paddingBottom);return c.hidden=u<28,c.style.top=Math.max(0,(u-20)/2)+"px",{sheet:a,body:l,capacity:p,number:e,bottom:y}}function h({sheet:n,number:o,bottom:t}){const e=document.createElement("footer");e.textContent=String(o),e.setAttribute("aria-hidden","true"),e.hidden=t<28,e.style.bottom=Math.max(0,(t-20)/2)+"px",n.append(e)}function f(n,o,t){let e=0,i=0;for(;e<t.length;){const d=g(n,o.page,document.title,++i),r=e;for(;e<t.length;){const a=t[e];if(d.body.append(a),e>r&&d.body.getBoundingClientRect().height>d.capacity){a.remove();break}e++}h(d)}}async function m(){const n=document.getElementById("odoc-content");if(!n)return;const o=Array.from(n.childNodes);try{const t=JSON.parse(document.getElementById("odoc-manifest").textContent);if(t.type!=="doc")return;await document.fonts.ready;const e=o.filter(i=>i.nodeType===1||i.nodeType===3&&i.textContent.trim());e.length||e.push(document.createTextNode("")),n.replaceChildren(),f(n,t,e),n.dataset.paginated="true"}catch{const t=document.createDocumentFragment();for(const e of o)t.append(e);n.replaceChildren(t),n.dataset.paginated="restored"}}document.readyState==="complete"?m():window.addEventListener("load",m,{once:!0})})();
