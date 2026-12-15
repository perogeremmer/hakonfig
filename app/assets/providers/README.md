# Provider & harness logos

Drop files here named exactly after the provider/harness **id**:

```
groq.svg  gemini.png  cerebras.svg  deepseek.svg  openrouter.svg
mistral.svg  together.png  nvidia.png  opencode-go.png  ollama.png
pi.svg  omp.svg  opencode.png  hermes.png
claude-code.png  codex.png  gemini-cli.png  aider.png  crush.png  qwen-code.png
```

Extension is `.svg` by default; `.png` files are picked up automatically. Marks
whose glyph is dark on transparency also ship a `<id>-dark.<ext>` variant (light
glyph) for the dark theme. `app/src/logos.rs` scans this folder at compile time
(rust-embed), so adding a logo only needs a rebuild.

Everything is **local**: the UI never points at a remote URL/CDN.

Rules the UI relies on:

- **Transparent background**, no baked-in white box. The tile behind each logo
  gets a tinted background, so a logo with its own backing plate looks wrong.
- Square viewBox (e.g. `0 0 24 24`) and no padding - the UI adds ~18% padding.
- Monochrome logos using `currentColor` would be ideal but full-color brand
  marks are fine too.

If a file is missing, the UI falls back to `custom.svg` (the OpenAI-compatible
mark), never to a two-letter monogram. Nothing breaks - logos can be added
incrementally.

Get marks from the vendor's official brand/press page, or from
[Simple Icons](https://simpleicons.org) (CC0-1.0). Record the source and license
of each file in `LICENSES.md` next to this README.
