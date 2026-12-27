//! Small text helpers shared by every stage.
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

/// Fast non-cryptographic hash for short keys (Fx, as used in rustc).
#[derive(Default, Clone, Copy)]
pub struct Fx(u64);
impl Fx {
    #[inline]
    fn add(&mut self, w: u64) { self.0 = (self.0.rotate_left(5) ^ w).wrapping_mul(0x517c_c1b7_2722_0a95); }
}
impl Hasher for Fx {
    #[inline]
    fn write(&mut self, b: &[u8]) {
        let mut c = b.chunks_exact(8);
        for x in &mut c { self.add(u64::from_le_bytes(x.try_into().unwrap())); }
        let r = c.remainder();
        if !r.is_empty() { let mut t = [0u8; 8]; t[..r.len()].copy_from_slice(r); self.add(u64::from_le_bytes(t) ^ ((r.len() as u64) << 56)); }
    }
    #[inline] fn write_u8(&mut self, x: u8) { self.add(x as u64); }
    #[inline] fn write_u32(&mut self, x: u32) { self.add(x as u64); }
    #[inline] fn write_u64(&mut self, x: u64) { self.add(x); }
    #[inline] fn write_usize(&mut self, x: usize) { self.add(x as u64); }
    #[inline] fn finish(&self) -> u64 { self.0 ^ (self.0 >> 29) }
}
pub type Map<K, V> = HashMap<K, V, BuildHasherDefault<Fx>>;

#[inline]
pub fn word_byte(b: u8) -> bool { b.is_ascii_alphanumeric() || b == b'_' }
pub fn all(s: &str, f: impl Fn(u8) -> bool) -> bool { !s.is_empty() && s.bytes().all(f) }
pub fn digits(s: &str) -> bool { all(s, |b| b.is_ascii_digit()) }

/// digits with an optional fraction: "12", "1.5"
pub fn decimal(s: &str) -> bool { match s.split_once('.') { None => digits(s), Some((a, b)) => digits(a) && digits(b) } }

fn push_escaped(o: &mut String, s: &str, gt: bool) {
    let b = s.as_bytes(); let mut from = 0;
    for (i, c) in b.iter().enumerate() {
        let r = match c { b'&' => "&amp;", b'<' => "&lt;", b'"' => "&quot;", b'>' if gt => "&gt;", _ => continue };
        o.push_str(&s[from..i]); o.push_str(r); from = i + 1;
    }
    o.push_str(&s[from..]);
}
/// Escape for HTML text and double-quoted attributes.
pub fn esc(o: &mut String, s: &str) { push_escaped(o, s, true) }

pub fn int(o: &mut String, mut n: u64) {
    if n < 10 { return o.push((b'0' + n as u8) as char); }
    let mut b = [0u8; 20]; let mut i = 20;
    loop { i -= 1; b[i] = b'0' + (n % 10) as u8; n /= 10; if n == 0 { break; } }
    o.push_str(std::str::from_utf8(&b[i..]).unwrap());
}
/// A number the way a browser prints it: 12, 0.5, -3.25
pub fn num(o: &mut String, x: f64) {
    if x.fract() == 0.0 && x.abs() < 1e15 { if x < 0.0 { o.push('-'); } int(o, x.abs() as u64); }
    else { use std::fmt::Write; let _ = write!(o, "{x}"); }
}
/// Round to `d` decimals, ties away from zero.
pub fn round(x: f64, d: i32) -> f64 {
    let p = 10f64.powi(d); let s = x * p; let r = s.round();
    if ((s - s.trunc()).abs() - 0.5).abs() < 1e-7 { if s / p == x && (s - s.trunc()).abs() == 0.5 { return r / p; } return format!("{:.*}", d as usize, x).parse().unwrap_or(x); }
    let v = r / p; if v == 0.0 { 0.0 } else { v }
}
/// Drop the backslash of every escape.
pub fn plain(s: &str) -> std::borrow::Cow<'_, str> {
    if !s.as_bytes().contains(&b'\\') { return s.into(); }
    let mut o = String::with_capacity(s.len()); let mut it = s.chars().peekable();
    while let Some(c) = it.next() { if c == '\\' { match it.next() { Some(n) => o.push(n), None => o.push('\\') } } else { o.push(c) } }
    o.into()
}
pub fn slug(o: &mut String, s: &str) {
    let mut gap = false;
    for c in s.chars() {
        if c == '_' || c.is_whitespace() { if !gap { o.push('-'); } gap = true; continue; }
        gap = false;
        if c == '-' || c.is_ascii_alphanumeric() { o.push(c.to_ascii_lowercase()); }
    }
}
/// Trim, counting a byte order mark as space.
#[inline]
pub fn trim(s: &str) -> &str {
    let b = s.as_bytes(); let end = |c: Option<&u8>| c.is_none_or(|c| (0x21..0x7f).contains(c)); if end(b.first()) && end(b.last()) { return s; }
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
}
pub fn cut(s: &str, n: usize) -> &str { s.char_indices().nth(n).map_or(s, |(i, _)| &s[..i]) }
