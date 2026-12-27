//! Command line. `png` and `svg` drive an installed Chrome or Chromium directly.
use mok::{compile, estimate_tokens, page, patch, Options, Output, Page};
use std::{env, fs, io::Read, path::{Path, PathBuf}, process::{exit, Command, Stdio}};

const HELP: &str = "mok - UI mocks from a few tokens

  mok build  file.mok [-o out.html] [--proto] [--unsafe]   standalone HTML (--proto: one screen at a time, links work)
  mok png    file.mok [-o dir] [--scale 2]                 one PNG per frame            (needs Chrome or Chromium)
  mok svg    file.mok [-o dir]                             one editable SVG per frame   (needs Chrome or Chromium)
  mok check  file.mok                                      list mistakes, exit 1 if any
  mok patch  file.mok < hunks                              apply line edits (\"@@ 4-6\" + new lines), then check
  mok json   file.mok [--lines]                            frames, css, fonts and errors as JSON
  mok prompt                                               print the language guide to give to an AI

  Use - as the file to read from standard input. MOK_CHROME sets the browser to use.
";
fn die(m: &str) -> ! { eprintln!("{m}"); exit(2) }
fn js(o: &mut String, s: &str) {
    o.push('"'); for c in s.chars() { match c { '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"), '\n' => o.push_str("\\n"), c if c < ' ' => o.push_str(&format!("\\u{:04x}", c as u32)), c => o.push(c) } } o.push('"');
}
fn json(r: &Output) -> String {
    let mut o = String::from("{\"frames\":["); 
    for (i, f) in r.frames.iter().enumerate() { if i > 0 { o.push(','); } o.push_str("{\"name\":"); js(&mut o, &f.name); o.push_str(",\"id\":"); js(&mut o, &f.id); o.push_str(&format!(",\"w\":{},\"h\":{},\"dark\":{},\"line\":{},\"html\":", f.w, f.h, f.dark, f.line)); js(&mut o, &f.html); o.push('}'); }
    o.push_str("],\"css\":"); js(&mut o, &r.css); o.push_str(",\"fonts\":["); for (i, f) in r.fonts.iter().enumerate() { if i > 0 { o.push(','); } js(&mut o, f); }
    o.push_str("],\"errors\":["); for (i, e) in r.errors.iter().enumerate() { if i > 0 { o.push(','); } o.push_str(&format!("{{\"line\":{},\"msg\":", e.line)); js(&mut o, &e.msg); o.push('}'); } o.push_str("]}\n"); o
}
fn chrome() -> PathBuf {
    if let Ok(p) = env::var("MOK_CHROME") { return p.into(); }
    let names = ["chromium", "google-chrome", "google-chrome-stable", "chromium-browser", "chrome", "chrome.exe", "msedge", "msedge.exe"];
    let fixed = ["/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/Applications/Chromium.app/Contents/MacOS/Chromium", "/opt/pw-browsers/chromium", "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe", "C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe"];
    let path = env::var_os("PATH").unwrap_or_default(); let dirs: Vec<_> = env::split_paths(&path).collect();
    names.iter().flat_map(|n| dirs.iter().map(move |d| d.join(n))).chain(fixed.iter().map(PathBuf::from)).find(|p| p.is_file()).unwrap_or_else(|| die("This command needs Chrome or Chromium. Install one, or set MOK_CHROME to its path."))
}
fn browser(exe: &Path, tmp: &Path, n: usize, page: &Path, args: &[String]) -> String {
    let mut c = Command::new(exe); c.args(["--headless", "--disable-gpu", "--hide-scrollbars", "--no-first-run", "--virtual-time-budget=8000"]).arg(format!("--user-data-dir={}", tmp.join(format!("p{n}")).display()));
    #[cfg(unix)] { use std::os::unix::fs::MetadataExt; if fs::metadata(tmp).is_ok_and(|m| m.uid() == 0) { c.arg("--no-sandbox"); } } // Chrome refuses its sandbox to root
    let o = c.args(args).arg(format!("file://{}", page.display())).stderr(Stdio::null()).output().unwrap_or_else(|e| die(&format!("could not start {}: {e}", exe.display())));
    String::from_utf8_lossy(&o.stdout).into_owned()
}
fn unbase64(s: &str) -> Vec<u8> {
    let v = |c: u8| match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'+' => 62, b'/' => 63, _ => 64 };
    let (mut o, mut acc, mut bits) = (vec![], 0u32, 0); for c in s.bytes().map(v).filter(|c| *c < 64) { acc = acc << 6 | c as u32; bits += 6; if bits >= 8 { bits -= 8; o.push((acc >> bits) as u8); } } o
}
fn export(r: &Output, png: bool, dir: &Path, scale: f64) {
    if r.frames.is_empty() { die("nothing to draw"); }
    fs::create_dir_all(dir).unwrap_or_else(|e| die(&format!("{}: {e}", dir.display())));
    let exe = chrome(); let tmp = env::temp_dir().join(format!("mok-{}", std::process::id())); fs::create_dir(&tmp).unwrap_or_else(|e| die(&e.to_string()));
    // one pass over all frames: their real sizes, or the SVG itself
    let job = if png { "[e.offsetWidth,e.offsetHeight].join('x')".into() } else { "domToSVG(e)".to_string() }; let lib = if png { "" } else { include_str!("svg.js") };
    let script = format!("<script>{}\ndocument.fonts.ready.then(()=>{{const o=[...document.querySelectorAll('.mok')].map(e=>'\\u0002'+btoa((Array.from(new TextEncoder().encode({job}),c=>String.fromCharCode(c)).join('')))+'\\u0003').join('');document.body.textContent=o.replace(/\\u0002/g,'[[').replace(/\\u0003/g,']]')}})</script></body>", lib.replace("export function", "function"));
    let html = page(r, "mok", Page::Bare); let f = tmp.join("all.html"); fs::write(&f, html.replacen("</body>", &script, 1)).unwrap();
    let dom = browser(&exe, &tmp, 0, &f, &["--window-size=1600,1000".into(), "--dump-dom".into()]); let body = dom.rfind("<body").map_or("", |i| &dom[i..]);
    let got: Vec<Vec<u8>> = body.split("[[").skip(1).filter_map(|s| s.split_once("]]")).map(|s| unbase64(s.0)).collect();
    if got.len() != r.frames.len() { let _ = fs::remove_dir_all(&tmp); die("the browser did not draw the page"); }
    let mut used: Vec<String> = vec![]; let names: Vec<PathBuf> = r.frames.iter().enumerate().map(|(i, f)| {
        let mut n: String = f.name.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join("-"); if n.is_empty() { n = "frame".into(); } if used.contains(&n) { n = format!("{n}-{}", i + 1); } used.push(n.clone()); dir.join(format!("{n}.{}", if png { "png" } else { "svg" })) }).collect();
    if !png { for (n, s) in names.iter().zip(&got) { fs::write(n, s).unwrap_or_else(|e| die(&e.to_string())); } }
    else {
        let next = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|s| for _ in 0..4.min(names.len()) { s.spawn(|| loop {
            let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if i >= names.len() { break; }
            let one = Output { frames: vec![r.frames[i].clone()], css: r.css.clone(), fonts: r.fonts.clone(), errors: vec![] }; let f = tmp.join(format!("{i}.html")); fs::write(&f, page(&one, "mok", Page::Bare)).unwrap();
            let shot = tmp.join(format!("{i}.png")); browser(&exe, &tmp, i + 1, &f, &[format!("--window-size={}", String::from_utf8_lossy(&got[i]).replace('x', ",")), format!("--force-device-scale-factor={scale}"), format!("--screenshot={}", shot.display())]);
            if fs::copy(&shot, &names[i]).is_err() { eprintln!("no picture for {}", names[i].display()); }
        }); });
    }
    let _ = fs::remove_dir_all(&tmp); for n in names.iter().filter(|n| n.is_file()) { println!("{}", n.display()); }
}
fn main() {
    let mut a = env::args().skip(1); let cmd = a.next().unwrap_or_default(); let (mut file, mut out, mut scale, mut proto, mut opts) = (None, None, 2.0, false, Options::default());
    while let Some(x) = a.next() { match x.as_str() { "-o" => out = a.next(), "--scale" => scale = a.next().and_then(|s| s.parse().ok()).filter(|s| *s > 0.0 && *s <= 8.0).unwrap_or_else(|| die("--scale needs a number up to 8")), "--proto" => proto = true, "--unsafe" => opts.safe = false, "--lines" => opts.lines = true, _ if x.starts_with("--") => die(&format!("unknown option {x}")), _ => file = Some(x) } }
    match cmd.as_str() { "prompt" => return print!("{}", include_str!("../PROMPT.md")), "" | "help" | "-h" | "--help" => return print!("{HELP}"), "build" | "png" | "svg" | "check" | "patch" | "json" => {} _ => die(HELP) }
    let file = file.unwrap_or_else(|| die(HELP)); let stdin = || { let mut s = String::new(); std::io::stdin().read_to_string(&mut s).unwrap_or_else(|e| die(&e.to_string())); s };
    let mut src = if file == "-" { stdin() } else { fs::read_to_string(&file).unwrap_or_else(|e| die(&format!("{file}: {e}"))) };
    if cmd == "patch" { if file == "-" { die("patch needs a file"); } src = patch(&src, &stdin()); fs::write(&file, &src).unwrap_or_else(|e| die(&e.to_string())); }
    let r = compile(&src, &opts); if cmd == "json" { return print!("{}", json(&r)); }
    for e in &r.errors { eprintln!("{file}:{}: {}", e.line, e.msg); }
    let s = |n: usize| if n == 1 { "" } else { "s" }; let stem = if file == "-" { "mock".into() } else { file.strip_suffix(".mok").unwrap_or(&file).to_string() };
    match cmd.as_str() {
        "build" => { let o = out.unwrap_or(format!("{stem}.html")); let t = Path::new(&stem).file_name().map_or("mok".into(), |s| s.to_string_lossy()); fs::write(&o, page(&r, &t, if proto { Page::Prototype } else { Page::Canvas })).unwrap_or_else(|e| die(&format!("{o}: {e}"))); println!("{o}  {} frame{}", r.frames.len(), s(r.frames.len())); }
        "png" | "svg" => export(&r, cmd == "png", Path::new(out.as_deref().unwrap_or(".")), scale),
        _ => { println!("{} problem{}, {} frame{}, about {} tokens", r.errors.len(), s(r.errors.len()), r.frames.len(), s(r.frames.len()), estimate_tokens(&src)); if !r.errors.is_empty() { exit(1) } }
    }
}
