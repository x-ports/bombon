# Image editing

All commands take `<input> <output>` and choose output encoding from the output
extension. Decoding is detected by magic bytes, not by extension.

## convert

```bash
bombon convert photo.png photo.bmp
```

Supported output extensions: `.png`, `.jpg`, `.jpeg`, `.bmp`, `.ppm`, `.pgm`,
`.pam`. JPEG output is baseline 4:4:4 at quality 92 (use `ascii --quality` for
other JPEG quality values). Output to `.gif` returns an error because GIF is
decode-only.

## info

```bash
bombon info photo.jpg
# photo.jpg: 1920x1080 jpeg
```

Prints dimensions and detected format. It decodes the image fully to validate it.

## resize

```bash
bombon resize in.png out.png -w 800
bombon resize in.png out.png -w 800 -h 600 --filter bilinear
bombon resize in.png out.png -h 400 --filter nearest
```

| Option | Description |
| --- | --- |
| `-w`, `--width <n>` | Target width; height derived proportionally if omitted |
| `-h`, `--height <n>` | Target height; width derived proportionally if omitted |
| `--filter <f>` | `area` (default), `bilinear`, or `nearest` |

At least one of width/height is required. `area` uses premultiplied 16-bit
averaging and un-premultiplication, matching asciix's area resampler.

## crop

```bash
bombon crop in.png out.png --x 10 --y 20 --width 300 --height 200
```

`--x` and `--y` default to 0; `--width` and `--height` are required and must
be positive. The rectangle must fit inside the image (`--w`/`--h` aliases work).

## rotate

```bash
bombon rotate in.png out.png --degrees 90
bombon rotate in.png out.png --angle 270
bombon rotate in.png out.png --degrees -90   # same as 270
```

Supported angles normalize modulo 360 to 0, 90, 180, or 270 (clockwise).
Other angles return an error.

## flip

```bash
bombon flip in.png out.png --horizontal
bombon flip in.png out.png --vertical
```

Both flags may be combined to flip on both axes.

## grayscale and invert

```bash
bombon grayscale in.png out.png
bombon invert in.png out.png
```

Grayscale uses luminance `0.2126*R + 0.7152*G + 0.0722*B`. Invert replaces each
RGB channel with `255 - value`; alpha is preserved.

## adjust

```bash
bombon adjust in.png out.png --brightness 1.2 --contrast 1.3
bombon adjust dark.jpg out.png --auto-levels --clip 0.5 --gamma 1.1
```

| Option | Default | Effect |
| --- | --- | --- |
| `--contrast <n>` | `1.0` | Linear contrast around 128: `(v - 128) * n + 128` |
| `--brightness <n>` | `1.0` | Luminance gain multiplier |
| `--gamma <n>` | `1.0` | Gamma correction (`>1` brightens) |
| `--saturation <n>` | `1.0` | Chroma multiplier around luminance |
| `--auto-levels` | off | Histogram stretching with `--clip` percent clipping |
| `--clip <n>` | `0.5` | Clip percentage for auto-levels |

Contrast runs first on RGB. Then levels run only when auto-levels or a non-1
gamma/brightness/saturation is set, using the same luminance-preserving gain
algorithm as the ASCII tone controls.

## blur

```bash
bombon blur in.png out.png --radius 3
```

Two-pass separable box blur (horizontal then vertical) with edge clamping.
Radius must be 1..128; the kernel is `2*radius + 1` wide.
