use mok::{compile, page, patch, Options, Output, Page};
use std::fs;
const ROOT: &str = env!("CARGO_MANIFEST_DIR");
fn go(s: &str) -> Output { compile(s, &Options::default()) }
fn html(s: &str) -> String { go(s).frames.iter().map(|f| f.html.as_str()).collect() }
fn clean(s: &str) -> Output { let r = go(s); assert!(r.errors.is_empty(), "{s}\n{:?}", r.errors); r }
fn has(s: &str, want: &[&str]) { let r = clean(s); let all = r.css.clone() + &html(s); for w in want { assert!(all.contains(w), "{s}\n  should give {w}"); } }
fn first(s: &str) -> (u32, String) { let e = go(s).errors.remove(0); (e.line, e.msg) }

#[test] fn examples_and_guide_are_clean() {
    for f in fs::read_dir(format!("{ROOT}/examples")).unwrap() { clean(&fs::read_to_string(f.unwrap().path()).unwrap()); }
    clean(fs::read_to_string(format!("{ROOT}/PROMPT.md")).unwrap().split("## Example\n").nth(1).unwrap());
}
#[test] fn every_prop_in_the_guide_is_real() {
    for w in "w240 h48 s40 w-full w-fit w1/2 h-full maxw600 minh200 ar16/9 fill p16 px24 py8 pt4 pr4 pb4 pl4 mx-auto mt-8 g12 p8,16 mid top end stretch base between jc right center wrap self-start self-center cols3 cols240,1fr cols-auto220 span2 t14 t18/26 bold semi med light black tc tr up italic under strike mono serif trunc clamp2 nowrap lh1.5 ls-0.5 font-Lora num bg-card bg#fff bg-pri/10 bg-blue500 bg-pri>teal800@135 c-mut c#333 fill-red500 bd bd2 bd-pri bd2#ccc bt bb bl br dashed bd-none r12 r-full r12,12,0,0 sh sh1 sh5 ring2-pri/30 abs x20 y40 top0 right12 bottom0 left0 inset0 z10 sticky o50 blur8 glass12 rot-4 scale95 clip scroll hide cur ease200 hover:bg-soft dark:bg-ink gh:o50 first:o50 @800:cols1 @>800:hide clip-path=circle(50%) grid-area=1/1/3/2 medium uppercase truncate".split(' ') { clean(&format!("box {w}: x")); }
}
#[test] fn css_reaches_the_page() {
    has("box p8,16 r12,0: x", &["padding:8px 16px", "border-radius:12px 0"]);
    has("box mt-8 w-full: x", &["margin-top:-8px", "width:100%"]);
    has("box bg-pri>#fff@45: x", &["linear-gradient(45deg,var(--pri),#fff)"]);
    has("box bd2#ccc bb-pri/20: x", &["border:2px solid #ccc", "border-bottom:1px solid color-mix(in srgb,var(--pri) 20%,transparent)"]);
    has("box hover:o50 dark:bg#000 @600:hide: x", &[":hover{opacity:0.5}", ".dark .e1{background-color:#000}", "@container (max-width:600px){.e1{display:none}}"]);
    has("box mix-blend-mode=multiply transition=all_1s_ease --x=\"1 2\": x", &["mix-blend-mode:multiply", "transition:all 1s ease", "--x:1 2"]);
    has("css\n @keyframes a\n  to{opacity:0}", &["@keyframes a\n  to{opacity:0}"]);
}
#[test] fn text_and_inline_elements() {
    has("b: 10:30 {badge ok: On time} \\{x\\} a:b", &["10:30 <span class=\"badge ok\">On time</span> {x} a:b"]);
    has("# Hi **you** {bell 20}", &["<h1>Hi <b>you</b> <svg"]); has("p: <img src=x onerror=1>", &["&lt;img"]);
    has("- a\n- b", &["<ul><li>a</li><li>b</li></ul>"]); has("row g8: {clock} 25 min | é日本 | *C", &["25 min</span><span>é日本</span>"]);
}
#[test] fn components_loops_slots() {
    assert_eq!(html("def s\n card\n  b: $1\n  small: $2\ns*\n A | $48k\n B").matches("<small>").count(), 1);
    assert!(html("def s\n card\n  slot\ns\n b: hi").contains("<b>hi</b>")); assert!(html("def s\n card: $1\ns p4 c-pri: hi").contains("class=\"card e1\">hi"));
    assert_eq!(html("badge*: a | b | c").matches("badge").count(), 3); assert_eq!(html("card*4: x").matches("card").count(), 4);
    clean("s.big: x\n.big = t40\ndef s\n b: $1");
}
#[test] fn short_words() {
    has("note: x", &["font-size:13px;color:var(--mut)"]); has("b mut: x", &["color:var(--mut)"]); has("theme teal\nbox <hide: x", &["--pri:#0d9488", "@container (max-width:800px){.e1{display:none}}"]); has("theme pri#111 brand#ff0\nbrand: x", &["color:var(--brand)"]);
    has("box bd2 bd-pri: x", &["{border:2px solid var(--pri)}"]); has("box bd-pri bd2: x", &["{border:2px solid var(--pri)}"]); has("row\n aside\n  b: x\n main", &["class=\"row shell\""]);
    assert_eq!(go("@ both: L\nb: x").frames.iter().map(|f| f.w).collect::<Vec<_>>(), [1280., 390.]);
}
#[test] fn what_models_write_naturally_works() {
    has("row\n def s\n  b: $1\n s: hi", &["<b>hi</b>"]); assert!(clean("code\n def f\n  x").frames[0].html.contains("def f"), "code stays as it is");
    has("def s\n card $3\n  b: $1\n  p: $2\ns A b | $4 | soft", &["<b>A b</b><p>$4</p>", "var(--soft)"]); has("def d\n b: $1\nd*\n Ramen ->Dish", &["class=\"go\" data-go=\"dish\">Ramen"]);
    has(".plan = p9\ncard plan: x", &["u-plan"]); has("p: a {(212)}", &["a (212)"]); has("box text-36 items-center: x", &["font-size:36px"]); has("grid cols2,1fr: x", &["minmax(0,2fr) minmax(0,1fr)"]);
    let t = clean("def r\n tr\n  td: $1\n  td: $2\ndef who\n b: $1\ntable: A | B\n r*\n  1 | 2\n who: Ann\n b: #48 | Note: x").frames[0].html.clone();
    for w in ["<tr><td>1</td><td>2</td></tr>", "<td><b>#48</b></td><td>Note: x</td>"] { assert!(t.contains(w), "{w}\n{t}"); }
}
#[test] fn runaway_input_stops() {
    assert!(first("def a\n a\na").1.contains("nests itself")); assert!(go("def a\n box\n  a\n  a\n  a\na").errors.iter().any(|e| e.msg.contains("nests itself")));
    let deep: String = (0..3000).map(|i| " ".repeat(i) + "box\n").collect(); go(&deep); go(&("b: ".to_string() + &"{b: ".repeat(500) + &"}".repeat(500))); go(&"def a\n b: x\n".repeat(50)); go(""); go(">"); go("@"); go("i"); go("{}"); go("\u{feff}b: x\r\n");
}
#[test] fn mistakes_name_their_line() {
    assert_eq!(first("row\n btn zzz: x"), (2, "unknown word \"zzz\"".into())); assert!(first("p-16: x").1.contains("p-16")); assert!(first("i nope").1.contains("unknown icon")); assert!(first(".zip: x").1.contains("not defined"));
    assert!(html("p Hello there").contains("<p>Hello there</p>"), "a forgotten \": \" still shows the text");
}
#[test] fn safe_mode_drops_anything_that_can_run() {
    let doc = |s: &str, safe| { let r = compile(s, &Options { safe, ..Options::default() }); page(&r, "t", Page::Bare) };
    for s in ["script: alert(1)", "html\n <img onerror=x>", "a href=javascript:alert(1) onclick=x(): go", "iframe src=//x", "svg > script: x", "box cols</style><script>alert(1)</script>fr: x", "box bg-pri>ink@1</style><script>x</script>: x", "css\n <<//style><script>alert(1)", "box font-</style><script>: x", "box --a=</style><script>x: x", ".a = cols</style><script>fr", "theme pri</style><script>#fff"] {
        let d = doc(s, true); assert_eq!(d.to_lowercase().matches("</style").count(), 1, "{s}"); // text inside the one style block cannot run
        let (a, b) = d.split_once("<style>").unwrap(); let d = a.to_string() + b.split_once("</style").unwrap().1; for bad in ["<script", "<iframe", "href=\"javascript", "onclick=", "<img"] { assert!(!d.contains(bad), "{s} let {bad} through"); }
    }
    assert!(doc("html\n <video autoplay></video>", false).contains("<video autoplay>"));
}
#[test] fn frames() {
    let f = go("@ 1280x700,390: Big one\nb: x\n@ phone dark: Two").frames; let got: Vec<_> = f.iter().map(|f| (f.name.as_str(), f.w, f.h, f.dark)).collect();
    assert_eq!(got, [("Big one 1280", 1280., 700., false), ("Big one 390", 390., 0., false), ("Two", 390., 844., true)]);
}
#[test] fn long_documents_keep_order_and_repeat_exactly() {
    let s: String = (0..100).map(|i| format!("@ phone: S{i}\nbox p{i}: hello {i}\nzork\n")).collect(); let (a, b) = (go(&s), go(&s));
    assert_eq!(a.css, b.css); assert_eq!(a.frames, b.frames); assert_eq!(a.errors.len(), 100);
    for (i, f) in a.frames.iter().enumerate() { assert_eq!(f.name, format!("S{i}")); let c = f.html.split("<div class=\"").nth(3).unwrap().split('"').next().unwrap(); assert!(a.css.contains(&format!(".{c}{{padding:{}}}", if i == 0 { "0".into() } else { format!("{i}px") })), "{i} {c}"); }
}
#[test] fn patch_edits_by_line() {
    assert_eq!(patch("a\nb\nc\nd\n", "@@ 2-3\nX\n@@ 4+\ne"), "a\nX\nd\ne\n"); assert_eq!(patch("a\nb\nc\n", "@@ 2\n"), "a\nc\n"); assert_eq!(patch("a\n", "```mok\nnew\n```"), "new\n"); patch("a\n", "@@ 0-99\nz\n@@ 500+\ny");
}
