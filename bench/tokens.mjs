// node bench/tokens.mjs   (needs: npm i gpt-tokenizer) - o200k tokens; Claude's own tokenizer will differ somewhat
import fs from 'node:fs'; import { createRequire } from 'node:module';
const { encode } = createRequire(process.env.NM || import.meta.url)('gpt-tokenizer/encoding/o200k_base');
const at = f => fs.readFileSync(new URL(f, import.meta.url), 'utf8'), n = s => encode(s).length, sum = [0, 0, 0], row = a => console.log('| ' + a.join(' | ') + ' |');
row(['screen', 'mok', 'Tailwind HTML', 'HTML + CSS', 'Tailwind / mok', 'CSS / mok']); row(Array(6).fill('---'));
for (const m of ['dashboard', 'mobile', 'crm']) { const v = [n(at(`../examples/${m}.mok`)), n(at(`baseline/${m}.tailwind.html`)), n(at(`baseline/${m}.css.html`))]; v.forEach((x, i) => sum[i] += x); row([m, ...v, (v[1] / v[0]).toFixed(1) + 'x', (v[2] / v[0]).toFixed(1) + 'x']); }
row(['total', ...sum, (sum[1] / sum[0]).toFixed(1) + 'x', (sum[2] / sum[0]).toFixed(1) + 'x']);
console.log('\nguide:', n(at('../PROMPT.md')), 'tokens'); for (const f of fs.readdirSync(new URL('../examples', import.meta.url))) console.log(f, n(at('../examples/' + f)));
