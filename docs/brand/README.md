# Brand assets

Source of truth for the visual identity. The full guide (colour tokens, type scale,
logo story) lives outside this repo in `~/Documents/Hakonfig/` (`WARNA.md`,
`CERITA-LOGO.md`, `tokens/`, `logo-svg/`, `favicon/`).

| File | What it is |
|---|---|
| `mark.svg` | The mark as SVG: H built from two bars plus a crossbar, one knob top-left and one maroon knob bottom-right. Strokes use `currentColor`, the knob uses `--logo-knob`, so one file works in both themes. |
| `mark-1024.png` | Raster master of the mark, transparent background. |
| `app-icon-1024.png` | App icon: the mark on the neutral canvas tile (`#faf7f2`). Source for `app/icons/`. |
| `app-icon-dark-1024.png` | Same icon for dark surfaces (white mark, `#dca3ac` knob). |

Rules that matter for the UI:

- The app icon is **not** a full brand tile. The mark stays ink coloured with a single
  maroon knob; the tile is just a neutral canvas so the shape survives at 16 px.
- Never recolour the mark per screen. It is ink (`--color-ink`) plus `--logo-knob`
  (`#8c3345` light, `#dca3ac` dark).
- The wordmark is Plus Jakarta Sans 800, already outlined in the lockup; do not retype it
  in another family.

Regenerating the desktop icons after changing the source:

The committed set lives in `app/icons/`: `32x32.png`, `64x64.png`,
`128x128.png`, `128x128@2x.png`, `icon.png` (512), `icon.icns` (macOS), and
`icon.ico` (Windows). They are derived from `app-icon-1024.png` with any icon
toolchain (e.g. ImageMagick for PNGs, `png2icons` or `iconutil` + `icotool`
for `.icns`/`.ico`). `scripts/package-linux.sh` reads the PNG sizes;
`scripts/package-macos.sh` reads `icon.icns`.
