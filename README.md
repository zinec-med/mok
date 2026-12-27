# mok

A markdown-like language for UI mocks, made for AI to write. Short to generate, drawn as real screens, exported to HTML, PNG or editable SVG for Figma.

```
theme pri#e4572e r14
@ phone p24 g14: Sign in
# Welcome back
c-mut: Sign in to see your orders.
input: Email | {mail} you@example.com
btn lg ->Home: Sign in
```

```bash
cargo install --path .
mok build examples/mobile.mok --proto
```

- **[PROMPT.md](PROMPT.md)**: the full language. Give it to any AI.
- **[AGENTS.md](AGENTS.md)**: workflow, fixes and API for coding agents.
- **[skill/mok](skill/mok/SKILL.md)**: a Claude Code skill. Copy the folder to `~/.claude/skills/`.

## Any CSS works

Common styles have short names (`p16 r12 bg-pri/10 hover:sh2 @800:cols1`). Everything else is `property=value`, any HTML or SVG tag is allowed, and a `css` block takes raw CSS such as keyframes.

## Compiler

One Rust binary of about 1.4 MB, with one dependency (`bumpalo`, for memory). The guide, icons and default styles are built in. `png` and `svg` also need Chrome or Chromium installed.

| Time | Earlier JavaScript version | Rust | Faster |
| --- | --- | --- | --- |
| One file, compile only | 0.5 to 2.2 ms | 0.04 to 0.13 ms | 14 to 18x |
| 200 screens in one document | 653 ms | 8.1 ms | 81x |
| `mok check examples/crm.mok`, whole command | 59 ms | 1.9 ms | 31x |

Medians on a 4-core 2.1 GHz cloud machine. Reproduce the first two with `cargo run --release --example speed`.

## Token cost

The same screens, written by the same model from the same content (o200k tokenizer; Claude's differs somewhat):

| Screen | mok | Tailwind HTML | HTML + CSS |
| --- | --- | --- | --- |
| Orders dashboard | 637 | 3,110 | 3,559 |
| Food app, 3 screens | 726 | 3,049 | 3,857 |
| Deal pipeline | 1,420 | 3,550 | 5,339 |
| **Total** | **2,783** | **9,709 (3.5x)** | **12,755 (4.6x)** |

The guide adds 1,412 input tokens per request, which prompt caching makes cheap. The saving is in output tokens, which are the slow and expensive ones. Reproduce with `bench/tokens.mjs`; the HTML versions are in `bench/baseline`.

`examples/crm.mok`, `fitness.mok` and `pricing.mok` were each written by a model from one sentence and PROMPT.md alone (one word corrected across the three).

## Limits

- SVG export covers fills, linear gradients, borders, shadows, text, icons and clipping. Backdrop blur, radial gradients and pseudo-elements are left out.
- Figma needs the mock's fonts installed or available as Google Fonts.
- Fonts load from Google Fonts, so an offline page falls back to system fonts.
