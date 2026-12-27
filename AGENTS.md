# mok for agents

mok is an indented, markdown-like language for UI mocks. You write a short `.mok` file; the CLI turns it into HTML, PNG, or editable SVG for Figma. Use it whenever someone asks for a mockup, wireframe, screen, or UI idea, instead of writing HTML by hand.

**Read [PROMPT.md](PROMPT.md) before writing your first mock.** It is the whole language in about 2,000 tokens (`mok prompt` prints it). This file covers the workflow around it.

## Workflow

1. Write `name.mok`. For several screens, use one file with several `@` frames and link them with `->Screen`.
2. `mok check name.mok`. Fix every `file:line: message`. Exit code 0 means clean.
3. `mok png name.mok -o out`, then look at the PNGs. A clean check says the syntax is right, not that the design is.
4. Edit the lines that are wrong and repeat from 2.
5. Deliver what was asked for:

| Wanted | Command |
| --- | --- |
| A page with all frames side by side | `mok build name.mok` |
| A clickable prototype, one screen at a time | `mok build name.mok --proto -o proto.html` |
| Images | `mok png name.mok -o out --scale 2` |
| Layers in Figma | `mok svg name.mok -o out`, then drag the SVG onto the canvas or paste its code |

Install once with `cargo install --path .` in this folder ([Rust](https://rustup.rs) 1.85+), or run `cargo build --release` and use `target/release/mok`. `png` and `svg` need Chrome or Chromium; if it is not found, set `MOK_CHROME` to its path. Use `-` as the file name to read from standard input.

## Editing cheaply

Never rewrite a whole mock for a small change. Edit single lines with your file tool, or pipe hunks to `mok patch`. Line numbers always refer to the file before the patch, even with several hunks:

```
@@ 4-6
 new lines that replace 4 to 6, with their indentation
@@ 9+
 lines inserted after line 9
@@ 12
```

An empty hunk deletes, so the last one removes line 12. A reply with no `@@` replaces the whole file. `patch` writes the file, then runs `check`.

To restyle everything, change the `theme` line, a `.class = ...` line, or a tag default such as `btn = round h44`. Do not touch each element.

## Messages from check

| Message | Do this |
| --- | --- |
| `unknown word "x"` / `unknown style "x"` | Not a prop. Use one from PROMPT.md, or raw CSS as `property=value` with `_` for spaces |
| `unknown tag or style "x"` | The line starts with something that is neither. Text needs `: ` in front |
| `text needs ": " in front` | Write `p: Hello`, not `p Hello`. It still renders |
| `unknown icon "x"` | Use a [Lucide](https://lucide.dev/icons) name. A dashed square is drawn meanwhile |
| `class ".x" is not defined` | Add `.x = props` at the top level |
| `component nests itself` | A `def` uses its own name inside. Rename it |
| `raw html blocks are off in safe mode` | Build it from tags, or pass `--unsafe` if you trust the source |

## Mistakes that pass check but look wrong

- **Sidebar floats in the middle.** The full-height layout needs `aside` as a direct child of `row`. For other rows with tall children use `row stretch`.
- **Button is as wide as the card.** Columns stretch children. Add `self-start`.
- **Icon drifts from its label.** In a row, split items with `|`: `row: {clock} 25 min | {star} 4.9`.
- **Spacing is 4 times too small.** Numbers are pixels, not Tailwind steps: `p16`, not `p4`.
- **`p-16` is rejected.** A dash before a number means negative, which only margins and offsets allow (`mt-8`). A dash before a word is a keyword (`w-full`).
- **Phone layout is still wide.** `<cols1` applies when the frame is 800px wide or less. Draw both widths with `@ both: Name`.
- **Frame grew taller than the phone.** Height is a minimum. Remove content, or add `clip` to the frame.

## Writing for few tokens

- Repeated twice or more: `def` + `tag*`, with one child line per item.
- Children of `@` do not need indentation. Indent 1 space per level elsewhere.
- Plain words are the cheapest: `note` is 1 token, `t13 c-mut` is 7. Leave spacing to the defaults, a number like `g12` is 3.
- Use theme names (`mut`, `soft`) before hex colors, and built-in tags (`table`, `menu`, `chart`) before building your own.
- Chain wrappers on one line: `card > split > b: Title`.
- Leave out what is already the default: gaps in `row` (10), `col` (4), `card` (12) and `grid` (16), padding of `card` (20) and `main` (24), the sidebar's width, color and border, text size (14).

## Using mok from code

From Rust, with `mok = { path = "..." }`:

```rust
use mok::{compile, page, patch, Options, Page};

let out = compile(source, &Options::default());
// out.frames: name, id, w, h, dark, line, html    out.css    out.fonts    out.errors: line, msg
let html = page(&out, "Checkout", Page::Prototype); // or Page::Canvas, Page::Bare
let next = patch(source, reply_with_hunks);
```

`Options`: `safe` (default `true`), `lines: true` adds `data-l="<source line>"` to elements, `name` is used when the source has no `@` line.

From any other language, run `mok json file.mok` (or `mok json -` with the source on standard input). It prints `{frames, css, fonts, errors}` with the same fields. A frame's `html` needs `css` on the page. `src/svg.js` turns a rendered `.mok` element into SVG in a browser: `domToSVG(element)`.

To have another model write mocks, send PROMPT.md as the system prompt and the request as the user message. For changes, send the mock with numbered lines and ask for hunks in the format above. Compile the reply; if `errors` is not empty, send the messages back once.

**Safety.** By default the compiler drops scripts, iframes, event handlers, `javascript:` links and raw `html` blocks, so a mock from a model or a stranger cannot run code. `--unsafe` turns that off. CSS can still load remote images.

## Changing mok itself

| File | Holds |
| --- | --- |
| `src/lib.rs` | Components, loops, elements, themes, frames, `compile`, `page` |
| `src/syntax.rs` | Lines, words, splitting, `patch` |
| `src/tags.rs` | Every tag and its variants, icon lookup and icon aliases |
| `src/props.rs` | Shorthand props to CSS |
| `src/base.css` | Default look of built-in tags and theme variables, light and dark |
| `src/draw.rs` | Charts, placeholder pictures, avatars |
| `src/main.rs` | Command line, PNG and SVG export |
| `src/svg.js` | Rendered frame to SVG, runs in the browser |
| `src/icons.rs`, `src/palette.rs` | Generated by `scripts/gen-data.mjs`, do not edit |

After a change run `cargo test`, then `mok check` and `mok png` on `examples/`. When you add syntax, add it to PROMPT.md and a test too. Every token in PROMPT.md is paid on each request, so keep it short. `python3 bench/bench.py` counts tokens for Claude; check a new keyword there, since letters followed by digits cost 3 tokens and many plain words cost 1. `cargo run --release --example speed` measures the compiler.
