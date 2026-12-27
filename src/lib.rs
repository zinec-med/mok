//! mok: a token-efficient markdown-like language for UI mocks. `compile(source)` -> frames of plain HTML + CSS.
//!
//! How it stays fast: source lines are borrowed, never copied; everything short-lived sits in one arena; each distinct
//! style word is resolved once per document; HTML is streamed into one buffer; long documents are compiled in parallel.
mod draw;
mod icons;
mod palette;
mod props;
mod syntax;
mod tags;
mod util;

pub use syntax::{estimate_tokens, patch};
use bumpalo::{collections::Vec as BVec, Bump};
use props::{Cx, Prop, Rule};
use std::borrow::Cow;
use syntax::{head, parts, Head, Node};
use tags::{icon, Kind, Tag, BANNED, FLEXED, KNOWN, SPLIT, SVG, TEXTY, VOID};
use util::*;

#[derive(Clone)]
pub struct Options { /// Drop scripts, handlers and raw html. On by default.
    pub safe: bool, /// Add data-l="<source line>" to elements.
    pub lines: bool, /// Name of the frame when the source has no `@` line.
    pub name: String }
impl Default for Options { fn default() -> Self { Options { safe: true, lines: false, name: "Mock".into() } } }
#[derive(Debug, Clone, PartialEq)]
pub struct Frame { pub name: String, pub id: String, pub w: f64, pub h: f64, pub dark: bool, pub line: u32, pub html: String }
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Problem { pub line: u32, pub msg: String }
#[derive(Debug, Clone)]
pub struct Output { pub frames: Vec<Frame>, pub css: String, pub fonts: Vec<String>, pub errors: Vec<Problem> }

const BASE: &str = include_str!("base.css");
/// Frames per parallel chunk. Fixed, so output never depends on the machine.
const CHUNK: usize = 8;

struct Def<'a> { kids: &'a [Node<'a>], slot: bool }
struct Shared<'a> { opts: &'a Options, tokens: Vec<&'a str>, defs: Map<&'a str, Def<'a>>, styles: Vec<(&'a str, &'a str, u32)>, limit: usize }
#[derive(Clone, Copy)]
struct Ctx { svg: bool, inline: bool, depth: u32 }
#[derive(Clone, Copy)]
enum Cls<'a> { Is(&'a str), User(&'a str) }
struct Read<'w> { cls: BVec<'w, Cls<'w>>, attrs: BVec<'w, (&'w str, &'w str)>, list: BVec<'w, &'w Rule<'w>>, rest: BVec<'w, &'w str>, num: Option<f64>, on: bool, disabled: bool, go: &'w str }
impl<'w> Read<'w> {
    fn has(&self, c: &str) -> bool { self.cls.iter().any(|x| matches!(x, Cls::Is(y) if *y == c)) }
    fn attr(&self, k: &str) -> Option<&'w str> { self.attrs.iter().find(|a| a.0 == k).map(|a| a.1) }
}

thread_local! { static OUT: std::cell::Cell<String> = const { std::cell::Cell::new(String::new()) }; static POOL: std::cell::RefCell<Vec<Bump>> = const { std::cell::RefCell::new(Vec::new()) }; }
/// Run with an arena this thread has used before, so compiling again does not go back to the system for memory.
fn with_arena<R>(f: impl FnOnce(&Bump) -> R) -> R {
    let mut a = POOL.with(|p| p.borrow_mut().pop()).unwrap_or_else(|| Bump::with_capacity(128 << 10)); let r = f(&a); a.reset();
    if a.allocated_bytes() < 8 << 20 { POOL.with(|p| p.borrow_mut().push(a)); } r
}

/// Compiles a run of frames. One per thread.
struct Worker<'w> {
    sh: &'w Shared<'w>, a: &'w Bump, out: String, words: Map<&'w str, Prop<'w>>, tags: Map<&'w str, Tag>, sets: Map<&'w [usize], u32>, css: String, prefix: String,
    errors: Vec<Problem>, fonts: Vec<&'w str>, raw_css: String, mono: bool, count: usize,
}

const FLEX_COL: Rule = Rule { decls: &[("display", "flex"), ("flex-direction", "column")], sel: None, at: None, dark: false, sets: 0, font: None, mono: false };
const FLEX_ROW: Rule = Rule { decls: &[("display", "flex"), ("flex-direction", "row")], ..FLEX_COL };
const INLINE_COL: Rule = Rule { decls: &[("display", "inline-flex"), ("flex-direction", "column")], ..FLEX_COL };
const INLINE_ROW: Rule = Rule { decls: &[("display", "inline-flex"), ("flex-direction", "row")], ..FLEX_COL };
static AUTO: [Rule; 4] = [FLEX_ROW, FLEX_COL, INLINE_ROW, INLINE_COL];

/// Rules as CSS for one selector. Same scope merges, a later value wins, wide-to-narrow queries come last.
fn rule_text(o: &mut String, sel: &str, list: &[&Rule]) {
    let put = |o: &mut String, r: &Rule, d: &[props::Decl]| {
        if let Some((max, px)) = r.at { o.push_str(if max { "@container (max-width:" } else { "@container (min-width:" }); int(o, px as u64); o.push_str("px){"); }
        if r.dark { o.push_str(".dark "); }
        match r.sel { None => o.push_str(sel), Some(s) => for (i, p) in s.split('&').enumerate() { if i > 0 { o.push_str(sel); } o.push_str(p); } }
        o.push('{'); for (i, (p, v)) in d.iter().enumerate() { if i > 0 { o.push(';'); } o.push_str(p); o.push(':'); o.push_str(v); }
        o.push('}'); if r.at.is_some() { o.push('}'); }
    };
    if list.iter().all(|r| r.at.is_none() && r.sel.is_none() && !r.dark) { // the usual case: one plain block
        o.push_str(sel); o.push('{'); let mut first = true;
        for (i, r) in list.iter().enumerate() { for (p, v) in r.decls { if list[i + 1..].iter().any(|r| r.decls.iter().any(|d| d.0 == *p)) { continue; } if !first { o.push(';'); } first = false; o.push_str(p); o.push(':'); o.push_str(v); } }
        return o.push('}');
    }
    let mut g: Vec<(&Rule, Vec<props::Decl>)> = Vec::new();
    for r in list {
        let i = g.iter().position(|(x, _)| x.at == r.at && x.dark == r.dark && x.sel.unwrap_or("&") == r.sel.unwrap_or("&")).unwrap_or_else(|| { g.push((r, Vec::with_capacity(8))); g.len() - 1 });
        let d = &mut g[i].1; for (p, v) in r.decls { if let Some(j) = d.iter().position(|x| x.0 == *p) { d.remove(j); } d.push((p, v)); }
    }
    g.sort_by_key(|(r, _)| match r.at { None => -1, Some((true, px)) => 1_000_000 - px as i64, Some((false, px)) => px as i64 });
    for (i, (r, d)) in g.iter().enumerate() { if i > 0 { o.push('\n'); } put(o, r, d); }
}

impl<'w> Worker<'w> {
    fn new(sh: &'w Shared<'w>, a: &'w Bump, prefix: String) -> Self {
        Worker { sh, a, out: OUT.take(), words: Map::default(), tags: Map::default(), sets: Map::default(), css: String::with_capacity(16 << 10), prefix, errors: vec![], fonts: vec![], raw_css: String::new(), mono: false, count: 0 }
    }
    #[cold]
    fn err(&mut self, line: u32, msg: String) { let p = Problem { line, msg }; if !self.errors.contains(&p) { self.errors.push(p); } }
    fn word(&mut self, w: &'w str, svg: bool) -> Prop<'w> {
        let cx = Cx { a: self.a, tokens: &self.sh.tokens };
        if svg && w.contains('=') { return cx.parse(w, true); }
        if let Some(p) = self.words.get(w) { return *p; }
        let p = cx.parse(w, false); self.words.insert(w, p); p
    }
    fn tag(&mut self, t: &'w str) -> Tag { if let Some(x) = self.tags.get(t) { return *x; } let x = tags::lookup(t); self.tags.insert(t, x); x }
    /// Number of the class holding these rules, 0 for none.
    fn style(&mut self, list: &[&'w Rule<'w>]) -> u32 {
        if list.is_empty() { return 0; }
        let key = self.a.alloc_slice_fill_iter(list.iter().map(|r| *r as *const Rule as usize));
        if let Some(n) = self.sets.get(&*key) { return *n; }
        let n = self.sets.len() as u32 + 1; if n > 1 { self.css.push('\n'); } if list.iter().any(|r| r.mono) { self.mono = true; }
        let mut sel = [0u8; 24]; let sel = { let p = self.prefix.as_bytes(); let mut b = [0u8; 10]; let (mut i, mut x) = (10, n); while x > 0 { i -= 1; b[i] = b'0' + (x % 10) as u8; x /= 10; } sel[0] = b'.'; sel[1..=p.len()].copy_from_slice(p); let e = 1 + p.len() + 10 - i; sel[1 + p.len()..e].copy_from_slice(&b[i..]); std::str::from_utf8(&sel[..e]).unwrap() };
        rule_text(&mut self.css, sel, list);
        self.sets.insert(key, n); n
    }

    // ---- writing tags
    fn class(&mut self, any: &mut bool, c: &str) { if c.is_empty() { return; } self.out.push_str(if *any { " " } else { " class=\"" }); *any = true; self.out.push_str(c); }
    /// `<tag class="..." data-l="..">` up to, not including, the attributes.
    fn open(&mut self, tag: &str, fixed: &[&str], o: Option<&Read<'w>>, line: u32) { let list = o.map_or(&[][..], |o| &o.list); let n = self.style(list); self.open_n(tag, fixed, o, n, line) }
    fn open_n(&mut self, tag: &str, fixed: &[&str], o: Option<&Read<'w>>, n: u32, line: u32) {
        self.out.push('<'); self.out.push_str(tag); let mut any = false; for c in fixed { self.class(&mut any, c); }
        if let Some(o) = o {
            if !o.go.is_empty() { self.class(&mut any, "go"); }
            for c in &o.cls { match c { Cls::Is(c) => self.class(&mut any, c), Cls::User(c) => { self.class(&mut any, "u-"); self.out.push_str(c); } } }
        }
        if n > 0 { self.class(&mut any, "e"); self.out.pop(); self.out.push_str(&self.prefix); int(&mut self.out, n as u64); }
        if any { self.out.push('"'); }
        self.line(line);
    }
    fn line(&mut self, line: u32) { if line > 0 && self.sh.opts.lines { self.out.push_str(" data-l=\""); int(&mut self.out, line as u64); self.out.push('"'); } }
    fn close(&mut self, tag: &str) { self.out.push_str("</"); self.out.push_str(tag); self.out.push('>'); }
    fn go(&mut self, to: &str) { self.out.push_str(" data-go=\""); slug(&mut self.out, to); self.out.push('"'); }
    fn attrs(&mut self, o: &Read<'w>, svg: bool) {
        for (k, v) in &o.attrs {
            if *k == "val" || *k == "x" && !svg { continue; }
            if self.sh.opts.safe && !safe_attr(k, v) { continue; }
            self.out.push(' '); self.out.push_str(k); self.out.push_str("=\"");
            if svg && v.contains('_') { esc(&mut self.out, &v.replace('_', " ")) } else { esc(&mut self.out, v) }
            self.out.push('"');
        }
        if !o.go.is_empty() { self.go(o.go); }
        if o.disabled { self.out.push_str(" disabled"); }
    }

    /// Resolve the words after a tag.
    fn read(&mut self, words: &[&'w str], mods: &'static [&'static str], line: u32, svg: bool, recover: bool) -> Read<'w> {
        let a = self.a; let mut o = Read { cls: BVec::new_in(a), attrs: BVec::new_in(a), list: BVec::with_capacity_in(words.len() + 1, a), rest: BVec::new_in(a), num: None, on: false, disabled: false, go: "" };
        // `bd2 bd-pri` is one border, `bd2-pri`
        let (thick, tint) = (|w: &&&str| w.len() > 2 && w.strip_prefix("bd").is_some_and(digits), |w: &&&str| w.starts_with("bd-") && **w != "bd-none" || w.starts_with("bd#")); let pair = words.iter().find(thick).zip(words.iter().find(tint));
        for &w in words {
            let mut w = w; if let Some((t, c)) = pair { if w == *t { continue; } if w == *c { w = a.alloc_str(&format!("{t}{}", &c[2..])); } }
            if !o.rest.is_empty() { o.rest.push(w); continue; }
            if let Some(m) = mods.iter().find(|m| **m == w) { o.cls.push(Cls::Is(m)); continue; }
            match w { "on" => { o.on = true; continue; } "disabled" => { o.disabled = true; continue; } "required" | "readonly" => continue, _ => {} }
            let b = w.as_bytes();
            if b[0].is_ascii_digit() { let n = w.strip_suffix('%').unwrap_or(w); if decimal(n) { if o.num.is_none() { o.num = n.parse().ok(); } continue; } }
            if let Some(g) = w.strip_prefix("->") { o.go = g; continue; }
            if b[0] == b'.' && b.len() > 1 {
                for c in w[1..].split('.') { if self.sh.styles.iter().any(|s| s.0.strip_prefix('.') == Some(c)) { o.cls.push(Cls::User(c)); } else { self.err(line, format!("class \".{c}\" is not defined")); } } continue;
            }
            match self.word(w, svg) {
                Prop::Rule(r) => { self.note(r); o.list.push(r); }
                Prop::Attr(k, v) => { let v = match plain(v) { Cow::Borrowed(v) => v, Cow::Owned(v) => a.alloc_str(&v) }; match o.attrs.iter_mut().find(|x| x.0 == k) { Some(x) => x.1 = v, None => o.attrs.push((k, v)) } }
                Prop::None if self.sh.styles.iter().any(|s| s.0.strip_prefix('.') == Some(w)) => o.cls.push(Cls::User(w)),
                Prop::None if recover => o.rest.push(w),
                Prop::None => self.err(line, format!("unknown word \"{w}\"")),
            }
        }
        o
    }
    fn note(&mut self, r: &Rule<'w>) { if let Some(f) = r.font { if !self.fonts.contains(&f) { self.fonts.push(f); } } }

    // ---- inline text: {icon}, {tag: x}, **bold**, `code`
    fn inline(&mut self, t: &'w str, line: u32, cx: Ctx) {
        let b = t.as_bytes(); let (mut i, mut from) = (0, 0);
        while i < b.len() {
            let c = b[i]; if !SPECIAL[c as usize] { i += 1; continue; }
            let j = match c {
                b'\\' => { let n = t[i + 1..].chars().next(); self.out.push_str(&t[from..i]); let e = i + 1 + n.map_or(0, char::len_utf8); if n == Some('n') { self.out.push_str("<br>"); } else { esc(&mut self.out, &t[i + 1..e]); } from = e; i = e; continue; }
                b'{' => { let mut d = 1; let mut j = i + 1; while j < b.len() && d > 0 { match b[j] { b'{' => d += 1, b'}' => d -= 1, _ => {} } j += 1; } if d > 0 { i += 1; continue; } j }
                b'*' => match t[i..].strip_prefix("**").and_then(|r| r.as_bytes().windows(2).skip(1).position(|w| w == b"**")) { Some(p) => i + 2 + p + 1 + 2, None => { i += 1; continue; } },
                b'`' => match t[i + 1..].find('`') { Some(p) if p > 0 => i + p + 2, _ => { i += 1; continue; } },
                b'&' => { self.out.push_str(&t[from..i]); self.out.push_str("&amp;"); i += 1; from = i; continue; }
                b'<' => { self.out.push_str(&t[from..i]); self.out.push_str("&lt;"); i += 1; from = i; continue; }
                b'>' => { self.out.push_str(&t[from..i]); self.out.push_str("&gt;"); i += 1; from = i; continue; }
                _ => { self.out.push_str(&t[from..i]); self.out.push_str("&quot;"); i += 1; from = i; continue; }
            };
            self.out.push_str(&t[from..i]);
            match c {
                b'{' => self.embed(trim(&t[i + 1..j - 1]), line, cx),
                b'*' => { self.out.push_str("<b>"); if cx.depth < 60 { self.inline(&t[i + 2..j - 2], line, Ctx { depth: cx.depth + 1, ..cx }); } self.out.push_str("</b>"); }
                _ => { self.mono = true; self.out.push_str("<code>"); esc(&mut self.out, &t[i + 1..j - 1]); self.out.push_str("</code>"); }
            }
            i = j; from = j;
        }
        self.out.push_str(&t[from..]);
    }
    fn embed(&mut self, s: &'w str, line: u32, cx: Ctx) {
        if s.is_empty() { return; }
        let h = head(s, self.a); let w = h.first();
        if h.text.is_none() { if let Some(svg) = icon(w) { if !self.sh.defs.contains_key(w) { return self.icon_svg(svg, &h.seg(0)[1..], line, cx.svg, false); } } }
        if h.text.is_none() && !w.starts_with(|c: char| c.is_ascii_alphabetic() || matches!(c, '.' | '-' | '@' | '<')) && !cx.svg { return self.inline(s, line, Ctx { depth: cx.depth + 1, ..cx }); } // just text in braces
        self.expand(Node { raw: s, line, kids: &[], vary: false }, Some(h), cx.depth + 1, &mut |me, n, h| me.node(n, h, Ctx { inline: true, depth: cx.depth + 1, ..cx }));
    }
    fn icon(&mut self, name: &'w str, words: &[&'w str], line: u32, svg: bool, solo: bool) {
        let i = icon(name).unwrap_or_else(|| { self.err(line, format!("unknown icon \"{name}\"")); icon("square-dashed").unwrap() }); self.icon_svg(i, words, line, svg, solo)
    }
    fn icon_svg(&mut self, body: &str, words: &[&'w str], line: u32, svg: bool, solo: bool) {
        let mut o = self.read(words, &[], line, svg, false);
        if let Some(n) = o.num.filter(|n| *n != 0.0) { let mut s = String::from("s"); num(&mut s, n); let r = self.intern(&s); o.list.insert(0, r); }
        self.open("svg", &["i", if solo { "solo" } else { "" }], Some(&o), if solo { line } else { 0 }); self.out.push_str(" viewBox=\"0 0 24 24\""); self.attrs(&o, svg); self.out.push('>'); self.out.push_str(body); self.out.push_str("</svg>");
    }
    /// The rule for a word built here rather than typed, shared like any other.
    fn intern(&mut self, w: &str) -> &'w Rule<'w> { let w = match self.words.get_key_value(w) { Some((k, _)) => *k, None => self.a.alloc_str(w) }; match self.word(w, false) { Prop::Rule(r) => r, _ => unreachable!() } }
    fn made(&mut self, key: String, d: impl FnOnce(&'w Bump) -> &'w [props::Decl<'w>]) -> &'w Rule<'w> {
        if let Some(Prop::Rule(r)) = self.words.get(key.as_str()) { return r; }
        let r = Cx { a: self.a, tokens: &[] }.build(d(self.a), None, None, false); self.words.insert(self.a.alloc_str(&key), Prop::Rule(r)); r
    }
    /// "*{home} Home ->Dash": whether it is the active one, its link, its text
    fn item(t: &'w str) -> (bool, &'w str, &'w str) { let on = t.starts_with('*') && !t.starts_with("**"); let (t, go) = link(if on { trim(&t[1..]) } else { t }); (on, go, t) }

    // ---- components and loops
    fn subst(&self, n: &Node<'w>, args: &[&'w str], slot: &'w [Node<'w>], line: u32, out: &mut BVec<'w, Node<'w>>) {
        if n.raw == "slot" { out.extend_from_slice(slot); return; }
        let line = if line > 0 { line } else { n.line };
        if !n.vary { out.push(Node { line, ..*n }); return; }
        let mut raw = n.raw;
        if raw.contains('$') {
            let b = raw.as_bytes(); let mut s = bumpalo::collections::String::with_capacity_in(raw.len() + 24, self.a); let (mut from, mut miss) = (0, false);
            for i in 0..b.len().saturating_sub(1) {
                if b[i] != b'$' || !matches!(b[i + 1], b'1'..=b'9') || b.get(i + 2).is_some_and(|c| c.is_ascii_digit() || matches!(c, b'.' | b',')) { continue; }
                s.push_str(&raw[from..i]); from = i + 2;
                match args.get((b[i + 1] - b'1') as usize).filter(|a| !a.is_empty()) { Some(a) => s.push_str(a), None => { s.push('\0'); miss = true; } }
            }
            s.push_str(&raw[from..]); raw = s.into_bump_str();
            if miss { // drop the words and text a missing argument leaves empty
                let h = head(raw, self.a); let text = h.text.map(|t| t.replace('\0', "")); let tx = text.as_deref().map(trim);
                if tx == Some("") && n.kids.is_empty() { return; }
                let r = if syntax::is_mark(raw) { raw.replace('\0', "") } else {
                    let mut r = String::new(); for i in 0..h.segs() { if i > 0 { r.push_str(" > "); } let mut any = false; for w in h.seg(i) { if !w.contains('\0') { if any { r.push(' '); } any = true; r.push_str(w); } } }
                    if let Some(t) = tx { r.push_str(": "); r.push_str(t); } r };
                let e = r.trim_end(); if e == "-" || !e.is_empty() && e.bytes().all(|c| c == b'#') { return; }
                raw = self.a.alloc_str(&r);
            }
        }
        let mut kids = BVec::with_capacity_in(n.kids.len(), self.a); for k in n.kids { self.subst(k, args, slot, 0, &mut kids); }
        out.push(Node { raw, line, kids: kids.into_bump_slice(), vary: false });
    }
    /// Unfold `a > b`, `tag*`, `tag*3` and components, handing over plain lines one by one.
    fn expand(&mut self, n: Node<'w>, h: Option<Head<'w>>, depth: u32, f: &mut dyn FnMut(&mut Self, Node<'w>, Option<Head<'w>>)) {
        self.count += 1;
        if depth > 40 || self.count > self.sh.limit { return self.err(n.line, "component nests itself".into()); }
        if h.is_none() && syntax::is_literal(n.raw) { return f(self, n, None); }
        let a = self.a; let mut n = n; let mut h = h.unwrap_or_else(|| head(n.raw, a));
        if h.segs() > 1 {
            let mut kids = n.kids; let last = h.segs() - 1;
            for i in (1..=last).rev() { let s = h.seg(i); if s.is_empty() { continue; } let raw = if i == last { syntax::from(n.raw, s[0]) } else { syntax::span(n.raw, s) }; kids = a.alloc_slice_copy(&[Node { raw, line: n.line, kids, vary: false }]); }
            n.kids = kids; n.raw = syntax::span(n.raw, h.seg(0)); h.only_first();
        }
        let first = h.first();
        if let Some((t, times)) = syntax::star(first) {
            let safe = !t.starts_with(['#', '-']) && !n.raw.contains(['"', '(']);
            let mut words = h.words.clone(); words[0] = t;
            let mut one = |me: &mut Self, text: Option<&'w str>, line: u32, kids: &'w [Node<'w>]| {
                if safe { return me.expand(Node { raw: n.raw, line, kids, vary: false }, Some(Head::of(words.clone(), text.map(trim))), depth + 1, f); }
                let mut r = words.join(" "); if let Some(t) = text { r.push_str(": "); r.push_str(t); } me.expand(Node { raw: a.alloc_str(&r), line, kids, vary: false }, None, depth + 1, f);
            };
            if let Some(times) = times { for _ in 0..times.min(500) { one(self, h.text, n.line, n.kids); } }
            else if !n.kids.is_empty() { for k in n.kids { one(self, Some(k.raw), k.line, k.kids); } }
            else { for t in parts(h.text.unwrap_or(""), a) { one(self, Some(t), n.line, &[]); } }
            return;
        }
        let name = first.split('.').next().unwrap_or(""); let sh = self.sh;
        let Some(def) = sh.defs.get(name) else { return f(self, n, Some(h)) };
        if h.text.is_none() && h.words.len() > 1 && def.kids.iter().any(|k| k.vary) { // `stat Revenue | $48k`: arguments without the colon
            let w = h.words[1]; let prop = w.starts_with('.') || w.starts_with("->") || !matches!(self.word(w, false), Prop::None);
            if !prop || h.words.contains(&"|") { if let Some(t) = syntax::rest(n.raw, w) { h.text = Some(t); h.words.truncate(1); } }
        }
        if let Some(t) = h.text { let (l, go) = link(t); if !go.is_empty() && !l.is_empty() && !l.ends_with('|') { h.text = Some(l); h.words.push(&t[t.len() - go.len() - 2..]); } } // `Ramen | $14 ->Dish` links the whole component
        let args = h.text.filter(|t| !t.is_empty()).map(|t| parts(t, a)); let args = args.as_deref().unwrap_or(&[]);
        let mut body = BVec::with_capacity_in(def.kids.len(), a); for (i, k) in def.kids.iter().enumerate() { self.subst(k, args, n.kids, if i == 0 { n.line } else { 0 }, &mut body); }
        let cls = &first[name.len()..]; let extra = h.words.len() > 1 || !cls.is_empty(); let mut root = None;
        if let Some(b) = body.first_mut() {
            if extra {
                let mut x = head(b.raw, a); let at = x.seg(0).len(); let add = h.words[1..].iter().copied(); let add = (!cls.is_empty()).then_some(cls).into_iter().chain(add); x.insert(at, add);
                if x.segs() == 1 && x.text.is_some() && !syntax::is_literal(b.raw) { root = Some(x); }
                else { let mut r = String::new(); for i in 0..x.segs() { if i > 0 { r.push_str(" > "); } r.push_str(&x.seg(i).join(" ")); } if let Some(t) = x.text { r.push_str(": "); r.push_str(t); } b.raw = a.alloc_str(&r); }
            }
            if !def.slot && !n.kids.is_empty() { let mut k = BVec::from_iter_in(b.kids.iter().copied(), a); k.extend_from_slice(n.kids); b.kids = k.into_bump_slice(); }
        }
        for b in body { let r = root.take(); self.expand(b, r, depth + 1, f); }
    }
    fn children(&mut self, kids: &'w [Node<'w>], cx: Ctx) {
        let mut ul = false;
        for k in kids {
            self.expand(*k, None, cx.depth, &mut |me, n, h| {
                let li = n.raw.starts_with("- "); if li != ul { me.out.push_str(if li { "<ul>" } else { "</ul>" }); ul = li; }
                me.node(n, h, cx);
            });
        }
        if ul { self.out.push_str("</ul>"); }
    }

    // ---- one element
    fn node(&mut self, n: Node<'w>, h: Option<Head<'w>>, cx: Ctx) {
        let Node { raw, line, kids, .. } = n; if cx.depth > 60 { return; }
        let sub = Ctx { depth: cx.depth + 1, inline: false, ..cx };
        let h = match h { Some(h) => h, None => {
            if let Some((k, t)) = syntax::heading(raw) { let tag = ["h1", "h2", "h3", "h4", "h5", "h6"][k - 1]; self.open(tag, &[], None, line); self.out.push('>'); self.inline(t, line, sub); return self.close(tag); }
            if raw == "---" { return self.out.push_str("<hr>"); }
            if let Some(t) = raw.strip_prefix("- ") { self.open("li", &[], None, line); self.out.push('>'); self.inline(t, line, sub); self.children(kids, sub); return self.out.push_str("</li>"); }
            if syntax::is_literal(raw) { Head::of(BVec::new_in(self.a), Some(raw)) } else { head(raw, self.a) } } };
        let ws = h.words; let mut text = h.text; let w0 = ws.first().copied().unwrap_or(""); let (mut tag, cl) = w0.split_once('.').map_or((w0, None), |(t, _)| (t, Some(&w0[t.len()..])));
        let mut t = self.tag(tag); let known = !tag.is_empty() && (t.is(KNOWN) || cx.svg && t.is(SVG)); let mut own = true; let mut words: BVec<&'w str>;
        if known { words = ws; if let Some(c) = cl { words[0] = c; } else { words.remove(0); } }
        else { // no tag: a prop, class or text comes first
            words = ws; own = false;
            if !w0.is_empty() && !w0.starts_with('.') && !w0.starts_with("->") && !matches!(w0, "on" | "disabled" | "required" | "readonly") && matches!(self.word(w0, cx.svg), Prop::None) {
                own = true;
                if text.is_none() && words.len() > 1 && (w0.as_bytes()[0].is_ascii_uppercase() || w0.starts_with(['"', '\''])) { self.err(line, format!("text needs \": \" in front - \"{}\"", cut(raw, 30))); text = Some(raw); words.clear(); }
                else { self.err(line, format!("unknown tag or style \"{w0}\"")); words.remove(0); }
            }
            tag = if cx.inline { "span" } else { "div" }; t = self.tag(tag);
        }
        let safe = self.sh.opts.safe;
        match t.kind {
            Kind::Css => { let mut s = String::new(); for k in kids { syntax::raw_text(&mut s, k, 0); s.push('\n'); } if kids.is_empty() { s.push('\n'); } self.raw_css.push_str(&s); return; }
            Kind::Html => { if safe { return self.err(line, "raw html blocks are off in safe mode (use --unsafe)".into()); } let mut s = String::new(); for (i, k) in kids.iter().enumerate() { if i > 0 { s.push('\n'); } syntax::raw_text(&mut s, k, 0); } if ["<code", "<pre", "<kbd", "var(--mono)"].iter().any(|x| s.contains(x)) { self.mono = true; } return self.out.push_str(&s); }
            Kind::Icon if !cx.svg => { let (n, r) = words.split_first().map_or(("", &[][..]), |(n, r)| (*n, r)); return self.icon(n, r, line, false, true); }
            _ => {}
        }
        if safe && t.is(BANNED) { return self.err(line, format!("<{tag}> is off in safe mode")); }
        let many = words.len() > 1; let recover = text.is_none() && (t.is(TEXTY) || tag == "div" && many && own);
        let mut o = self.read(&words, t.mods, line, cx.svg, recover);
        if !o.rest.is_empty() { let s = self.a.alloc_str(&o.rest.join(" ")); self.err(line, format!("text needs \": \" in front - \"{}\"", cut(s, 30))); text = Some(s); }
        let (ht, cls0) = (if t.html.is_empty() { tag } else { t.html }, t.class);
        if t.is(tags::MONO) { self.mono = true; }
        if !t.is(FLEXED) && ht != "svg" && !cx.svg {
            let sets = o.list.iter().fold(0, |s, r| s | r.sets);
            if sets & props::DISPLAY == 0 && sets & props::FLEXY != 0 {
                o.list.insert(0, &AUTO[cx.inline as usize * 2 + !kids.is_empty() as usize]);
                if let Some(t) = text.filter(|t| sets & props::GAP == 0 && t.contains(['{', '*', '`'])) { text = Some(self.a.alloc_str(&format!("{{span: {t}}}"))); }
            }
        }
        let text = text.filter(|t| !t.is_empty()); let tcx = Ctx { inline: false, ..sub };
        macro_rules! start { ($tag:expr, $extra:expr, $svg:expr) => {{ self.open($tag, &[cls0, $extra], Some(&o), line); self.attrs(&o, $svg); self.out.push('>'); }}; ($tag:expr) => { start!($tag, "", cx.svg) } }
        macro_rules! body { () => {{ if let Some(t) = text { self.inline(t, line, tcx); } self.children(kids, sub); }} }

        if cx.svg || ht == "svg" { self.open(ht, &[], Some(&Read { go: "", attrs: BVec::new_in(self.a), rest: BVec::new_in(self.a), cls: o.cls.clone(), list: o.list.clone(), ..o }), line); self.attrs(&o, true); self.out.push('>'); if let Some(t) = text { esc(&mut self.out, &plain(t)); } self.children(kids, Ctx { svg: true, ..sub }); return self.close(ht); }
        if t.is(VOID) { self.open(tag, &[], Some(&o), line); self.attrs(&o, false); return self.out.push('>'); }
        match t.kind {
            Kind::Items | Kind::Crumbs => {
                start!(ht); let crumbs = matches!(t.kind, Kind::Crumbs); let ps = text.map(|t| parts(t, self.a)); let ps = ps.as_deref().unwrap_or(&[]);
                let its: BVec<(&'w str, u32)> = BVec::from_iter_in(ps.iter().map(|p| (*p, line)).chain(kids.iter().map(|k| (k.raw, k.line))).filter(|x| !x.0.is_empty()), self.a);
                for (i, &(t, l)) in its.iter().enumerate() {
                    if i > 0 && crumbs { self.icon("chevron-right", &["14"], line, false, false); }
                    if t == "---" { self.out.push_str("<hr style=\"margin:8px 0;padding:0;border-radius:0\">"); continue; }
                    let (on, go, t) = Self::item(t); self.out.push_str("<span"); if on || crumbs && i == its.len() - 1 { self.out.push_str(" class=\"on\""); } self.line(l); if !go.is_empty() { self.go(go); }
                    self.out.push('>'); self.inline(t, l, sub); self.out.push_str("</span>");
                }
            }
            Kind::Table => {
                start!(ht); self.out.push_str("<table>"); let mut right = BVec::new_in(self.a);
                if let Some(t) = text { self.out.push_str("<thead><tr>"); for c in parts(t, self.a) { let r = c.starts_with('>'); right.push(r); self.out.push_str(if r { "<th class=\"ra\">" } else { "<th>" }); self.inline(if r { trim(&c[1..]) } else { c }, line, sub); self.out.push_str("</th>"); } self.out.push_str("</tr></thead>"); }
                self.out.push_str("<tbody>");
                for k in kids {
                    let name = &k.raw[..k.raw.find(|c: char| !c.is_alphanumeric() && c != '-' && c != '_').unwrap_or(k.raw.len())];
                    if k.raw[name.len()..].starts_with(['*', ':']) && self.sh.defs.contains_key(name) { // a component as rows: its body is a `tr`, or cells split by |
                        self.expand(*k, None, cx.depth + 1, &mut |me, n, h| if n.raw == "tr" || n.raw.starts_with("tr ") { me.node(n, h, sub) } else { me.table_row(n.raw, n.line, &right, sub) });
                    } else { self.table_row(k.raw, k.line, &right, sub); }
                }
                self.out.push_str("</tbody></table>");
            }
            Kind::Input | Kind::Select | Kind::Area => return self.field(t.kind, cls0, o, text.unwrap_or(""), line, sub),
            Kind::Check | Kind::Radio | Kind::Switch => {
                start!(ht); self.out.push_str(if matches!(t.kind, Kind::Radio) { "<input type=\"radio\"" } else { "<input type=\"checkbox\"" }); if o.on { self.out.push_str(" checked"); } self.out.push_str("><span class=\"k\">");
                if matches!(t.kind, Kind::Check) { self.out.push_str("<svg class=\"i\" viewBox=\"0 0 24 24\">"); self.out.push_str(icon("check").unwrap()); self.out.push_str("</svg>"); } else { self.out.push_str("<b></b>"); }
                self.out.push_str("</span>"); if let Some(t) = text { self.inline(t, line, tcx); }
            }
            Kind::Progress | Kind::Slider => {
                start!(ht); let v = o.num.unwrap_or(50.0).min(100.0); let s = matches!(t.kind, Kind::Slider); if s { self.out.push_str("<span class=\"progress\">"); }
                self.out.push_str("<b style=\"width:"); num(&mut self.out, v); self.out.push_str("%\"></b>"); if s { self.out.push_str("</span><b style=\"left:"); num(&mut self.out, v); self.out.push_str("%\"></b>"); }
            }
            Kind::Rating => { start!(ht); let v = (o.num.unwrap_or(5.0) + 0.5).floor(); let star = icon("star").unwrap(); for i in 0..5 { self.out.push_str(if (i as f64) < v { "<svg class=\"i\" viewBox=\"0 0 24 24\">" } else { "<svg class=\"i off\" viewBox=\"0 0 24 24\">" }); self.out.push_str(star); self.out.push_str("</svg>"); } if let Some(t) = text { self.inline(t, line, tcx); } }
            Kind::Avatars => {
                start!(ht); let px = o.num.filter(|n| *n != 0.0); let size = |o: &mut String| if let Some(n) = px { o.push_str("width:"); num(o, n); o.push_str("px;height:"); num(o, n); o.push_str("px;font-size:"); num(o, (n * 0.37 + 0.5).floor()); o.push_str("px"); };
                for p in parts(text.unwrap_or(""), self.a) {
                    let p = plain(p); if p.starts_with('+') { self.out.push_str("<span class=\"av more\" style=\""); size(&mut self.out); self.out.push_str("\">"); esc(&mut self.out, &p); }
                    else { self.out.push_str("<span class=\"av\" title=\""); esc(&mut self.out, &p); self.out.push_str("\" style=\"background:"); self.out.push_str(draw::avatar_bg(&p)); if px.is_some() { self.out.push(';'); size(&mut self.out); } self.out.push_str("\">"); draw::initials(&mut self.out, &p); }
                    self.out.push_str("</span>");
                }
            }
            Kind::Avatar => {
                if let Some(n) = o.num.filter(|n| *n != 0.0) { let mut a = String::new(); num(&mut a, n); let r = self.made(format!("\0av{a}"), |b| { let mut f = String::new(); num(&mut f, (n * 0.37 + 0.5).floor()); let w = b.alloc_str(&format!("{a}px")); b.alloc_slice_copy(&[("width", &*w), ("height", &*w), ("font-size", &*b.alloc_str(&format!("{f}px")))]) }); o.list.insert(0, r); }
                match text { Some(t) if t.starts_with('{') => { start!(ht); self.inline(t, line, tcx); } _ => {
                    let name = plain(text.unwrap_or("")); let bg = draw::avatar_bg(&name); let r = self.made(format!("\0bg{bg}"), |b| b.alloc_slice_copy(&[("background-color", bg)])); o.list.insert(0, r);
                    let n = self.style(&o.list); o.list.clear(); let go = std::mem::take(&mut o.go); self.open_n("span", &["av"], Some(&o), n, line); o.go = go;
                    self.out.push_str(" title=\""); esc(&mut self.out, &name); self.out.push('"'); self.attrs(&o, false); self.out.push('>'); if o.attr("src").is_none_or(str::is_empty) { draw::initials(&mut self.out, &name); } } }
            }
            Kind::Img => {
                let alt = plain(text.unwrap_or("")); let real = o.attr("src").is_some_and(|s| !s.is_empty());
                self.open(if real { "img" } else { ht }, &[if real { "" } else { cls0 }], Some(&o), line);
                if real { self.out.push_str(" alt=\""); esc(&mut self.out, &alt); self.out.push('"'); self.attrs(&o, false); return self.out.push('>'); }
                self.attrs(&o, false); self.out.push_str(" role=\"img\" aria-label=\""); esc(&mut self.out, if alt.is_empty() { "image" } else { &alt }); self.out.push_str("\">"); draw::art(&mut self.out, &alt); self.children(kids, sub);
            }
            Kind::Status => { start!(ht); self.out.push_str("<span>"); match text { Some(t) => self.inline(t, line, tcx), None => self.out.push_str("9:41") } self.out.push_str("</span><span>"); for i in ["signal", "wifi", "battery-full"] { self.icon(i, &["17"], line, false, false); } self.out.push_str("</span>"); }
            Kind::Chart => {
                let kind = ["line", "area", "bar", "donut", "spark"].into_iter().find(|k| o.has(k)).unwrap_or("line");
                let xs: Vec<String> = match o.attr("x") { None | Some("") => vec![], Some(x) if x.contains(',') => x.split(',').map(|s| trim(s).replace('_', " ")).collect(), Some(x) => x.split(char::is_whitespace).filter(|s| !s.is_empty()).map(|s| s.replace('_', " ")).collect() };
                let data = draw::series(&plain(text.unwrap_or(""))); if data.is_empty() { return self.err(line, "chart needs numbers after \": \"".into()); } start!(ht); draw::chart(&mut self.out, kind, &data, &xs);
            }
            Kind::Modal => { self.out.push_str("<div class=\"scrim\">"); start!(ht); body!(); self.out.push_str("</div>"); }
            Kind::Code => {
                if kids.is_empty() { start!(ht); if let Some(t) = text { esc(&mut self.out, &plain(t)); } }
                else { o.go = ""; self.open("pre", &[], Some(&o), line); self.out.push('>'); let mut s = String::new(); for (i, k) in kids.iter().enumerate() { if i > 0 { s.push('\n'); } syntax::raw_text(&mut s, k, 0); } esc(&mut self.out, &s); return self.out.push_str("</pre>"); }
            }
            Kind::Btn => { let ico = text.is_some_and(|t| kids.is_empty() && syntax::is_icon(t)); self.open(ht, &[cls0, if ico { "ico" } else { "" }], Some(&o), line); self.attrs(&o, false); self.out.push_str(" type=\"button\">"); body!(); }
            Kind::Spacer => start!(ht),
            _ => {
                if o.on { o.cls.push(Cls::Is("on")); }
                if tag == "row" && kids.iter().any(|k| k.raw.strip_prefix("aside").is_some_and(|r| !r.starts_with(|c: char| c.is_ascii_alphanumeric()))) { o.cls.push(Cls::Is("shell")); } // sidebar + main
                start!(ht);
                match text.filter(|t| t.contains('|') && t_split(t, tag, &self.tags)).map(|t| parts(t, self.a)).filter(|p| p.len() > 1) { // row g20: {flame} 320 kcal | {clock} 25 min
                    Some(ps) => { for p in ps { let (on, go, t) = Self::item(p); self.out.push_str(match (on, go.is_empty()) { (true, true) => "<span class=\"on \">", (true, _) => "<span class=\"on go\"", (_, false) => "<span class=\"go\"", _ => "<span>" }); if !go.is_empty() { self.go(go); self.out.push('>'); } self.inline(t, line, sub); self.out.push_str("</span>"); } self.children(kids, sub); }
                    None => body!(),
                }
            }
        }
        self.close(ht)
    }
    fn table_row(&mut self, raw: &'w str, line: u32, right: &[bool], sub: Ctx) {
        let (t, go) = link(raw); self.out.push_str("<tr"); self.line(line); if !go.is_empty() { self.out.push_str(" class=\"go\""); self.go(go); } self.out.push('>');
        for (i, c) in parts(t, self.a).iter().enumerate() { self.out.push_str(if right.get(i) == Some(&true) { "<td class=\"ra\">" } else { "<td>" }); if self.is_line(c) { self.embed(c, line, sub); } else { self.inline(c, line, sub); } self.out.push_str("</td>"); } self.out.push_str("</tr>");
    }
    /// A table cell written as a line: `b: #4821`, `badge ok: Paid`
    fn is_line(&mut self, c: &'w str) -> bool {
        if !c.starts_with(|c: char| c.is_ascii_lowercase()) || !c.contains(": ") { return false; }
        let h = head(c, self.a); let w = h.first(); let t = w.split('.').next().unwrap_or(""); h.text.is_some() && (self.sh.defs.contains_key(t) || self.tag(t).is(KNOWN) || !matches!(self.word(w, false), Prop::None)) && h.words[1..].iter().all(|w| !w.starts_with(|c: char| c.is_ascii_uppercase()))
    }
    fn field(&mut self, kind: Kind, cls0: &'static str, mut o: Read<'w>, text: &'w str, line: u32, sub: Ctx) {
        let p = parts(text, self.a); let label = if p.len() > 1 { p[0] } else { "" }; let mut ph = if p.len() > 1 { p[1] } else { p[0] };
        let val = o.attr("val").or(o.attr("value")).unwrap_or(p.get(2).copied().unwrap_or("")); o.attrs.retain(|x| x.0 != "value");
        let split = |t: &'w str| -> Option<(&'w str, &'w str, &'w str)> { let r = t.strip_prefix('{')?; let i = r.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-')).filter(|i| *i > 0)?; let e = i + r[i..].find([':', '}'])?; r[e..].starts_with('}').then(|| (&r[..i], &r[i..e], r[e + 1..].trim_start())) };
        let pre = split(ph); if let Some(x) = pre { ph = x.2; }
        let mut post = None; if let Some(b) = ph.strip_suffix('}') { let s = b.rfind('}').map_or(0, |i| i + 1); if let Some(i) = b[s..].find('{').map(|i| s + i).filter(|i| i + 1 < b.len()) { post = Some(&ph[i..]); ph = ph[..i].trim_end(); } }
        let ph = plain(ph); let val = plain(val);
        let list = std::mem::replace(&mut o.list, BVec::new_in(self.a)); let mut inn = BVec::new_in(self.a);
        if label.is_empty() { inn = list; } else {
            let mut out = BVec::new_in(self.a); let cx = Cx { a: self.a, tokens: &[] };
            for r in list { let (x, y): (Vec<_>, Vec<_>) = r.decls.iter().partition(|d| outer(d.0)); if y.is_empty() { out.push(r); } else if x.is_empty() { inn.push(r); } else { for (d, l) in [(x, &mut out), (y, &mut inn)] { l.push(cx.build(self.a.alloc_slice_copy(&d), r.sel, r.at, r.dark)); } } }
            let n = self.style(&out); self.open_n("label", &["field"], None, n, line); self.out.push_str("><span>"); self.inline(label, line, sub); self.out.push_str("</span>");
        }
        let n = self.style(&inn); let go = std::mem::take(&mut o.go); self.open_n("div", &[cls0], Some(&o), n, if label.is_empty() { line } else { 0 }); o.go = go; self.out.push('>');
        if !matches!(kind, Kind::Area) { if let Some((n, w, _)) = pre { let w = BVec::from_iter_in(w.split(' ').filter(|w| !w.is_empty()), self.a); self.icon(n, &w, line, false, false); } }
        match kind {
            Kind::Select => { self.out.push_str("<span>"); esc(&mut self.out, if val.is_empty() { &ph } else { &val }); self.out.push_str("</span>"); self.icon("chevron-down", &["16"], line, false, false); }
            Kind::Area => { self.out.push_str("<textarea placeholder=\""); esc(&mut self.out, &ph); self.out.push('"'); self.attrs(&o, false); self.out.push('>'); esc(&mut self.out, &val); self.out.push_str("</textarea>"); }
            _ => { self.out.push_str("<input placeholder=\""); esc(&mut self.out, &ph); self.out.push_str("\" value=\""); esc(&mut self.out, &val); self.out.push('"'); self.attrs(&o, false); self.out.push('>'); if let Some(p) = post { self.inline(p, line, sub); } }
        }
        self.out.push_str("</div>"); if !label.is_empty() { self.out.push_str("</label>"); }
    }
}
fn t_split(_: &str, tag: &str, tags: &Map<&str, Tag>) -> bool { tags.get(tag).is_some_and(|t| t.is(SPLIT)) }
static SPECIAL: [bool; 256] = { let mut t = [false; 256]; let s = b"\\{*`&<>\""; let mut i = 0; while i < s.len() { t[s[i] as usize] = true; i += 1; } t };
/// "Text ->Screen" -> (text, screen)
fn link(t: &str) -> (&str, &str) { match t.rfind("->") { Some(i) if all(&t[i + 2..], |b| word_byte(b) || b == b'-') => (t[..i].trim_end(), &t[i + 2..]), _ => (t, "") } }
/// Props that place a labelled field rather than style its box.
fn outer(p: &str) -> bool { matches!(p, "width" | "min-width" | "max-width" | "align-self" | "position" | "left" | "top" | "right" | "bottom" | "inset" | "grid-column" | "grid-row" | "order" | "z-index" | "display") || p.starts_with("flex") || p.starts_with("margin") }
fn safe_attr(k: &str, v: &str) -> bool {
    let pre = |s: &str, p: &str| s.get(..p.len()).is_some_and(|x| x.eq_ignore_ascii_case(p));
    if ["on", "srcdoc", "formaction"].iter().any(|p| pre(k, p)) { return false; }
    if !["href", "src", "xlink:href", "action", "poster"].iter().any(|x| k.eq_ignore_ascii_case(x)) { return true; }
    let v = trim(v); if ["http:", "https:", "mailto:", "tel:", "#", "/", ".", "data:image/"].iter().any(|p| pre(v, p)) { return true; }
    let i = v.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-')).unwrap_or(v.len()); i > 0 && (i == v.len() || matches!(v.as_bytes()[i], b'/' | b'.'))
}

// ---- document
#[derive(Default)]
struct Theme { both: String, light: String, dark: String, on: bool, font: bool, fonts: Vec<String> }
fn contrast(hex: &str) -> &'static str {
    let h = &hex.as_bytes()[1..]; let d = |b: u8| (b as char).to_digit(16).unwrap_or(0) as f64;
    let c = |i: usize| { let v = if h.len() < 6 { d(h[i]) * 17.0 } else { d(h[i * 2]) * 16.0 + d(h[i * 2 + 1]) } / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
    if 0.2126 * c(0) + 0.7152 * c(1) + 0.0722 * c(2) > 0.36 { "#111318" } else { "#ffffff" }
}
impl Theme {
    fn read<'a>(&mut self, raw: &'a str, tokens: &mut Vec<&'a str>, mut bad: impl FnMut(&str)) -> String {
        *self = Theme { on: self.on, font: self.font, fonts: std::mem::take(&mut self.fonts), ..Theme::default() }; let words: Vec<&str> = raw.split_whitespace().skip(1).collect();
        let push = |s: &mut String, k: &str, v: &str| { if !s.is_empty() { s.push(';'); } s.push_str("--"); s.push_str(k); s.push(':'); s.push_str(v); };
        let own_on = words.iter().any(|w| w.starts_with("on#") || w.starts_with("on-")); let is_dark = words.contains(&"dark");
        for w in &words {
            if *w == "dark" { self.on = true; continue; } if *w == "light" { continue; }
            let dk = w.strip_prefix("dark:"); let x = dk.unwrap_or(w);
            if let Some(n) = x.strip_prefix('r').filter(|n| digits(n)) { push(&mut self.both, "r", &format!("{n}px")); continue; }
            if let Some((k, f)) = x.split_once('-').filter(|(k, f)| matches!(*k, "font" | "head" | "mono" | "serif") && !f.is_empty()) {
                let f: String = f.chars().filter_map(|c| if c == '_' { Some(' ') } else { (c.is_ascii_alphanumeric() || c == ' ').then_some(c) }).collect();
                if k == "font" { self.font = true; } push(&mut self.both, k, &format!("\"{f}\",ui-sans-serif,system-ui,sans-serif")); if !self.fonts.contains(&f) { self.fonts.push(f); } continue;
            }
            // `theme teal` or `theme #0f766e` is the primary color
            let i = x.bytes().position(|b| !word_byte(b)).unwrap_or(x.len()); let (k, v) = x.split_at(i); let v = v.strip_prefix('-').unwrap_or(v);
            let main = if x.starts_with('#') { Some(x) } else { palette::PALETTE.iter().find(|p| p.0 == x).map(|p| p.1[if is_dark { 5 } else { 6 }]) }; let (k, v) = main.map_or((k, v), |h| ("pri", h));
            let hex = match v { "white" => Some("#ffffff"), "black" => Some("#000000"), _ => props::hex_of(v) };
            match hex.filter(|_| k.starts_with(|c: char| c.is_ascii_alphabetic()) && (i < x.len() || main.is_some())) {
                None => bad(w),
                Some(hex) => {
                    if !tokens.contains(&k) { tokens.push(k); }
                    let surface = matches!(k, "bg" | "card" | "soft" | "ink" | "mut" | "line");
                    push(if dk.is_some() { &mut self.dark } else if surface && !is_dark { &mut self.light } else { &mut self.both }, k, hex);
                    if k == "pri" && !own_on { push(if dk.is_some() { &mut self.dark } else { &mut self.both }, "on", contrast(hex)); }
                }
            }
        }
        let mut o = String::new(); for (s, b) in [(".mok.mok", &self.both), (".mok.mok:not(.dark)", &self.light), (".mok.mok.dark", &self.dark)] { if !b.is_empty() { o.push_str(s); o.push('{'); o.push_str(b); o.push_str("}\n"); } } o
    }
}
struct FrameSrc<'a> { name: String, sizes: Vec<(f64, f64)>, dark: bool, rest: Vec<&'a str>, line: u32, kids: Vec<Node<'a>> }
fn size(s: &str) -> Option<(f64, f64)> {
    Some(match s { "phone" => (390., 844.), "tablet" => (834., 1112.), "desktop" => (1440., 900.), "laptop" => (1280., 800.), "watch" => (198., 242.), "tv" => (1920., 1080.),
        _ => { let (w, h) = s.split_once('x').map_or((s, None), |(w, h)| (w, Some(h))); if !digits(w) || !h.is_none_or(digits) { return None; } (w.parse().ok()?, h.map_or(Ok(0.0), str::parse).ok()?) } })
}

pub fn compile(src: &str, opts: &Options) -> Output { with_arena(|a| compile_in(src, opts, a)) }
fn compile_in(src: &str, opts: &Options, a: &Bump) -> Output {
    let clean: Cow<str> = if src.contains('\r') { src.replace('\r', "").into() } else { src.into() };
    let nodes = syntax::parse(&clean, a);
    let mut errors: Vec<Problem> = vec![]; let mut theme_css = String::new(); let mut theme = Theme::default(); let mut body: Vec<Node> = vec![];
    let mut sh = Shared { opts, tokens: props::TOKENS.to_vec(), defs: Map::default(), styles: vec![], limit: 100_000 + src.len() * 4 };
    // definitions first, so order never matters
    for n in &nodes {
        if let Some((k, v)) = syntax::style_line(n.raw) { match sh.styles.iter_mut().find(|s| s.0 == k) { Some(s) => *s = (k, v, n.line), None => sh.styles.push((k, v, n.line)) } }
        else if n.raw.strip_prefix("def").is_some_and(|r| r.starts_with(char::is_whitespace)) {
            let nm = n.raw.split_whitespace().nth(1).unwrap_or(""); let nm = &nm[..nm.find([':', '(']).unwrap_or(nm.len())];
            if n.kids.is_empty() { errors.push(Problem { line: n.line, msg: format!("def {nm} has no body") }); } else { sh.defs.insert(nm, Def { kids: n.kids, slot: n.kids.iter().any(syntax::has_slot) }); }
        } else if n.raw.strip_prefix("theme").is_some_and(|r| r.is_empty() || r.starts_with(char::is_whitespace)) { theme_css.push_str(&theme.read(n.raw, &mut sh.tokens, |w| { let p = Problem { line: n.line, msg: format!("unknown theme value \"{w}\"") }; if !errors.contains(&p) { errors.push(p); } })); }
        else { body.push(*n); }
    }
    let mut frames: Vec<FrameSrc> = vec![];
    for n in body {
        let at = n.raw.strip_prefix('@').filter(|r| r.is_empty() || r.starts_with(char::is_whitespace));
        if at.is_none() && !frames.is_empty() { frames.last_mut().unwrap().kids.push(n); continue; }
        let h = at.map(|r| head(trim(r), a)); let (words, text) = h.as_ref().map_or((&[][..], None), |h| (h.seg(0), h.text));
        let mut f = FrameSrc { name: String::new(), sizes: vec![], dark: theme.on, rest: vec![], line: n.line, kids: vec![] };
        for w in words { let w = if *w == "both" { &"1280,390" } else { w }; let sz: Option<Vec<_>> = w.split(',').map(size).collect(); match sz { Some(s) => f.sizes.extend(s), None if *w == "dark" => f.dark = true, None if *w == "light" => f.dark = false, None => f.rest.push(w) } }
        if f.sizes.is_empty() { f.sizes.push((1440.0, 900.0)); }
        f.name = match text { Some(t) if !t.is_empty() => plain(t).into_owned(), _ if at.is_none() => opts.name.clone(), _ => format!("Frame {}", frames.len() + 1) };
        if at.is_some() { f.kids.extend_from_slice(n.kids); } else { f.kids.push(n); }
        frames.push(f);
    }

    let sh = &sh; let mut defaults = String::new(); let mut fonts = theme.fonts;
    { // .class = ... and tag = ...
        let mut w = Worker::new(sh, a, String::new());
        for (name, v, line) in &sh.styles {
            let mut list = vec![]; for x in v.split_whitespace() { match w.word(x, false) { Prop::Rule(r) => { w.note(r); list.push(r); } _ => w.err(*line, format!("unknown style \"{x}\"")) } }
            let sel = match name.strip_prefix('.') { Some(c) => format!(".u-{c}"), None => { let t = tags::lookup(name); if !t.is(KNOWN) || matches!(t.kind, Kind::Css | Kind::Html) { w.err(*line, format!("\"{name}\" is not a tag; write \".{name} = ...\" for a class")); continue; } if t.class.is_empty() { name.to_string() } else { format!(".{}", t.class.replace(' ', ".")) } } };
            rule_text(&mut defaults, &sel, &list); defaults.push('\n');
        }
        errors.append(&mut w.errors); for f in w.fonts { if !fonts.iter().any(|x| x == f) { fonts.push(f.into()); } }
    }

    struct Part { frames: Vec<Frame>, css: String, raw: String, errors: Vec<Problem>, fonts: Vec<String>, mono: bool }
    let run = |fs: &[FrameSrc], prefix: String| -> Part { with_arena(|arena| {
        let mut out = Vec::with_capacity(fs.len());
        let mut w = Worker::new(sh, arena, prefix);
        for f in fs {
            w.out.clear(); let mut o = w.read(&f.rest, &[], f.line, false, false); o.go = ""; w.open("div", &["fr"], Some(&o), f.line); let open = w.out.len(); w.children(&f.kids, Ctx { svg: false, inline: false, depth: 0 });
            let mut id = String::new(); slug(&mut id, &f.name);
            for (wd, h) in &f.sizes {
                let mut html = String::with_capacity(w.out.len() + 96); html.push_str(if f.dark { "<div class=\"mok dark\" style=\"width:" } else { "<div class=\"mok\" style=\"width:" }); num(&mut html, *wd); html.push_str("px\">"); html.push_str(&w.out[..open]); html.push_str(" style=\"min-height:"); num(&mut html, *h); html.push_str("px\">"); html.push_str(&w.out[open..]); html.push_str("</div></div>");
                let mut name = f.name.clone(); if f.sizes.len() > 1 { name.push(' '); num(&mut name, *wd); }
                out.push(Frame { name, id: id.clone(), w: *wd, h: *h, dark: f.dark, line: f.line, html });
            }
        }
        let mut buf = std::mem::take(&mut w.out); buf.clear(); if buf.capacity() < 4 << 20 { OUT.set(buf); }
        Part { frames: out, css: w.css, raw: w.raw_css, errors: w.errors, fonts: w.fonts.iter().map(|f| f.to_string()).collect(), mono: w.mono }
    }) };
    let parts: Vec<Part> = if frames.len() <= CHUNK * 2 { vec![run(&frames, "e".into())] } else {
        let chunks: Vec<(usize, &[FrameSrc])> = frames.chunks(CHUNK).enumerate().collect(); let next = std::sync::atomic::AtomicUsize::new(0); let slots: Vec<std::sync::OnceLock<Part>> = chunks.iter().map(|_| Default::default()).collect();
        let work = || loop { let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); let Some((k, fs)) = chunks.get(i) else { break }; let _ = slots[i].set(run(fs, format!("e{k}_"))); };
        let cores = std::thread::available_parallelism().map_or(1, usize::from).min(chunks.len()); std::thread::scope(|s| { for _ in 1..cores { s.spawn(work); } work(); });
        slots.into_iter().map(|s| s.into_inner().unwrap()).collect()
    };
    let mut css = String::with_capacity(BASE.len() + theme_css.len() + defaults.len() + parts.iter().map(|p| p.css.len() + p.raw.len()).sum::<usize>() + 128); let mut mono = false;
    css.push_str("@layer b,d,e;\n@layer b{"); css.push_str(BASE); css.push_str("}\n@layer d{"); css.push_str(&theme_css); css.push_str(&defaults); css.push_str("}\n@layer e{");
    let mut frames = vec![]; let mut raw = String::new();
    for (i, p) in parts.into_iter().enumerate() {
        if i > 0 { css.push('\n'); } css.push_str(&p.css); raw.push_str(&p.raw); mono |= p.mono; frames.extend(p.frames); for e in p.errors { if !errors.contains(&e) { errors.push(e); } } for f in p.fonts { if !fonts.contains(&f) { fonts.push(f); } }
    }
    css.push_str("}\n"); css.push_str(&if raw.contains("</") { raw.replace("</", "<\\/") } else { raw });
    for (f, want) in [("Inter", !theme.font), ("JetBrains Mono", mono)] { if want && !fonts.iter().any(|x| x == f) { fonts.push(f.into()); } }
    errors.sort_by_key(|e| e.line);
    Output { frames, css, fonts, errors }
}

pub fn font_url(fonts: &[String]) -> String { let f: Vec<String> = fonts.iter().map(|f| f.replace(' ', "+") + ":300,400,500,600,700,800,900").collect(); format!("https://fonts.googleapis.com/css?family={}&display=swap", f.join("|")) }

#[derive(Clone, Copy, PartialEq)]
pub enum Page { /// Every frame side by side
    Canvas, /// One screen at a time, links work
    Prototype, /// Frames only, for exporting
    Bare }
/// One self-contained HTML file.
pub fn page(r: &Output, title: &str, kind: Page) -> String {
    let mut o = String::with_capacity(r.css.len() + r.frames.iter().map(|f| f.html.len() + 128).sum::<usize>() + 2048);
    o.push_str("<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>"); esc(&mut o, title); o.push_str("</title>\n<link rel=\"stylesheet\" href=\""); esc(&mut o, &font_url(&r.fonts)); o.push_str("\">\n<style>\n"); o.push_str(&r.css);
    o.push_str(match kind { Page::Canvas => "\nbody{margin:0;background:#e8eaed}\n.stage{display:flex;gap:56px;padding:48px;align-items:flex-start;width:max-content}.f>p{font:500 13px/1 system-ui,sans-serif;color:#5b6472;margin:0 0 12px}.f>.mok{box-shadow:0 1px 3px rgb(0 0 0/.12),0 12px 40px rgb(0 0 0/.08)}",
        Page::Prototype => "\nbody{margin:0;background:var(--none,#fff)}\n.f>p{display:none}.f{display:none}.f.now{display:flex;justify-content:center}.f>.mok{width:100%!important;max-width:var(--w)}.f>.mok>.fr{min-height:100vh!important}", Page::Bare => "\nbody{margin:0}.f>p{display:none}" });
    o.push_str("\n</style></head><body><div class=\"stage\">\n");
    for (i, f) in r.frames.iter().enumerate() { if i > 0 { o.push('\n'); } o.push_str(if i > 0 { "<div class=\"f\" id=\"" } else { "<div class=\"f now\" id=\"" }); o.push_str(&f.id); o.push_str("\" style=\"--w:"); if f.w >= 1024.0 { o.push_str("none"); } else { num(&mut o, f.w); o.push_str("px"); } o.push_str("\"><p>"); esc(&mut o, &f.name); o.push_str("</p>"); o.push_str(&f.html); o.push_str("</div>"); }
    o.push_str("\n</div>");
    if kind != Page::Bare { o.push_str("<script>document.addEventListener('click',e=>{const g=e.target.closest('[data-go]');if(!g)return;const f=document.getElementById(g.dataset.go);if(!f)return;e.preventDefault();"); o.push_str(if kind == Page::Prototype { "document.querySelector('.now').classList.remove('now');f.classList.add('now');scrollTo(0,0)" } else { "f.scrollIntoView({behavior:'smooth',inline:'center',block:'nearest'})" }); o.push_str("})</script>"); }
    o.push_str("</body></html>"); o
}
