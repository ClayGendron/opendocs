import {transformSync} from 'esbuild';
import {readFileSync as read,writeFileSync as write} from 'node:fs';
import {createHash} from 'node:crypto';
const digest = s => 'sha256-'+createHash('sha256').update(s).digest('base64');
const notice = read('runtime/LICENSE.pagedjs','utf8').trim();
const runtime = '\n/*! Derived from Paged.js\n'+notice+'\n*/\n'+transformSync(read('runtime/paginate.js','utf8'),{minify:true,target:'es2020'}).code;
if (Buffer.byteLength(runtime)>80000 || /<\/script/i.test(runtime)) throw Error('Invalid runtime');
const versions=JSON.parse(read('runtime/versions.json','utf8'));
const [version,hash]=Object.entries(versions).at(-1);
if(!/^\d+\.\d+\.\d+$/.test(version)||digest(runtime)!==hash)
  throw Error('Runtime changed. Append a new version to runtime/versions.json with '+digest(runtime));
write('runtime/pinned.js',runtime);
const pins = {};
for(const name of ['doc-minimal','web-article','web-minimal']){
  const path = 'spec/fixtures/'+name+'.html';
  let html=read(path,'utf8');
  if(name==='doc-minimal'){
    html=html.replace(/<script id="odoc-runtime"[\s\S]*?<\/script>/,()=>'<script id="odoc-runtime" data-odoc-version="'+version+'" data-odoc-hash="'+digest(runtime)+'">'+runtime+'</script>');
    write(path,html);
    const report=read('docs/report.html','utf8');
    const script=html.match(/<script id="odoc-runtime"[\s\S]*?<\/script>/)[0];
    write('docs/report.html',report.replace(/<script id="odoc-runtime"[\s\S]*?<\/script>/,()=>script));
  }
  pins[name]=digest(html);
}
write('spec/corpus/skeletons.json',JSON.stringify(pins,null,2)+'\n');
