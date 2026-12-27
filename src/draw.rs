//! Charts, placeholder pictures and avatars. Everything is written straight into the output.
use crate::util::*;

fn eschart(o: &mut String, s: &str) { esc(o, s) }
fn fmt(o: &mut String, v: f64) {
    let a = v.abs(); let (x, u) = if a >= 1e9 { (1e9, "B") } else if a >= 1e6 { (1e6, "M") } else if a >= 1e4 { (1e3, "K") } else { return num(o, round(v, 2)) };
    num(o, round(v / x, 1)); o.push_str(u);
}
pub struct Series { name: String, v: Vec<f64> }
pub fn series(text: &str) -> Vec<Series> { // "Revenue 12 18 9 | Cost 5 8 6"
    text.split('|').filter_map(|p| {
        let mut s = Series { name: String::new(), v: vec![] };
        for w in p.split_whitespace() {
            let b = w.strip_prefix('-').unwrap_or(w); let (i, f) = b.rsplit_once('.').map_or(("", b), |(i, f)| (i, f));
            let com = |s: &str| s.bytes().all(|c| c.is_ascii_digit() || c == b','); let ok = com(i) && f.ends_with(|c: char| c.is_ascii_digit()) && if b.contains('.') { digits(f) } else { com(f) };
            match ok.then(|| if w.contains(',') { w.replace(',', "").parse().ok() } else { w.parse().ok() }).flatten() { Some(x) => s.v.push(x), None => { if !s.name.is_empty() { s.name.push(' '); } s.name.push_str(w); } }
        }
        (!s.v.is_empty()).then_some(s)
    }).collect()
}
fn scale(max: f64) -> (f64, Vec<f64>) {
    if max <= 0.0 { return (1.0, vec![0.0, 1.0]); }
    let raw = max / 4.0; let p = 10f64.powf(raw.log10().floor()); let step = [1.0, 2.0, 2.5, 5.0, 10.0].iter().map(|k| k * p).find(|k| *k >= raw - 1e-9).unwrap_or(10.0 * p);
    let n = (max / step - 1e-9).ceil(); (n * step, (0..=n as usize).map(|i| i as f64 * step).collect())
}
macro_rules! w { ($o:expr; $($x:expr),* $(,)?) => {{ $( Put::put($x, $o); )* }} }
trait Put { fn put(self, o: &mut String); }
impl Put for &str { fn put(self, o: &mut String) { o.push_str(self) } }
impl Put for f64 { fn put(self, o: &mut String) { num(o, round(self, 2)) } }
impl Put for u32 { fn put(self, o: &mut String) { int(o, self as u64) } }

pub fn chart(o: &mut String, kind: &str, s: &[Series], xs: &[String]) {
    let many = s.len() > 1 || kind == "donut";
    let col = |o: &mut String, i: usize| if many { w!(o; "var(--s", (i % 6 + 1) as u32, ")") } else { o.push_str("var(--pri)") };
    if kind == "donut" {
        let sum: f64 = s.iter().map(|s| s.v[0]).sum(); let tot = if sum == 0.0 { 1.0 } else { sum }; let gap = if s.len() > 1 { 0.07 } else { 0.0 }; let pi = std::f64::consts::PI; let mut a = -pi / 2.0;
        o.push_str(r#"<svg viewBox="0 0 42 42">"#);
        for (i, s) in s.iter().enumerate() {
            let d = (s.v[0] / tot * 2.0 * pi).min(6.2831); let a0 = a + gap / 2.0; let a1 = (a + d - gap / 2.0).max(a0 + 0.01); a += d;
            w!(o; "<path d=\"M", 21.0 + 17.0 * a0.cos(), " ", 21.0 + 17.0 * a0.sin(), "A17 17 0 ", (a1 - a0 > pi) as u32, " 1 ", 21.0 + 17.0 * a1.cos(), " ", 21.0 + 17.0 * a1.sin(), "\" fill=\"none\" stroke=\"");
            col(o, i); o.push_str("\" stroke-width=\"6\"><title>"); eschart(o, &s.name); o.push(' '); fmt(o, s.v[0]); o.push_str("</title></path>");
        }
        o.push_str("</svg><div class=\"lg\">");
        for (i, s) in s.iter().enumerate() { o.push_str("<span><span class=\"sw\" style=\"background:"); col(o, i); o.push_str("\"></span>"); eschart(o, &s.name); o.push_str("<b>"); num(o, (s.v[0] / tot * 100.0 + 0.5).floor()); o.push_str("%</b></span>"); }
        o.push_str("</div>"); return;
    }
    let n = s.iter().map(|s| s.v.len()).max().unwrap(); let vals = || s.iter().flat_map(|s| s.v.iter().copied()); let max = vals().fold(f64::MIN, f64::max); let spark = kind == "spark";
    let lo = if spark { vals().fold(f64::MAX, f64::min) } else { 0.0 }; let (top, ticks) = if spark { (max, vec![]) } else { scale(max) };
    let y = |v: f64| round(100.0 - (v - lo) / if top - lo == 0.0 { 1.0 } else { top - lo } * 100.0, 2);
    let x = |i: usize| round(if spark { i as f64 / (n.max(2) - 1) as f64 * 100.0 } else { (i as f64 + 0.5) / n as f64 * 100.0 }, 2);
    if s.len() > 1 && !spark {
        o.push_str("<div class=\"lg\">");
        for (i, s) in s.iter().enumerate() { o.push_str("<span><span class=\"sw\" style=\"background:"); col(o, i); o.push_str("\"></span>"); if s.name.is_empty() { w!(o; "Series ", i as u32 + 1); } else { eschart(o, &s.name); } o.push_str("</span>"); }
        o.push_str("</div>");
    }
    let lines = |o: &mut String| {
        o.push_str(r#"<svg viewBox="0 0 100 100" preserveAspectRatio="none">"#);
        for (i, s) in s.iter().enumerate() {
            let pts = |o: &mut String| for (j, v) in s.v.iter().enumerate() { if j > 0 { o.push('L'); } w!(o; x(j), " ", y(*v)); };
            if kind == "area" || spark { o.push_str("<path d=\"M"); pts(o); w!(o; "L", x(s.v.len() - 1), " 100L", x(0), " 100Z\" style=\"fill:"); col(o, i); o.push_str(";opacity:.1\"/>"); }
            o.push_str("<path d=\"M"); pts(o); o.push_str("\" vector-effect=\"non-scaling-stroke\" style=\"fill:none;stroke:"); col(o, i); o.push_str(";stroke-width:2;stroke-linejoin:round;stroke-linecap:round\"/>");
        }
        o.push_str("</svg>");
    };
    if spark { return lines(o); }
    let labels: Vec<String> = ticks.iter().map(|t| { let mut s = String::new(); fmt(&mut s, *t); s }).collect(); let ch = labels.iter().map(String::len).max().unwrap_or(0) as f64 + 0.5;
    w!(o; "<div class=\"plot\"><div class=\"yax\" style=\"width:", ch, "ch\">"); for l in &labels { w!(o; "<span>", l.as_str(), "</span>"); } o.push_str("</div><div class=\"pl\">");
    for t in &ticks[1..] { w!(o; "<span class=\"gl\" style=\"top:", y(*t), "%\"></span>"); }
    if kind != "bar" { lines(o); for (i, s) in s.iter().enumerate() { let l = s.v.len() - 1; w!(o; "<span class=\"ed\" style=\"left:", x(l), "%;top:", y(s.v[l]), "%;background:"); col(o, i); o.push_str("\"></span>"); } }
    o.push_str("<div class=\"xs\">"); let lab = |i: usize| xs.get(i).map_or("", |s| s);
    for j in 0..n {
        o.push_str("<div>"); let at = |s: &Series| s.v.get(j).copied().unwrap_or(0.0);
        if kind == "bar" { for (i, s) in s.iter().enumerate() { w!(o; "<i style=\"height:", 100.0 - y(at(s)), "%;background:"); col(o, i); o.push_str("\"></i>"); } }
        o.push_str("<span class=\"tip\">"); eschart(o, lab(j));
        for (i, s) in s.iter().enumerate() { if i > 0 { o.push_str("<br>"); } if !lab(j).is_empty() || !s.name.is_empty() { o.push(' '); } eschart(o, &s.name); o.push(' '); fmt(o, at(s)); }
        o.push_str("</span></div>");
    }
    o.push_str("</div></div></div>");
    if !xs.is_empty() { w!(o; "<div class=\"xl\" style=\"padding-left:calc(", ch, "ch + 10px)\">"); for j in 0..n { o.push_str("<span>"); eschart(o, lab(j)); o.push_str("</span>"); } o.push_str("</div>"); }
}

pub fn hash(s: &str) -> u32 { let mut b = [0u16; 2]; s.chars().fold(2166136261u32, |h, c| (h ^ c.encode_utf16(&mut b)[0] as u32).wrapping_mul(16777619)) }
static P: [[&str; 6]; 8] = [["ffd9a8", "f7a072", "d9657a", "8a3f6b", "4a2550", "fff1cf"], ["bfe3f5", "e9f4ee", "8fbcc4", "4f8a94", "24535f", "ffffff"], ["cfe8c9", "f3f0d2", "9cc08c", "5f9466", "2f5d46", "fff6c9"], ["c9c6f2", "f6d3df", "a792cf", "6b5ba6", "37305f", "fff0f0"], ["fbe3d0", "f9c5b0", "e59a86", "b0615f", "6b343f", "fff7e6"], ["b8d4f0", "dfe9f7", "86a9d6", "466fa8", "1f3f6e", "fffbe6"], ["f5e6a8", "fbf3d8", "e2b95c", "b57f35", "6c4a26", "ffffff"], ["bfeadf", "e6f7e8", "7cc7b8", "38938c", "185a5e", "fff5d6"]];
/// A picture that depends only on its description.
pub fn art(o: &mut String, text: &str) {
    let h = hash(if text.is_empty() { "image" } else { text }); let c = &P[h as usize % 8]; let r = |n: u32, a: u32, b: u32| a + (h >> n) % (b - a); let id = h % 1_000_000; let l = text.to_ascii_lowercase(); let any = |w: &[&str]| w.iter().any(|w| l.contains(w));
    w!(o; r#"<svg viewBox="0 0 400 300" preserveAspectRatio="xMidYMid slice"><defs><linearGradient id="g"#, id, r##"" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#"##, c[0], r##""/><stop offset="1" stop-color="#"##, c[1], r##""/></linearGradient></defs><rect width="400" height="300" fill="url(#g"##, id, ")\"/>");
    if any(&["portrait", "person", "face", "profile", "selfie", "woman", "model", "headshot"]) || l.match_indices("man").any(|(i, _)| l.as_bytes().get(i + 3).is_none_or(|b| !word_byte(*b))) {
        w!(o; r##"<circle cx="200" cy="128" r="54" fill="#"##, c[3], r##""/><path d="M84 300c6-74 52-104 116-104s110 30 116 104z" fill="#"##, c[4], "\"/>");
    } else if any(&["product", "shoe", "sneaker", "bag", "watch", "bottle", "chair", "lamp", "headphone", "phone", "camera", "abstract", "album", "cover", "logo"]) {
        w!(o; "<circle cx=\"", r(3, 120, 200), "\" cy=\"", r(5, 120, 170), "\" r=\"", r(7, 70, 100), "\" fill=\"#", c[3], "\"/><circle cx=\"", r(9, 210, 290), "\" cy=\"", r(11, 130, 200), "\" r=\"", r(4, 50, 80), "\" fill=\"#", c[2], "\"/><rect x=\"", r(6, 150, 210), "\" y=\"", r(8, 70, 120), "\" width=\"90\" height=\"130\" rx=\"45\" fill=\"#", c[4], "\"/>");
    } else {
        w!(o; "<circle cx=\"", r(3, 70, 330), "\" cy=\"", r(6, 60, 110), "\" r=\"", r(9, 22, 38), "\" fill=\"#", c[5], "\"/><path d=\"M0 ", r(4, 165, 190), "Q", r(5, 60, 130), " ", r(7, 80, 130), " 210 ", r(8, 150, 180), "T400 ", r(10, 140, 175), "V300H0z\" fill=\"#", c[2],
            "\"/><path d=\"M0 ", r(11, 210, 235), "Q", r(12, 90, 160), " ", r(13, 150, 190), " 240 ", r(14, 205, 225), "T400 ", r(15, 185, 215), "V300H0z\" fill=\"#", c[3], "\"/><path d=\"M0 ", r(16, 255, 270), "Q", r(17, 110, 220), " ", r(18, 215, 240), " 400 ", r(19, 250, 275), "V300H0z\" fill=\"#", c[4], "\"/>");
    }
    o.push_str("</svg>");
}
pub fn avatar_bg(name: &str) -> &'static str { ["#ffd6c9", "#cfe3ff", "#d3f2dc", "#ffe6a8", "#e3d7ff", "#ffd3e6", "#c9eef0", "#e6e9b8"][hash(name) as usize % 8] }
pub fn initials(o: &mut String, name: &str) { for w in name.split_whitespace().take(2) { for c in w.chars().next().unwrap().to_uppercase() { let mut b = [0; 4]; esc(o, c.encode_utf8(&mut b)); } } }
