// Rendered frame (DOM) -> SVG made of real rects, paths and text, so Figma, Sketch and Illustrator can edit it.
export function domToSVG(root) {
  const R0 = root.getBoundingClientRect(), k = R0.width / root.offsetWidth || 1, defs = []; const id = 'm' + [...root.textContent].reduce((h, c) => Math.imul(h, 31) + c.charCodeAt(0) >>> 0, root.offsetWidth).toString(36) + '_'; let seq = 0; const uid = c => id + c + ++seq;
  const f = x => +x.toFixed(2), esc = s => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
  const box = r => ({ x: (r.left - R0.left) / k, y: (r.top - R0.top) / k, w: r.width / k, h: r.height / k });
  const cv = document.createElement('canvas').getContext('2d', { willReadFrequently: true }); cv.canvas.width = cv.canvas.height = 1;
  const memo = new Map(), px = parseFloat;
  function col(c) { // any CSS color -> [hex, alpha]
    if (memo.has(c)) return memo.get(c);
    cv.clearRect(0, 0, 1, 1); cv.fillStyle = '#000'; cv.fillStyle = c; cv.fillRect(0, 0, 1, 1);
    const [r, g, b, a] = cv.getImageData(0, 0, 1, 1).data, m = /\/\s*([\d.]+)\)$|rgba\(.*,\s*([\d.]+)\)$/.exec(c), o = m ? +(m[1] || m[2]) : a / 255;
    const v = ['#' + [r, g, b].map(n => n.toString(16).padStart(2, '0')).join(''), a ? o : 0]; memo.set(c, v); return v;
  }
  const paint = (n, c) => { const [h, a] = col(c); return `${n}="${h}"${a < 1 ? ` ${n}-opacity="${f(a)}"` : ''}`; };
  const radii = (cs, b) => { const r = ['TopLeft', 'TopRight', 'BottomRight', 'BottomLeft'].map(c => { const v = cs[`border${c}Radius`]; return v.includes('%') ? px(v) / 100 * Math.min(b.w, b.h) : px(v) || 0; }), s = Math.min(1, b.w / (r[0] + r[1] || 1), b.w / (r[2] + r[3] || 1), b.h / (r[0] + r[3] || 1), b.h / (r[1] + r[2] || 1)); return r.map(x => x * s); };
  function shape(b, r, a) {
    if (r.every(x => x === r[0])) return `<rect x="${f(b.x)}" y="${f(b.y)}" width="${f(b.w)}" height="${f(b.h)}"${r[0] ? ` rx="${f(r[0])}"` : ''} ${a}/>`;
    const { x, y, w, h } = b, [p, q, s, t] = r; const A = (n, X, Y) => n ? `A${f(n)} ${f(n)} 0 0 1 ${f(X)} ${f(Y)}` : '';
    return `<path d="M${f(x + p)} ${f(y)}H${f(x + w - q)}${A(q, x + w, y + q)}V${f(y + h - s)}${A(s, x + w - s, y + h)}H${f(x + t)}${A(t, x, y + h - t)}V${f(y + p)}${A(p, x + p, y)}Z" ${a}/>`;
  }
  const split = s => { const o = ['']; let d = 0; for (const c of s) { if (c === '(') d++; if (c === ')') d--; if (c === ',' && !d) o.push(''); else o[o.length - 1] += c; } return o.map(x => x.trim()); };
  function gradient(img, b) {
    const m = /^linear-gradient\((.*)\)$/s.exec(img); if (!m) return null;
    const p = split(m[1]); let a = 180; if (/deg$/.test(p[0])) a = px(p.shift());
    const t = a * Math.PI / 180, dx = Math.sin(t), dy = -Math.cos(t), L = (Math.abs(b.w * dx) + Math.abs(b.h * dy)) / 2, cx = b.x + b.w / 2, cy = b.y + b.h / 2, n = uid('l');
    defs.push(`<linearGradient id="${n}" gradientUnits="userSpaceOnUse" x1="${f(cx - dx * L)}" y1="${f(cy - dy * L)}" x2="${f(cx + dx * L)}" y2="${f(cy + dy * L)}">${p.map((s, i) => { const q = /\s([\d.]+)%$/.exec(s), [h, o] = col(q ? s.slice(0, q.index) : s); return `<stop offset="${q ? q[1] / 100 : f(i / (p.length - 1))}" stop-color="${h}"${o < 1 ? ` stop-opacity="${f(o)}"` : ''}/>`; }).join('')}</linearGradient>`);
    return `url(#${n})`;
  }
  function shadows(cs, b, r) {
    if (cs.boxShadow === 'none') return '';
    return split(cs.boxShadow).reverse().map(s => {
      const c = /^(rgba?\([^)]*\)|color\([^)]*\)|#\w+)/.exec(s)?.[0], [x, y, bl, sp] = s.replace(c, '').trim().split(' ').map(px); if (!c || /inset/.test(s)) return '';
      const n = uid('b'), B = { x: b.x + x - sp, y: b.y + y - sp, w: b.w + 2 * sp, h: b.h + 2 * sp }; if (bl) defs.push(`<filter id="${n}" filterUnits="userSpaceOnUse" x="${f(B.x - bl * 2)}" y="${f(B.y - bl * 2)}" width="${f(B.w + bl * 4)}" height="${f(B.h + bl * 4)}"><feGaussianBlur stdDeviation="${bl / 2}"/></filter>`);
      return shape(B, r, paint('fill', c) + (bl ? ` filter="url(#${n})"` : ''));
    }).join('');
  }
  const asc = new Map();
  function font(cs) {
    const key = `${cs.fontStyle} ${cs.fontWeight} ${cs.fontSize} ${cs.fontFamily}`; if (!asc.has(key)) { cv.font = key; asc.set(key, cv.measureText('x')); }
    const m = asc.get(key); return { up: m.fontBoundingBoxAscent, dn: m.fontBoundingBoxDescent };
  }
  function text(str, x, y, cs, right) {
    const an = right === undefined ? '' : { right: 'end', end: 'end', center: 'middle' }[cs.textAlign] || ''; if (an) x = an === 'end' ? right : (x + right) / 2;
    if (cs.textTransform === 'uppercase') str = str.toUpperCase(); else if (cs.textTransform === 'capitalize') str = str.replace(/\b\w/g, c => c.toUpperCase());
    const fam = cs.fontFamily.split(',').slice(0, 2).map(s => s.trim().replace(/"/g, "'")).join(', '), ls = px(cs.letterSpacing);
    const col = cs.color === 'rgba(0, 0, 0, 0)' ? cs.backgroundImage !== 'none' ? split(cs.backgroundImage.replace(/^linear-gradient\(|\)$/g, '')).find(s => !/deg$/.test(s)) : cs.color : cs.color;
    return `<text x="${f(x)}" y="${f(y)}"${an && ` text-anchor="${an}"`} font-family="${esc(fam)}" font-size="${f(px(cs.fontSize))}" font-weight="${cs.fontWeight}"${cs.fontStyle === 'italic' ? ' font-style="italic"' : ''}${ls ? ` letter-spacing="${f(ls)}"` : ''}${/underline|line-through/.test(cs.textDecorationLine) ? ` text-decoration="${cs.textDecorationLine}"` : ''} ${paint('fill', col)} xml:space="preserve">${esc(str)}</text>`;
  }
  function textNode(n, cs) {
    const s = n.data; if (!s.trim()) return '';
    const rg = document.createRange(), lines = [], el = n.parentElement, lim = cs.textOverflow === 'ellipsis' && cs.overflowX !== 'visible' ? el.getBoundingClientRect().right + .5 : Infinity;
    for (let i = 0; i < s.length; i++) {
      rg.setStart(n, i); rg.setEnd(n, i + 1); const r = rg.getClientRects()[0]; if (!r || !r.width && !s[i].trim()) continue;
      const L = lines.at(-1); if (L && Math.abs(L.r.top - r.top) < 3 * k) { if (L.cut) continue; if (r.right > lim) { L.s = L.s.slice(0, -1) + '…'; L.cut = 1; continue; } L.s += s[i] === '\n' ? ' ' : s[i]; if (s[i].trim()) L.e = r.right; } else lines.push({ s: s[i] === '\n' ? ' ' : s[i], r, e: r.right });
    }
    const { up, dn } = font(cs);
    return lines.filter(l => l.s.trim()).map(l => { const b = box(l.r); return text(l.s.trimEnd(), b.x, b.y + (b.h - up - dn) / 2 + up, cs, l.cut ? undefined : (l.e - R0.left) / k); }).join('');
  }
  function svgEl(el, cs) { // clone inline svg with every color resolved
    const b = box(el.getBoundingClientRect()), c = el.cloneNode(true), A = [el, ...el.querySelectorAll('*')], C = [c, ...c.querySelectorAll('*')], flat = el.getAttribute('preserveAspectRatio') === 'none', n = uid('s');
    A.forEach((e, i) => {
      const t = C[i]; t.removeAttribute('class'); t.removeAttribute('style'); for (const x of [...t.attributes]) if (x.name.startsWith('data-')) t.removeAttribute(x.name);
      if (/^(defs|linearGradient|radialGradient|title)$/.test(e.tagName)) { if (t.id) t.id += '_' + n; return; } if (e.tagName === 'stop') return;
      const s = getComputedStyle(e);
      for (const p of ['fill', 'stroke']) { const v = s[p]; if (v.startsWith('url')) t.setAttribute(p, v.replace(/url\("?[^#]*#([^")]+)"?\)/, `url(#$1_${n})`)); else if (v === 'none') t.setAttribute(p, 'none'); else { const [h, a] = col(v); t.setAttribute(p, h); if (a < 1) t.setAttribute(p + '-opacity', f(a)); } }
      if (s.stroke !== 'none') { t.setAttribute('stroke-width', px(s.strokeWidth)); t.setAttribute('stroke-linecap', s.strokeLinecap); t.setAttribute('stroke-linejoin', s.strokeLinejoin); }
      if (s.opacity !== '1' && e !== el) t.setAttribute('opacity', s.opacity);
      if (flat && t.hasAttribute('d')) { t.removeAttribute('vector-effect'); t.setAttribute('d', t.getAttribute('d').replace(/(-?[\d.]+) (-?[\d.]+)/g, (_, x, y) => `${f(b.x + x * b.w / 100)} ${f(b.y + y * b.h / 100)}`)); }
    });
    if (flat) return C.slice(1).filter(e => e.parentNode === c).map(e => e.outerHTML).join('').replace(/ xmlns="[^"]*"/g, '');
    c.setAttribute('x', f(b.x)); c.setAttribute('y', f(b.y)); c.setAttribute('width', f(b.w)); c.setAttribute('height', f(b.h));
    return c.outerHTML.replace(/ xmlns="[^"]*"/g, '');
  }
  function walk(el) {
    if (el.nodeType === 3) return textNode(el, getComputedStyle(el.parentElement));
    if (el.nodeType !== 1) return '';
    const cs = getComputedStyle(el); if (cs.display === 'none' || cs.visibility === 'hidden' || cs.opacity === '0') return '';
    if (el.tagName.toLowerCase() === 'svg') return svgEl(el, cs);
    const turn = cs.rotate !== 'none' ? px(cs.rotate) : 0, was = el.style.rotate; if (turn) el.style.rotate = 'none';
    const b = box(el.getBoundingClientRect()), r = radii(cs, b), clipText = cs.webkitBackgroundClip === 'text'; let o = '';
    if (b.w > 0 && b.h > 0 && cs.display !== 'inline' || col(cs.backgroundColor)[1]) {
      o += shadows(cs, b, r);
      if (cs.outlineStyle === 'solid') { const w = px(cs.outlineWidth); o += shape({ x: b.x - w, y: b.y - w, w: b.w + 2 * w, h: b.h + 2 * w }, r.map(x => x ? x + w : 0), paint('fill', cs.outlineColor)); }
      if (col(cs.backgroundColor)[1]) o += shape(b, r, paint('fill', cs.backgroundColor));
      if (cs.backgroundImage !== 'none' && !clipText) { const g = gradient(cs.backgroundImage, b); if (g) o += shape(b, r, `fill="${g}"`); }
    }
    if (el.tagName === 'IMG') o += `<image href="${esc(el.src)}" x="${f(b.x)}" y="${f(b.y)}" width="${f(b.w)}" height="${f(b.h)}" preserveAspectRatio="xMidYMid slice"/>`;
    let inner = '';
    if (/^(INPUT|TEXTAREA)$/.test(el.tagName)) { const s = el.value || el.placeholder; if (s && !/checkbox|radio/.test(el.type)) { const { up, dn } = font(cs), c = el.value ? cs : { ...pick(cs), color: getComputedStyle(el, '::placeholder').color }; inner = text(el.type === 'password' && el.value ? '•'.repeat(s.length) : s, b.x, el.tagName === 'INPUT' ? b.y + (b.h - up - dn) / 2 + up : b.y + up + 2, c); } }
    else for (const n of el.childNodes) inner += walk(n);
    if (inner && el !== root && (cs.overflowX !== 'visible' || cs.overflowY !== 'visible') && cs.textOverflow !== 'ellipsis') { const n = uid('c'); defs.push(`<clipPath id="${n}">${shape(b, r, '')}</clipPath>`); inner = `<g clip-path="url(#${n})">${inner}</g>`; }
    o += inner;
    const S = ['Top', 'Right', 'Bottom', 'Left'].map(s => cs[`border${s}Style`] === 'none' ? 0 : px(cs[`border${s}Width`])), cc = ['Top', 'Right', 'Bottom', 'Left'].map(s => cs[`border${s}Color`]);
    if (S[0] && S.every(w => w === S[0]) && cc.every(c => c === cc[0])) { const w = S[0]; o += shape({ x: b.x + w / 2, y: b.y + w / 2, w: b.w - w, h: b.h - w }, r.map(x => Math.max(0, x - w / 2)), `fill="none" ${paint('stroke', cc[0])} stroke-width="${w}"${cs.borderTopStyle === 'dashed' ? ' stroke-dasharray="4 4"' : ''}`); }
    else S.forEach((w, i) => { if (w && col(cc[i])[1]) o += shape(i === 0 ? { ...b, h: w } : i === 1 ? { ...b, x: b.x + b.w - w, w } : i === 2 ? { ...b, y: b.y + b.h - w, h: w } : { ...b, w }, [0, 0, 0, 0], paint('fill', cc[i])); });
    if (turn) { el.style.rotate = was; o = `<g transform="rotate(${turn} ${f(b.x + b.w / 2)} ${f(b.y + b.h / 2)})">${o}</g>`; }
    return cs.opacity !== '1' && o ? `<g opacity="${cs.opacity}">${o}</g>` : o;
  }
  const pick = c => Object.fromEntries(['fontFamily', 'fontSize', 'fontWeight', 'fontStyle', 'letterSpacing', 'textTransform', 'textDecorationLine', 'backgroundImage'].map(p => [p, c[p]]));
  const W = f(R0.width / k), H = f(R0.height / k), body = walk(root);
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}"><defs>${defs.join('')}<clipPath id="${id}p"><rect width="${W}" height="${H}"/></clipPath></defs><g clip-path="url(#${id}p)">${body}</g></svg>`;
}
