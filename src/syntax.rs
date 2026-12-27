//! Lines, indentation and words.
use crate::util::*;
use bumpalo::{collections::Vec as BVec, Bump};

#[derive(Clone, Copy, Debug)]
pub struct Node<'a> { pub raw: &'a str, pub line: u32, pub kids: &'a [Node<'a>], /// holds `$1` or `slot` somewhere, so a component has to fill it in
    pub vary: bool }

/// Indentation -> tree. Components and classes defined inside a screen move to the top.
pub fn parse<'a>(src: &'a str, a: &'a Bump) -> BVec<'a, Node<'a>> {
    let mut l: BVec<(u32, u32, &str)> = BVec::with_capacity_in(src.len() / 24 + 4, a);
    for (i, s) in src.split('\n').enumerate() {
        let b = s.as_bytes(); let ind = b.iter().take_while(|c| **c == b' ').count(); let raw = trim(&s[ind..]); if raw.is_empty() || raw.starts_with("//") { continue; }
        let ind = if matches!(b[ind], b'\t' | 128..) { s[..raw.as_ptr() as usize - s.as_ptr() as usize].chars().count() } else { ind }; l.push((ind as u32, i as u32 + 1, raw));
    }
    fn kids<'a>(l: &[(u32, u32, &'a str)], i: &mut usize, above: i64, deep: u32, up: &mut BVec<'a, Node<'a>>, verbatim: bool, a: &'a Bump) -> &'a [Node<'a>] {
        let mut o = BVec::new_in(a);
        while let Some(&(ind, line, raw)) = l.get(*i) {
            if ind as i64 <= above { break; }
            *i += 1; let k = if deep < 200 { kids(l, i, ind as i64, deep + 1, up, verbatim || matches!(raw.split([' ', '.', ':']).next(), Some("code" | "pre" | "css" | "html")), a) } else { &[] };
            let n = Node { raw, line, kids: k, vary: raw.contains('$') || raw == "slot" || k.iter().any(|k| k.vary) };
            if deep > 0 && !verbatim && (raw.starts_with("def ") && !k.is_empty() || raw.starts_with('.') && style_line(raw).is_some()) { up.push(n); } else { o.push(n); }
        }
        o.into_bump_slice()
    }
    let mut up = BVec::new_in(a); let top = kids(&l, &mut 0, -1, 0, &mut up, false, a); up.extend_from_slice(top); up
}
pub fn has_slot(n: &Node) -> bool { n.raw == "slot" || n.vary && n.kids.iter().any(has_slot) }

/// The words before `: `, in runs separated by ` > `, and the text after it.
#[derive(Clone)]
pub struct Head<'a> { pub words: BVec<'a, &'a str>, ends: BVec<'a, u16>, pub text: Option<&'a str> }
impl<'a> Head<'a> {
    pub fn of(words: BVec<'a, &'a str>, text: Option<&'a str>) -> Self { let ends = BVec::new_in(words.bump()); Head { words, ends, text } }
    pub fn segs(&self) -> usize { self.ends.len() + 1 }
    pub fn seg(&self, i: usize) -> &[&'a str] { let s = if i == 0 { 0 } else { self.ends[i - 1] as usize }; &self.words[s..self.ends.get(i).map_or(self.words.len(), |e| *e as usize)] }
    pub fn first(&self) -> &'a str { self.seg(0).first().copied().unwrap_or("") }
    pub fn only_first(&mut self) { let n = self.seg(0).len(); self.words.truncate(n); self.ends.clear(); self.text = None; }
    pub fn insert(&mut self, at: usize, add: impl Iterator<Item = &'a str>) { let mut n = 0; for (i, w) in add.enumerate() { self.words.insert(at + i, w); n += 1; } for e in self.ends.iter_mut() { *e += n; } }
}
/// "btn sm c-pri: Save". Quotes and parens protect spaces.
pub fn head<'a>(raw: &'a str, a: &'a Bump) -> Head<'a> {
    let b = raw.as_bytes(); let mut h = Head { words: BVec::with_capacity_in(8, a), ends: BVec::new_in(a), text: None }; let (mut from, mut q, mut d) = (0, false, 0i32); let mut i = 0;
    let push = |h: &mut Head<'a>, from: usize, i: usize| if i > from { if b[from] == b'>' && i == from + 1 { if h.words.len() > h.ends.last().map_or(0, |e| *e as usize) { h.ends.push(h.words.len() as u16); } } else { h.words.push(&raw[from..i]); } };
    while i < b.len() {
        match b[i] {
            b'"' => q = !q, b'(' if !q => d += 1, b')' if !q => d -= 1,
            b' ' if !q && d <= 0 => { push(&mut h, from, i); from = i + 1; }
            b':' if !q && d <= 0 && b.get(i + 1).is_none_or(|c| *c == b' ') => { push(&mut h, from, i); h.text = Some(trim(&raw[i + 1..])); from = b.len(); break; }
            _ => {}
        }
        i += 1;
    }
    if h.text.is_none() { push(&mut h, from, b.len()); }
    if h.ends.last() == Some(&(h.words.len() as u16)) { h.ends.pop(); }
    h
}
/// Split on | outside {...}; \| stays.
pub fn parts<'a>(t: &'a str, a: &'a Bump) -> BVec<'a, &'a str> {
    let mut o = BVec::with_capacity_in(4, a); let b = t.as_bytes(); let (mut from, mut d, mut i) = (0, 0i32, 0);
    while i < b.len() { match b[i] { b'\\' => i += 1, b'{' => d += 1, b'}' => d -= 1, b'|' if d <= 0 => { o.push(trim(&t[from..i])); from = i + 1; } _ => {} } i += 1; }
    o.push(trim(&t[from..])); o
}
fn offset(raw: &str, w: &str) -> usize { w.as_ptr() as usize - raw.as_ptr() as usize }
/// `raw` from this word on. The word has to be borrowed from it.
pub fn rest<'a>(raw: &'a str, w: &str) -> Option<&'a str> { raw.as_bytes().as_ptr_range().contains(&w.as_ptr()).then(|| from(raw, w)) }
pub fn from<'a>(raw: &'a str, w: &str) -> &'a str { &raw[offset(raw, w)..] }
pub fn span<'a>(raw: &'a str, s: &[&str]) -> &'a str { match (s.first(), s.last()) { (Some(f), Some(l)) => &raw[offset(raw, f)..offset(raw, l) + l.len()], _ => "" } }

pub fn heading(r: &str) -> Option<(usize, &str)> { let n = r.bytes().take_while(|b| *b == b'#').count(); ((1..=6).contains(&n) && r.as_bytes().get(n) == Some(&b' ')).then(|| (n, &r[n + 1..])) }
/// "# x" or "- x"
pub fn is_mark(r: &str) -> bool { r.starts_with("- ") || { let n = r.bytes().take_while(|b| *b == b'#').count(); n > 0 && r.as_bytes().get(n) == Some(&b' ') } }
/// A line that is text or a mark, not tag + words.
pub fn is_literal(r: &str) -> bool { match r.as_bytes() { [b'#', ..] => heading(r).is_some(), [b'-', b' ', ..] | [b'{', ..] | [b'`', ..] | [b'*', b'*', ..] => true, _ => r == "---" } }
/// "card*3" -> ("card", Some(3)); "card*" -> ("card", None)
pub fn star(w: &str) -> Option<(&str, Option<usize>)> {
    let t = w.trim_end_matches(|c: char| c.is_ascii_digit()); let n = &w[t.len()..]; let t = t.strip_suffix('*')?;
    all(t, |b| word_byte(b) || matches!(b, b'.' | b'#' | b'/' | b'-')).then(|| (t, (!n.is_empty()).then(|| n.parse().unwrap_or(usize::MAX))))
}
/// "{plus}" or "{plus 18}": a button holding this is square.
pub fn is_icon(t: &str) -> bool { t.strip_prefix('{').and_then(|t| t.strip_suffix('}')).is_some_and(|t| t.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-') && !t.contains([':', '}'])) }
/// ".name = props"
pub fn style_line(r: &str) -> Option<(&str, &str)> {
    let i = r.find('=')?; let (l, v) = (&r[..i], &r[i + 1..]); let k = l.strip_suffix(char::is_whitespace)?; let v = v.strip_prefix(char::is_whitespace)?; let n = k.strip_prefix('.').unwrap_or(k);
    (n.starts_with(|c: char| c.is_ascii_alphabetic()) && n.bytes().all(|b| word_byte(b) || b == b'-') && !v.is_empty()).then_some((k, v))
}
pub fn raw_text(o: &mut String, k: &Node, d: usize) { for _ in 0..d { o.push(' '); } o.push_str(k.raw); for x in k.kids { o.push('\n'); raw_text(o, x, d + 2); } }

/// Apply an AI edit reply: "@@ 4-6" replaces lines 4 to 6 with what follows, "@@ 4+" inserts after 4. No hunks = whole new document.
pub fn patch(src: &str, reply: &str) -> String {
    let reply = reply.replace('\r', ""); let mut r = reply.as_str();
    if let Some(x) = r.trim_start().strip_prefix("```") { r = x.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '_'); r = r.strip_prefix('\n').unwrap_or(r); }
    if let Some(x) = r.trim_end().strip_suffix("```") { r = x.strip_suffix('\n').unwrap_or(x); }
    struct Hunk<'a> { a: usize, b: usize, ins: bool, t: Vec<&'a str> }
    let parse = |l: &str| -> Option<(usize, usize, bool)> { let s = l.strip_prefix("@@")?; let s = s.strip_prefix(' ').unwrap_or(s).trim_end(); if let Some(n) = s.strip_suffix('+') { let n = digits(n).then(|| n.parse().ok())??; return Some((n, n, true)); } let (a, b) = s.split_once('-').unwrap_or((s, s)); if !digits(a) || !digits(b) { return None; } Some((a.parse().ok()?, b.parse().ok()?, false)) };
    let mut hs: Vec<Hunk> = vec![];
    for l in r.split('\n') { if let Some((a, b, ins)) = parse(l) { hs.push(Hunk { a, b, ins, t: vec![] }); } else if let Some(h) = hs.last_mut() { h.t.push(l); } }
    if hs.is_empty() { return format!("{}\n", r.trim()); }
    for h in &mut hs { while h.t.last().is_some_and(|l| l.trim().is_empty()) { h.t.pop(); } }
    let mut l: Vec<&str> = src.strip_suffix('\n').unwrap_or(src).split('\n').collect();
    let mut ix: Vec<usize> = (0..hs.len()).collect(); ix.sort_by_key(|i| std::cmp::Reverse((hs[*i].a, *i)));
    for i in ix { let h = &hs[i]; let n = l.len(); let (s, e) = if h.ins { (h.a.min(n), h.a.min(n)) } else { let s = h.a.max(1).min(n + 1) - 1; (s, h.b.min(n).max(s)) }; l.splice(s..e, h.t.iter().copied()); }
    format!("{}\n", l.join("\n"))
}
/// Rough token count without a tokenizer (compare bench/tokens.mjs).
pub fn estimate_tokens(s: &str) -> usize {
    let b = s.as_bytes(); let (mut i, mut n) = (0, 0); let run = |i: usize, max: usize, f: &dyn Fn(u8) -> bool| b[i..].iter().take(max).take_while(|c| f(**c)).count();
    while i < b.len() { let c = b[i]; i += if c.is_ascii_alphabetic() { run(i, 9, &|c| c.is_ascii_alphabetic()) } else if c.is_ascii_digit() { run(i, 3, &|c| c.is_ascii_digit()) } else if c == b'\n' { run(i, usize::MAX, &|c| c.is_ascii_whitespace()) } else if c.is_ascii_whitespace() { i += 1; continue; } else { run(i, usize::MAX, &|c| !c.is_ascii_alphanumeric() && !c.is_ascii_whitespace()) }; n += 1; }
    n
}
