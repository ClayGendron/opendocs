// The JS package includes the vocabulary, so replay needs no model or API.
import {getEncoding} from 'js-tiktoken';
import {readFileSync} from 'node:fs';
const enc=getEncoding('o200k_base');
const costs=JSON.parse(readFileSync(0,'utf8')).map(text=>enc.encode(text).length);
process.stdout.write(JSON.stringify(costs));
