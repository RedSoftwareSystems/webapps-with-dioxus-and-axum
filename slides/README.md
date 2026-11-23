# Slide del talk

Sorgente unico: `slides.md` (Markdown + [Marp](https://marp.app/)).

## Target `make`

Dalla root del repository:

```bash
make help    # elenca i target disponibili
make slides  # genera slides/slides.html
make serve   # avvia l'app Dioxus su 0.0.0.0
```

## Anteprima

```bash
npx --yes @marp-team/marp-cli@latest --preview slides/slides.md
```

Oppure, in VS Code, con l'estensione **Marp for VS Code**: apri `slides.md` e usa l'anteprima.

## Export

```bash
# HTML autonomo (nessuna dipendenza)
make slides
# equivalente a:
npx --yes @marp-team/marp-cli@latest slides/slides.md -o slides/slides.html

# PDF (richiede Chrome/Chromium installato)
npx --yes @marp-team/marp-cli@latest slides/slides.md --pdf -o slides/slides.pdf

# PPTX
npx --yes @marp-team/marp-cli@latest slides/slides.md --pptx -o slides/slides.pptx
```

## Struttura

35 slide, allineate ai blocchi di [`../docs/talk-webapps-rust-dioxus-axum.md`](../docs/talk-webapps-rust-dioxus-axum.md):

| Slide | Blocco | Min |
|-------|--------|-----|
| 1–2 | Apertura e mappa del talk | 1 |
| 3–6 | Perché Rust nel web | 4 |
| 7–11 | Axum | 7 |
| 12–16 | Dioxus 0.7 | 9 |
| 17–22 | Fullstack e struttura workspace | 8 |
| 23–25 | Demo end-to-end | 6 |
| 26–29 | OIDC e sessioni | 4 |
| 30–34 | Oltre la demo | 2 |
| 35 | Domande | — |

## Note

- I commenti `<!-- ... -->` sono note per il relatore: non compaiono nelle slide.
- Le direttive `<!-- _class: lead -->`, `<!-- _paginate: false -->`, `<!-- _header: '' -->` valgono solo per la slide corrente.
- Il tema riprende la palette di Clearance360: superfici scure (`#080d09`), testo avorio (`#f7f4ea`) e accenti tricolore (verde `#008c45`, avorio `#f4f5f0`, rosso `#cd212a`).
- Il logo RED compare in alto a destra su ogni slide, su un chip avorio per restare leggibile sul fondo scuro.
