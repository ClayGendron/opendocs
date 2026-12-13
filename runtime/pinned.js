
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
(()=>{function p(e,t,n,o){const r={a4:["210mm","297mm"],letter:["8.5in","11in"],legal:["8.5in","14in"]};let[i,d]=r[t.size]||[t.size.width,t.size.height];t.orientation==="landscape"&&([i,d]=[d,i]);const a=document.createElement("section");a.className="odoc-page",a.setAttribute("aria-label","Page "+o),Object.assign(a.style,{width:i,minHeight:d,padding:t.margins});const c=document.createElement("div");c.className="odoc-flow";const s=document.createElement("header");s.textContent=n,s.setAttribute("aria-hidden","true"),a.append(s,c),e.append(a);const l=getComputedStyle(a),u=parseFloat(l.minHeight)-parseFloat(l.paddingTop)-parseFloat(l.paddingBottom);if(!(u>0))throw Error("Invalid page geometry");return{sheet:a,body:c,capacity:u,number:o}}function g({sheet:e,number:t}){const n=document.createElement("footer");n.textContent=String(t),n.setAttribute("aria-hidden","true"),e.append(n)}function h(e,t,n){let o=0,r=0;for(;o<n.length;){const i=p(e,t.page,document.title,++r),d=o;for(;o<n.length;){const a=n[o];if(i.body.append(a),o>d&&i.body.getBoundingClientRect().height>i.capacity){a.remove();break}o++}g(i)}}async function m(){const e=document.getElementById("odoc-content");if(!e)return;const t=Array.from(e.childNodes);try{const n=JSON.parse(document.getElementById("odoc-manifest").textContent);if(n.type!=="doc")return;await document.fonts.ready;const o=t.filter(r=>r.nodeType===1||r.nodeType===3&&r.textContent.trim());if(!o.length)return;e.replaceChildren(),h(e,n,o),e.dataset.paginated="true"}catch{e.replaceChildren(...t),e.dataset.paginated="restored"}}document.readyState==="complete"?m():window.addEventListener("load",m,{once:!0})})();
