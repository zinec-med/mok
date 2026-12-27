---
name: mok
description: Draw UI mocks, wireframes, app screens, dashboards, landing pages and clickable prototypes from a compact text language, and export them to HTML, PNG or editable SVG for Figma. Use when the user asks for a mockup, wireframe, screen design or UI idea, or mentions a .mok file.
---
Needs the `mok` command (`cargo install --path .` in the mok folder).

1. Run `mok prompt` and read it. It is the whole language.
2. Write the screens to one `.mok` file.
3. Run `mok check file.mok` and fix every line it names.
4. Run `mok png file.mok -o out`, look at the images, and fix what looks wrong.
5. Deliver: `mok build file.mok` (all frames), `mok build file.mok --proto` (clickable), or `mok svg file.mok -o out` (for Figma).

For changes, edit only the lines involved. Never rewrite the file. If a sidebar floats in the middle use `row stretch`; if a button is too wide add `self-start`; numbers are pixels.
