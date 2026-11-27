# Talk slides

Single source: `slides.md` (Markdown + [Marp](https://marp.app/)).

## `make` targets

From the repository root:

```bash
make help    # list the available targets
make slides  # build slides/slides.html
make serve   # start the Dioxus app on 0.0.0.0
```

## Preview

```bash
npx --yes @marp-team/marp-cli@latest --preview slides/slides.md
```

Or, in VS Code, with the **Marp for VS Code** extension: open `slides.md` and use the preview.

## Export

```bash
# standalone HTML (no dependencies)
make slides
# equivalent to:
npx --yes @marp-team/marp-cli@latest slides/slides.md -o slides/slides.html

# PDF (requires Chrome/Chromium installed)
npx --yes @marp-team/marp-cli@latest slides/slides.md --pdf -o slides/slides.pdf

# PPTX
npx --yes @marp-team/marp-cli@latest slides/slides.md --pptx -o slides/slides.pptx
```

## Structure

35 slides, aligned with the blocks of [`../docs/talk-webapps-rust-dioxus-axum.md`](../docs/talk-webapps-rust-dioxus-axum.md):

| Slide | Block | Min |
|-------|-------|-----|
| 1–2 | Opening and talk map | 1 |
| 3–6 | Why Rust on the web | 4 |
| 7–11 | Axum | 7 |
| 12–16 | Dioxus 0.7 | 9 |
| 17–22 | Fullstack and workspace structure | 8 |
| 23–25 | End-to-end demo | 6 |
| 26–29 | OIDC and sessions | 4 |
| 30–34 | Beyond the demo | 2 |
| 35 | Questions | — |

## Notes

- `<!-- ... -->` comments are speaker notes: they do not appear on the slides.
- The `<!-- _class: lead -->`, `<!-- _paginate: false -->`, `<!-- _header: '' -->` directives apply only to the current slide.
- The theme follows the Clearance360 palette: dark surfaces (`#080d09`), ivory text (`#f7f4ea`) and tricolour accents (green `#008c45`, ivory `#f4f5f0`, red `#cd212a`).
- The RED logo appears in the top-right corner of every slide, on an ivory chip to stay legible on the dark background.
