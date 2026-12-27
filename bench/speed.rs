//! cargo run --release --example speed    median time to compile each example, and a 200-screen document
use mok::{compile, Options};
use std::{fs, time::{Duration, Instant}};
fn median(ms: u64, mut f: impl FnMut()) -> f64 { let end = Instant::now() + Duration::from_millis(ms); let mut t = vec![]; while Instant::now() < end { let a = Instant::now(); f(); t.push(a.elapsed().as_nanos() as f64 / 1000.0); } t.sort_by(f64::total_cmp); t[t.len() / 2] }
fn main() {
    let o = Options::default(); let mut files: Vec<_> = fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/examples")).unwrap().map(|f| f.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "mok")).collect(); files.sort();
    for f in &files { let s = fs::read_to_string(f).unwrap(); println!("{:16} {:9.1} µs   {:6} bytes out", f.file_name().unwrap().to_string_lossy(), median(400, || { std::hint::black_box(compile(&s, &o)); }), { let r = compile(&s, &o); r.css.len() + r.frames.iter().map(|f| f.html.len()).sum::<usize>() }); }
    let one = fs::read_to_string(files.iter().find(|f| f.ends_with("dashboard.mok")).unwrap()).unwrap(); let at = one.find("@ ").unwrap(); let mut big = one[..at].to_string(); for i in 0..200 { big += &one[at..].replacen("Orders", &format!("P{i}"), 1); }
    println!("{:16} {:9.1} µs", "200 screens", median(1500, || { std::hint::black_box(compile(&big, &o)); }));
}
