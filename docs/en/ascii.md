# ASCII conversion and styles

## Styles

| Mode | Glyphs | Sub-pixels per cell | Cell aspect | Notes |
| --- | --- | --- | --- | --- |
| `ascii` | 70-level ramp | 1x1 | 0.5 | Classic, widest tonal range |
| `short` | ` .:-=+*#%@` | 1x1 | 0.5 | 10 levels, cleaner |
| `shade` | ` ░▒▓█` | 1x1 | 0.5 | Shading blocks |
| `blocks` | `▀▄█` and space | 1x2 | 0.5 | With `--color` uses fg/bg to rebuild the image |
| `quad` | quadrants `▖▗▘▝▚▞` | 2x2 | 0.5 | 16 masks from 4 thresholded sub-pixels |
| `braille` | braille patterns | 2x4 | 0.5 | Highest spatial density; auto-levels and dither on by default |
| `chinese` | Chinese characters | 1x1 | 1.0 | Wide glyphs ordered by ink coverage |
| `japanese` | kana + kanji | 1x1 | 1.0 | Wide glyphs ordered by ink coverage |
| `nerd` | Nerd Font icons | 1x1 | 0.5 | Requires a Nerd Font in the terminal |

`bombon modes` prints this list. A custom `--ramp` replaces the ramp for ramp
styles; if it has fewer than two runes it falls back to the ASCII ramp.

## Japanese or Chinese with color

```bash
# Show on terminal with 24-bit color
bombon ascii photo.jpg -m japanese -w 100 --color

# Save a colored, self-contained HTML page
bombon ascii photo.jpg -m japanese -w 100 -o japanese.html

# Chinese characters, batch all images into HTML files
bombon ascii *.jpg -m chinese -w 90 --color -f html -o salida/

# Plain text keeps ANSI color only if you force it
bombon ascii photo.jpg -m japanese -w 100 --color -o art.txt
```

Notes for CJK styles:

- Output is UTF-8. The terminal or browser needs a font with CJK coverage
  (for example Noto Sans CJK JP/SC) to draw kana, kanji, and CJK ideographs.
- CJK glyphs are roughly twice as wide as Latin glyphs in terminals; the style
  uses cell aspect `1.0`, so the automatic line height differs from `ascii`.
- `--color` emits ANSI `38;2;r;g;b` foreground escapes per glyph. In HTML the
  cells get `color:#rrggbb`; CJK and `blocks` also carry `background:#rrggbb`
  to compensate for glyph ink coverage and avoid dark images.
- CJK glyphs are chosen by real ink coverage (ordered ramp) and enable
  auto-levels by default when the image has tonal range.
- `--no-color` or writing a `.txt` without `--color` produces plain glyphs.

## Tone controls

The tone transfer is computed on luminance and applied to RGB as a gain, so hue
and saturation are preserved:

- `--contrast`: histogram auto-levels; `--clip` sets the clipping percentage.
  `braille` and CJK styles enable it automatically when the image has tonal range.
- `--gamma`: `out = 255 * (in/255)^(1/gamma)`; values above 1 brighten midtones.
- `--brightness`: multiplier after gamma.
- `--saturation`: chroma multiplier around luminance after the gain.
- `--invert`: flips luminance (or flips the threshold for blocks/quad/braille).
- `--dither`: 4x4 Bayer dithering (ramps and blocks/quad/braille threshold).
  `braille` enables it by default; `--no-dither` turns it off.
- `--threshold`: cutoff for `blocks`, `quad`, and `braille`.

## Resolution and resampling

Conversion resizes the source to `width * cols` by `height * rows` sub-pixels
with a Go-compatible alpha-aware area filter, then samples each terminal cell.
If `--height` is omitted it is derived from the image ratio and cell aspect.

## Raster image export (PNG/JPG)

```bash
bombon ascii photo.jpg -m japanese -w 96 --color -o japanese.png --px 1920
bombon ascii photo.jpg -m blocks -w 240 --color -o blocks.jpg --px 1920 --quality 92
bombon ascii photo.jpg -m japanese -w 96 --color -o art.png --px 1920x1080 --cover --bg "#101820"
```

- `-f png` / `-f jpg`, or infer the format from a `.png`/`.jpg`/`.jpeg` `-o`
  path. Output must be a file or directory; raster formats cannot go to stdout.
- `--px <n>` scales the cell grid to that pixel width keeping aspect ratio.
  `--px <W>x<H>` fits inside an exact canvas (letterboxed with `--bg`), or with
  `--cover` scales to cover and crops the overflow centered.
- `--bg` accepts `#rgb`, `#rrggbb`, or names `black`, `white`, `red`, `green`,
  `blue` (default `#000000`). `--quality` sets JPEG quality (1-100, default 92).
- `blocks`, `quad`, and `braille` are drawn geometrically (rectangles, quadrants
  and braille dots). `ascii`, `short`, `shade`, `chinese`, `japanese`, and
  `nerd` use an embedded grayscale glyph atlas (16x32 cells for aspect 0.5
  styles, 32x32 for CJK). In color mode, `quad`, `braille`, and CJK paint
  foreground and background with two tones to preserve each cell's brightness.
- Output images are opaque RGB(A) PNG or baseline 4:4:4 JPEG written by
  bombon's own codecs; no external rasterizer is invoked.

## HTML output

`-f html` emits a standalone document with a dark background, a `<pre>` block,
and one `<span style="color:#...">` per colored cell (plus background color for
half blocks, quadrants, braille, and CJK). The font stack falls back to Noto
Sans CJK JP/SC for CJK output. Trailing blank cells are not emitted.

## Examples

```bash
bombon ascii photo.jpg -m braille --color
bombon ascii photo.jpg -m blocks -w 120 --color
bombon ascii logo.png --preset logo -o logo.txt
bombon ascii photo.jpg --preset wallpaper -o bg.html
bombon ascii photo.jpg -m short --ramp " .#@" --dither
bombon ascii photo.jpg -w 40 --list
```
