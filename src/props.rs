//! Shorthand props -> CSS declarations. Every prop is one word: p16, bg-pri/10, hover:sh2, clip-path=circle(50%)
use crate::palette::PALETTE;
use crate::util::*;
use bumpalo::{collections::Vec as BVec, Bump};

pub type Decl<'a> = (&'a str, &'a str);
/// What a style line sets, for the auto-flex rule in `lib.rs`.
pub const DISPLAY: u8 = 1; pub const GAP: u8 = 2; pub const FLEXY: u8 = 4;
#[derive(Clone, Copy, Debug)]
pub struct Rule<'a> { pub decls: &'a [Decl<'a>], pub sel: Option<&'a str>, /// max (true) or min width
    pub at: Option<(bool, u32)>, pub dark: bool, pub sets: u8, pub font: Option<&'a str>, pub mono: bool }
#[derive(Clone, Copy)]
pub enum Prop<'a> { None, Attr(&'a str, &'a str), Rule(&'a Rule<'a>) }

pub static TOKENS: &[&str] = &["pri", "on", "bg", "card", "ink", "mut", "line", "soft", "ok", "warn", "err", "info", "s1", "s2", "s3", "s4", "s5", "s6"];
static CSS_COLORS: &[&str] = &["white", "black", "transparent", "red", "blue", "green", "yellow", "orange", "purple", "pink", "gray", "grey", "brown", "gold", "silver", "navy", "teal", "lime", "aqua", "coral", "salmon", "tomato", "crimson", "indigo", "violet", "khaki", "beige", "ivory", "lavender", "plum", "orchid", "turquoise", "tan", "maroon", "olive", "magenta", "cyan"];
static SHADOW: [&str; 6] = ["none", "0 1px 2px rgb(0 0 0/.07)", "0 1px 3px rgb(0 0 0/.08),0 4px 12px rgb(0 0 0/.06)", "0 2px 4px rgb(0 0 0/.05),0 12px 28px rgb(0 0 0/.1)", "0 4px 8px rgb(0 0 0/.06),0 24px 48px rgb(0 0 0/.16)", "0 8px 16px rgb(0 0 0/.08),0 40px 80px rgb(0 0 0/.24)"];

/// Literal hex of "#fff", "blue600" or "blue-600".
pub fn hex_of(n: &str) -> Option<&str> {
    if let Some(h) = n.strip_prefix('#') { return (matches!(h.len(), 3 | 4 | 6 | 8) && h.bytes().all(|b| b.is_ascii_hexdigit())).then_some(n); }
    let i = n.find(|c: char| !c.is_ascii_lowercase())?; let (name, st) = (&n[..i], &n[i..]); let st = st.strip_prefix('-').unwrap_or(st);
    let k = ["50", "100", "200", "300", "400", "500", "600", "700", "800", "900", "950"].iter().position(|s| *s == st)?;
    PALETTE.binary_search_by(|p| p.0.cmp(name)).ok().map(|p| PALETTE[p].1[k])
}

pub struct Cx<'a, 't> { pub a: &'a Bump, pub tokens: &'t [&'t str] }
impl<'a> Cx<'a, '_> {
    fn s(&self, p: &[&str]) -> &'a str { let mut s = bumpalo::collections::String::with_capacity_in(p.iter().map(|x| x.len()).sum(), self.a); for x in p { s.push_str(x); } s.into_bump_str() }
    fn nm(&self, x: f64) -> &'a str { let mut s = String::new(); num(&mut s, x); self.a.alloc_str(&s) }
    pub fn rule(&self, d: &[Decl<'a>]) -> &'a Rule<'a> { self.build(self.a.alloc_slice_copy(d), None, None, false) }
    pub fn build(&self, decls: &'a [Decl<'a>], sel: Option<&'a str>, at: Option<(bool, u32)>, dark: bool) -> &'a Rule<'a> {
        let mut sets = 0; let mut font = None; let mut mono = false;
        for (k, v) in decls {
            match *k { "display" => sets |= DISPLAY, "gap" => sets |= GAP | FLEXY, "row-gap" | "column-gap" | "justify-content" | "align-items" | "flex-wrap" => sets |= FLEXY,
                "font-family" => { if let Some(f) = v.strip_prefix('"') { font = f.split('"').next(); } }, _ => {} }
            if v.contains("var(--mono)") { mono = true; }
        }
        if sel.is_some() || at.is_some() { sets = 0; }
        self.a.alloc(Rule { decls, sel, at, dark, sets, font, mono })
    }
    /// "#fff" | "pri" | "red500" | "ink/40"
    fn color(&self, s: &'a str) -> Option<&'a str> {
        let mut p = s.split('/'); let name = p.next()?; let al = p.next();
        let c = match hex_of(name) { Some(h) => h, None if name.starts_with('#') => return None, None =>
            if self.tokens.contains(&name) { self.s(&["var(--", name, ")"]) } else if name == "current" { "currentColor" }
            else if let Ok(i) = PALETTE.binary_search_by(|p| p.0.cmp(name)) { PALETTE[i].1[5] }
            else { CSS_COLORS.iter().find(|c| **c == name)? } };
        match al { None => Some(c), Some(x) if decimal(x) => Some(self.s(&["color-mix(in srgb,", c, " ", x, "%,transparent)"])), _ => None }
    }
    /// One color, or a gradient "a>b@45". Returns (is gradient, css).
    fn paint(&self, s: &'a str) -> Option<(bool, &'a str)> {
        let mut p = s.split('@'); let st = p.next()?; let deg = match p.next() { None | Some("") => "180", Some(d) => { number(d)?; d } };
        if !st.contains('>') { return Some((false, self.color(st)?)); }
        let mut o = String::from("linear-gradient("); o.push_str(deg); o.push_str("deg");
        for c in st.split('>') { o.push(','); o.push_str(self.color(c)?); }
        o.push(')'); Some((true, self.a.alloc_str(&o)))
    }
    fn len(&self, v: &'a str) -> Option<&'a str> {
        Some(match v { "full" => "100%", "auto" => "auto", "fit" => "fit-content", "min" => "min-content", "max" => "max-content", "none" => "none", "screen" => "100vh", _ => {
            if let Some((a, b)) = v.split_once('/') { if !digits(a) || !digits(b) { return None; } let (a, b): (f64, f64) = (a.parse().ok()?, b.parse().ok()?); if b == 0.0 { return None; } return Some(self.s(&[self.nm(round(100.0 * a / b, 4)), "%"])); }
            let e = v.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(v.len()); let (n, u) = v.split_at(e); let x = number(n)?;
            if u.is_empty() { if x == 0.0 { "0" } else { self.s(&[n, "px"]) } }
            else if matches!(u, "px" | "%" | "em" | "rem" | "vh" | "vw" | "dvh" | "dvw" | "ch" | "fr" | "deg" | "cqw" | "cqh") { v } else { return None } } })
    }
    fn lens(&self, v: &'a str) -> Option<&'a str> {
        if !v.contains(',') { return self.len(v); }
        let mut o = String::new(); for p in v.split(',') { if !o.is_empty() { o.push(' '); } o.push_str(self.len(p)?); } Some(self.a.alloc_str(&o))
    }
    fn tracks(&self, p: &'a str, v: &'a str) -> Option<&'a Rule<'a>> {
        let t = if digits(v) { self.s(&["repeat(", v, ",minmax(0,1fr))"]) } else if let Some(n) = v.strip_prefix("auto").filter(|n| digits(n)) { self.s(&["repeat(auto-fill,minmax(", n, "px,1fr))"]) }
            else { let mut o = String::new(); for x in v.split(',') { if !o.is_empty() { o.push(' '); } let l = if v.contains("fr") && digits(x) && x.len() < 3 { self.s(&[x, "fr"]) } else { self.len(x)? }; if l.ends_with("fr") { o.push_str("minmax(0,"); o.push_str(l); o.push(')'); } else { o.push_str(l); } } self.a.alloc_str(&o) };
        Some(self.rule(&[("display", "grid"), (p, t)]))
    }
    fn value(&self, k: &str, v: &'a str) -> Option<&'a Rule<'a>> {
        let all = |ps: &[&'a str]| -> Option<&'a Rule<'a>> { let l = self.lens(v)?; let mut d = BVec::new_in(self.a); for p in ps { d.push((*p, l)); } Some(self.build(d.into_bump_slice(), None, None, false)) };
        let one = |p: &'a str| Some(self.rule(&[(p, self.len(v)?)]));
        let abs = |p: &'a str| Some(self.rule(&[("position", "absolute"), (p, self.len(v)?)]));
        let size = |p: &'a str, fill: [Decl<'a>; 2]| { if v == "fill" { return Some(self.rule(&fill)); } let l = self.len(v)?; Some(if number(v).is_some() { self.rule(&[(p, l), ("flex-shrink", "0")]) } else { self.rule(&[(p, l)]) }) };
        let n = |p: &'a str, f: &dyn Fn(f64) -> f64, u: &str| { let x = self.nm(f(number(v)?)); Some(self.rule(&[(p, if u.is_empty() { x } else { self.s(&[x, u]) })])) };
        let id = |x: f64| x;
        match k {
            "p" => all(&["padding"]), "px" => all(&["padding-left", "padding-right"]), "py" => all(&["padding-top", "padding-bottom"]), "pt" => all(&["padding-top"]), "pr" => all(&["padding-right"]), "pb" => all(&["padding-bottom"]), "pl" => all(&["padding-left"]),
            "m" => all(&["margin"]), "mx" => all(&["margin-left", "margin-right"]), "my" => all(&["margin-top", "margin-bottom"]), "mt" => all(&["margin-top"]), "mr" => all(&["margin-right"]), "mb" => all(&["margin-bottom"]), "ml" => all(&["margin-left"]),
            "g" => all(&["gap"]), "gx" => all(&["column-gap"]), "gy" => all(&["row-gap"]), "inset" => all(&["inset"]),
            "w" => size("width", [("flex", "1 1 0"), ("min-width", "0")]), "h" => size("height", [("flex-grow", "1"), ("align-self", "stretch")]),
            "s" => { let l = self.len(v)?; Some(self.rule(&[("width", l), ("height", l), ("flex-shrink", "0")])) }
            "minw" => one("min-width"), "maxw" => one("max-width"), "minh" => one("min-height"), "maxh" => one("max-height"), "top" => one("top"), "left" => one("left"), "right" => one("right"), "bottom" => one("bottom"), "ls" => one("letter-spacing"),
            "x" => abs("left"), "y" => abs("top"),
            "r" => if v == "full" { Some(self.rule(&[("border-radius", "999px")])) } else { all(&["border-radius"]) },
            "t" => { let mut p = v.split('/'); let s = self.len(p.next()?)?; if s == "auto" { return None; }
                match p.next() { None => Some(self.rule(&[("font-size", s)])), Some(b) => { let l = self.len(b)?; Some(self.rule(&[("font-size", s), ("line-height", if number(b).is_none_or(|x| x < 4.0) { b } else { l })])) } } }
            "lh" => { let x = number(v)?; Some(self.rule(&[("line-height", if x < 4.0 { v } else { self.s(&[v, "px"]) })])) }
            "fw" => n("font-weight", &id, ""), "z" => n("z-index", &id, ""), "order" => n("order", &id, ""), "o" => n("opacity", &|x| if x > 1.0 { x / 100.0 } else { x }, ""),
            "rot" => n("rotate", &id, "deg"), "scale" => n("scale", &|x| if x > 3.0 { x / 100.0 } else { x }, ""),
            "blur" => { let f = self.s(&["blur(", self.nm(number(v)?), "px)"]); Some(self.rule(&[("filter", f)])) }
            "glass" => { let f = self.s(&["blur(", self.nm(number(v)?), "px)"]); Some(self.rule(&[("-webkit-backdrop-filter", f), ("backdrop-filter", f)])) }
            "tx" | "ty" => Some(self.rule(&[(if k == "tx" { "--tx" } else { "--ty" }, self.len(v)?), ("translate", "var(--tx,0) var(--ty,0)")])),
            "self" => Some(self.rule(&[("align-self", match v { "start" => "flex-start", "end" => "flex-end", "center" => "center", "stretch" => "stretch", _ => return None })])),
            "cols" => self.tracks("grid-template-columns", v), "rows" => self.tracks("grid-template-rows", v),
            "span" => if v == "full" { Some(self.rule(&[("grid-column", "1/-1")])) } else { if number(v)? == 0.0 { return None; } Some(self.rule(&[("grid-column", self.s(&["span ", v, "/span ", v]))])) },
            "rspan" => { let x = self.nm(number(v)?); Some(self.rule(&[("grid-row", self.s(&["span ", x, "/span ", x]))])) }
            "ar" => { let ok = |s: &str| crate::util::all(s, |b| b.is_ascii_digit() || b == b'.'); (match v.split_once('/') { None => ok(v), Some((a, b)) => ok(a) && ok(b) }).then(|| self.rule(&[("aspect-ratio", v)])) }
            "clamp" => Some(self.rule(&[("display", "-webkit-box"), ("-webkit-line-clamp", self.nm(number(v)?)), ("-webkit-box-orient", "vertical"), ("overflow", "hidden")])),
            "ease" => Some(self.rule(&[("transition", self.s(&["all ", self.nm(number(v)?), "ms ease"]))])),
            "sh" => { let i = match v { "none" => 0, _ if v.len() == 1 => v.parse().ok()?, _ => return None }; Some(self.rule(&[("box-shadow", SHADOW.get::<usize>(i)?)])) }
            "font" => { let f: String = v.chars().filter_map(|c| if c == '_' { Some(' ') } else { (c.is_ascii_alphanumeric() || c == ' ').then_some(c) }).collect(); Some(self.rule(&[("font-family", self.s(&["\"", &f, "\",var(--font)"]))])) }
            _ => None,
        }
    }
    fn border(&self, w: &'a str) -> Option<Prop<'a>> { // Some(Prop::None) = looks like a border but is wrong
        let side = match w.get(..2)? { "bd" => "border", "bt" => "border-top", "bb" => "border-bottom", "bl" => "border-left", "br" => "border-right", _ => return None };
        let r = &w[2..]; let e = r.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(r.len()); let (wd, c) = r.split_at(e);
        if !wd.is_empty() && !decimal(wd) { return None; }
        let name = match c.as_bytes().first() { None => "", Some(b'#') => c, Some(b'-') if c.len() > 1 && c.as_bytes()[1].is_ascii_alphabetic() => &c[1..], _ => return None };
        if name == "none" || wd == "0" { return Some(Prop::Rule(self.rule(&[(side, "none")]))); }
        let col = if name.is_empty() { "var(--line)" } else { match self.color(name) { Some(c) => c, None => return Some(Prop::None) } };
        Some(Prop::Rule(self.rule(&[(side, self.s(&[if wd.is_empty() { "1" } else { wd }, "px solid ", col]))])))
    }
    fn paints(&self, w: &'a str) -> Option<Prop<'a>> {
        let k = ["bg", "c", "fill", "stroke", "ring"].into_iter().find(|k| w.strip_prefix(k).is_some_and(|r| r.starts_with(['-', '#']) || *k == "ring" && r.starts_with(|c: char| c.is_ascii_digit())))?;
        let r = &w[k.len()..]; let e = r.find(|c: char| !c.is_ascii_digit()).unwrap_or(r.len()); let (d, r) = r.split_at(e);
        let v = if r.starts_with('#') { r } else { r.strip_prefix('-')? }; if v.is_empty() { return None; }
        let Some((grad, c)) = self.paint(v) else { return Some(Prop::None) };
        Some(Prop::Rule(match (k, grad) {
            ("bg", true) => self.rule(&[("background-image", c)]), ("bg", _) => self.rule(&[("background-color", c)]),
            ("c", true) => self.rule(&[("background-image", c), ("-webkit-background-clip", "text"), ("background-clip", "text"), ("color", "transparent")]), ("c", _) => self.rule(&[("color", c)]),
            (_, true) => return Some(Prop::None),
            ("ring", _) => self.rule(&[("outline", self.s(&[if d.is_empty() { "2" } else { d }, "px solid ", c]))]),
            (k, _) => self.rule(&[(k, c)]) }))
    }
    fn variant(&self, w: &'a str) -> Option<Prop<'a>> {
        if let Some(r) = w.strip_prefix('<') { let Prop::Rule(r) = self.parse(r, false) else { return Some(Prop::None) }; return Some(Prop::Rule(self.build(r.decls, r.sel, Some((true, 800)), r.dark))); }
        let (k, rest) = w.split_once(':')?; if rest.is_empty() { return None; }
        let at = k.strip_prefix('@').map(|n| (n.strip_prefix('>'), n));
        if let Some((min, n)) = at { if !digits(min.unwrap_or(n)) { return None; } }
        let pseudo = match k { "hover" => ":hover", "focus" => ":focus", "active" => ":active", "visited" => ":visited", "disabled" => ":disabled", "checked" => ":checked", "first" => ":first-child", "last" => ":last-child", "odd" => ":nth-child(odd)", "even" => ":nth-child(even)", "before" => "::before", "after" => "::after", "placeholder" => "::placeholder", "dark" | "gh" => "", _ if at.is_some() => "", _ => return None };
        let Prop::Rule(r) = self.parse(rest, false) else { return Some(Prop::None) };
        let sel = r.sel.unwrap_or("&");
        Some(Prop::Rule(if let Some((min, n)) = at { let Ok(px) = min.unwrap_or(n).parse::<u32>() else { return Some(Prop::None) }; self.build(r.decls, r.sel, Some(if min.is_some() { (false, px.saturating_add(1)) } else { (true, px) }), r.dark) }
            else if k == "dark" { self.build(r.decls, r.sel, r.at, true) }
            else if k == "gh" { self.build(r.decls, Some(self.s(&[":where(:hover)>", sel])), r.at, r.dark) }
            else { let d = if k == "before" || k == "after" { let mut d = BVec::with_capacity_in(r.decls.len() + 1, self.a); d.push(("content", "var(--c,\"\")")); d.extend_from_slice(r.decls); d.into_bump_slice() } else { r.decls };
                let i = sel.find('&').unwrap_or(0) + 1; self.build(d, Some(self.s(&[&sel[..i], pseudo, &sel[i..]])), r.at, r.dark) }))
    }
    pub fn parse(&self, w: &'a str, svg: bool) -> Prop<'a> {
        if let Some(p) = self.variant(w) { return p; }
        // Tailwind habits with one clear meaning
        if let Some(v) = ["items-", "justify-", "font-", "text-"].iter().find_map(|p| w.strip_prefix(p)) { let v = match v { "start" if w.starts_with('j') => "", "center" => if w.starts_with('i') { "mid" } else if w.starts_with('j') { "jc" } else { "tc" }, "end" if w.starts_with('j') => "right", "right" => "tr", _ => v };
            if matches!(v, "mid" | "jc" | "tc" | "tr" | "right" | "start" | "end" | "stretch" | "baseline" | "between" | "bold" | "semibold" | "medium") { return self.parse(v, false); }
            if w.starts_with("text-") { if number(v).is_some_and(|x| x > 0.0) { return self.value("t", v).map_or(Prop::None, Prop::Rule); } if let Some(c) = self.color(v) { return Prop::Rule(self.rule(&[("color", c)])); } } }
        if let Some(i) = w.find('=').filter(|i| *i > 0 && w.as_bytes()[..*i].iter().all(|b| word_byte(*b) || matches!(b, b':' | b'-'))) {
            let (k, v) = (&w[..i], &w[i + 1..]); let q = v.len() > 1 && v.starts_with('"') && v.ends_with('"'); let v = if q { &v[1..v.len() - 1] } else { v };
            if svg || is_attr(k) { return Prop::Attr(k, v); }
            let sp = !q && !v.contains("url(");
            let v = if v.bytes().any(|b| matches!(b, b'{' | b'}' | b';' | b'<') || sp && b == b'_') { let s: String = v.chars().filter(|c| !matches!(c, '{' | '}' | ';' | '<')).map(|c| if sp && c == '_' { ' ' } else { c }).collect(); self.a.alloc_str(&s) } else { v };
            return Prop::Rule(self.rule(&[(k, v)]));
        }
        if let Some(d) = keyword(w) { return Prop::Rule(self.rule(d)); }
        if self.tokens.contains(&w) && !TOKENS.contains(&w) { return Prop::Rule(self.rule(&[("color", self.s(&["var(--", w, ")"]))])); }
        if let Some(p) = self.border(w).or_else(|| self.paints(w)) { return p; }
        let i = w.find(|c: char| !c.is_ascii_lowercase()).unwrap_or(0); let (k, v) = w.split_at(i); let b = v.as_bytes(); if k.is_empty() { return Prop::None; }
        let v = match b { [b'-', c, ..] if c.is_ascii_alphabetic() => &v[1..], [b'-', c, ..] if c.is_ascii_digit() || *c == b'.' => { if !matches!(k, "m" | "mx" | "my" | "mt" | "mr" | "mb" | "ml" | "x" | "y" | "top" | "left" | "right" | "bottom" | "inset" | "ls" | "z" | "order" | "rot" | "tx" | "ty") { return Prop::None; } v } [c, ..] if c.is_ascii_digit() || *c == b'.' => v, _ => return Prop::None };
        self.value(k, v).map_or(Prop::None, Prop::Rule)
    }
}
/// A plain CSS number: 12, -4, .5, 3.
fn number(v: &str) -> Option<f64> {
    let b = v.strip_prefix('-').unwrap_or(v); let (i, f) = b.split_once('.').map_or((b, None), |(i, f)| (i, Some(f)));
    let ok = |s: &str| s.bytes().all(|c| c.is_ascii_digit());
    if !ok(i) || !f.is_none_or(ok) || i.is_empty() && f.is_none_or(str::is_empty) { return None; } v.parse().ok()
}
fn is_attr(k: &str) -> bool {
    k.starts_with("data-") || k.starts_with("aria-") || matches!(k, "type" | "href" | "src" | "alt" | "id" | "name" | "placeholder" | "for" | "role" | "title" | "min" | "max" | "step" | "target" | "rows" | "colspan" | "rowspan" | "viewBox" | "value" | "val" | "label" | "lang" | "tabindex" | "controls" | "poster" | "width" | "height" | "autocomplete" | "accept" | "pattern" | "maxlength" | "x")
}
fn keyword(w: &str) -> Option<&'static [Decl<'static>]> {
    Some(match w {
        "row" => &[("display", "flex"), ("flex-direction", "row"), ("align-items", "center")], "col" => &[("display", "flex"), ("flex-direction", "column"), ("align-items", "stretch")],
        "grid" => &[("display", "grid")], "split" => &[("display", "flex"), ("align-items", "center"), ("justify-content", "space-between")],
        "note" => &[("font-size", "13px"), ("color", "var(--mut)")], "small" => &[("font-size", "12px"), ("color", "var(--mut)")], "large" => &[("font-size", "16px")], "big" => &[("font-size", "28px"), ("line-height", "1.15"), ("font-weight", "700"), ("letter-spacing", "-.02em"), ("font-variant-numeric", "tabular-nums")],
        "round" => &[("border-radius", "999px")], "full" => &[("width", "100%")], "card" => &[("background-color", "var(--card)")], "soft" => &[("background-color", "var(--soft)")],
        "mut" => &[("color", "var(--mut)")], "pri" => &[("color", "var(--pri)")], "ok" => &[("color", "var(--ok)")], "warn" => &[("color", "var(--warn)")], "err" => &[("color", "var(--err)")], "info" => &[("color", "var(--info)")], "ink" => &[("color", "var(--ink)")], "white" => &[("color", "#fff")],
        "wrap" => &[("flex-wrap", "wrap")], "block" | "show" => &[("display", "block")], "inline" => &[("display", "inline-flex")], "hide" | "hidden" => &[("display", "none")],
        "mid" | "middle" => &[("align-items", "center")], "top" | "start" => &[("align-items", "flex-start")], "end" => &[("align-items", "flex-end")], "stretch" => &[("align-items", "stretch")], "base" | "baseline" => &[("align-items", "baseline")],
        "between" => &[("justify-content", "space-between")], "around" => &[("justify-content", "space-around")], "evenly" => &[("justify-content", "space-evenly")], "jc" => &[("justify-content", "center")], "right" => &[("justify-content", "flex-end")],
        "center" => &[("align-items", "center"), ("justify-content", "center")], "fill" => &[("flex", "1 1 0"), ("min-width", "0")], "fixed" => &[("flex-shrink", "0")],
        "abs" | "absolute" => &[("position", "absolute")], "rel" | "relative" => &[("position", "relative")], "sticky" => &[("position", "sticky")], "pinned" => &[("position", "fixed")],
        "bold" | "b" => &[("font-weight", "700")], "semi" | "semibold" => &[("font-weight", "600")], "med" | "medium" => &[("font-weight", "500")], "normal" => &[("font-weight", "400")], "light" => &[("font-weight", "300")], "black" => &[("font-weight", "900")],
        "tl" => &[("text-align", "left")], "tc" => &[("text-align", "center")], "tr" => &[("text-align", "right")], "up" | "uppercase" => &[("text-transform", "uppercase")], "cap" => &[("text-transform", "capitalize")],
        "italic" => &[("font-style", "italic")], "under" | "underline" => &[("text-decoration", "underline")], "strike" => &[("text-decoration", "line-through")], "mono" => &[("font-family", "var(--mono)")], "serif" => &[("font-family", "var(--serif)")], "num" => &[("font-variant-numeric", "tabular-nums")],
        "nowrap" => &[("white-space", "nowrap")], "trunc" | "truncate" => &[("overflow", "hidden"), ("text-overflow", "ellipsis"), ("white-space", "nowrap"), ("min-width", "0")],
        "clip" => &[("overflow", "hidden")], "scroll" => &[("overflow", "auto"), ("min-height", "0")], "cur" | "pointer" => &[("cursor", "pointer")], "sh" => &[("box-shadow", "0 1px 3px rgb(0 0 0/.08),0 4px 12px rgb(0 0 0/.06)")],
        "cover" => &[("object-fit", "cover"), ("background-size", "cover")], "contain" => &[("object-fit", "contain"), ("background-size", "contain")], "dashed" => &[("border-style", "dashed")], "dotted" => &[("border-style", "dotted")], "ease" => &[("transition", "all .15s ease")],
        _ => return None,
    })
}
