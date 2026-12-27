# mok

A markdown-like language for UI mocks, made for AI to write. **4 to 5 times fewer tokens than HTML, Tailwind or React**, drawn as real screens, exported to HTML, PNG or editable SVG for Figma.

![Tokens to write the same five mocks: mok 3,613, Tailwind 15,933, React 16,684, HTML and CSS 17,568](docs/benchmark.png)

```
def stat
 card fill
  note: $1
  big: $2
@ desktop: Sales
main
 # Sales
 row
  stat*
   Revenue | $48,200
   Orders | 312
   Returns | 1.8%
 btn self-start: {plus} New order
```

This is the whole source of a finished screen. The dashboard below, with its sidebar, charts and table, takes 753 tokens ([source](examples/dashboard.mok)):

![An orders dashboard drawn by mok](docs/dashboard.png)

Three linked phone screens, 743 tokens ([source](examples/food-app.mok)):

![A food delivery app drawn by mok](docs/food-app.png)

## Get started

```bash
cargo install --git https://github.com/zinec-med/mok
mok build examples/food-app.mok --proto
```

- **[PROMPT.md](PROMPT.md)**: the full language. Give it to any AI, or run `mok prompt`.
- **[AGENTS.md](AGENTS.md)**: workflow, fixes and API for coding agents.
- **[skill/mok](skill/mok/SKILL.md)**: a Claude Code skill. Copy the folder to `~/.claude/skills/`.

## Benchmark

Claude Sonnet 5.6 got the same five written briefs in every format, with the same instruction to be compact. Numbers are exact Claude tokens of the code it wrote, averaged per brief.

| Brief | mok | Tailwind | React + Tailwind | HTML + CSS |
| --- | --- | --- | --- | --- |
| Orders dashboard | **755** | 3,346 | 3,312 | 3,532 |
| Team settings | **509** | 2,715 | 3,236 | 2,994 |
| Food app, 3 screens | **781** | 3,789 | 4,066 | 4,648 |
| Banking app, 2 screens | **736** | 3,318 | 3,505 | 3,450 |
| Pricing page, 2 widths | **832** | 2,764 | 2,566 | 2,945 |
| **Total** | **3,613** | **15,933 (4.4x)** | **16,684 (4.6x)** | **17,568 (4.9x)** |

- **Close to the minimum.** The bare text of the five briefs, with no design at all, is already about 1,300 tokens.
- **Valid first time.** All 15 mok samples compiled with no mistakes and no repair round. One had a visual slip: the word "sec" in a row of filter chips.
- **Same picture with another tokenizer.** Counted with OpenAI's o200k: 2,549 for mok, 10,568 Tailwind (4.1x), 11,406 React (4.5x), 12,298 HTML + CSS (4.8x).
- **Faster to generate.** One sample of each brief took about 4 s on average as mok and 16 to 18 s in the other formats.

What it does not show:

- The guide costs 1,969 input tokens per request. Input is cheaper than output and the guide can be cached, but for a single tiny mock it eats into the saving.
- mok gets its size from built-in defaults. The HTML versions choose more of their own styling, so the screens have the same content, not the same pixels.
- It is one model, five briefs, three samples each for mok and two for the others.

Every output is in [bench/outputs](bench/outputs), and a sample only counts if it contains every text from its brief. Repeat it with `python3 bench/bench.py`.

### Where the tokens went

Version 0.3 needs 26% fewer tokens than 0.2 on the same briefs (3,613 against 4,870). What cost the most, and what replaced it:

| Before | Claude tokens | Now | Claude tokens |
| --- | --- | --- | --- |
| `t13 c-mut` | 7 | `note` | 1 |
| `t28 bold num` | 6 | `big` | 1 |
| `c-mut` | 4 | `mut` | 2 |
| `r-full` | 3 | `round` | 1 |
| `row between` | 2 | `split` | 1 |
| `@800:hide` | 5 | `<hide` | 3 |
| `g12`, `p20` on nearly every box | 3 each | good default spacing | 0 |
| sidebar, page and section layout props | 10 to 25 | built in | 0 |

The compiler also accepts what models tend to write by habit, such as a `def` inside a screen or `stat Revenue | $48k` without the colon, because one repair round costs more than any abbreviation saves.

## Any CSS works

Common styles have short names (`note round soft p16 r12 bg-pri/10 hover:sh2 <cols1`). Everything else is `property=value`, any HTML or SVG tag is allowed, and a `css` block takes raw CSS such as keyframes.

## Compiler

One Rust binary of about 1.4 MB, with one dependency (`bumpalo`, for memory). The guide, icons and default styles are built in. `png` and `svg` also need Chrome or Chromium installed.

Compiling one example takes 27 to 56 µs, and a document with 200 dashboards 2.8 ms (medians, 4-core 2.1 GHz cloud machine). Measure it with `cargo run --release --example speed`.

## Limits

- SVG export covers fills, linear gradients, borders, shadows, text, icons and clipping. Backdrop blur, radial gradients and pseudo-elements are left out.
- Figma needs the mock's fonts installed or available as Google Fonts.
- Fonts load from Google Fonts, so an offline page falls back to system fonts.
