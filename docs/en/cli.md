# CLI reference

## Synopsis

```
bombon ascii [options] image...
bombon [options] image...                 alias of ascii
bombon modes
bombon help | -h | --help
bombon version | -V | --version
```

Image commands (see [editing.md](editing.md)):

```
bombon convert <input> <output>
bombon info <image>
bombon resize <input> <output> -w N [-h N] [--filter area|bilinear|nearest]
bombon crop <input> <output> --x N --y N --width N --height N
bombon rotate <input> <output> --degrees 90|180|270
bombon flip <input> <output> --horizontal | --vertical
bombon grayscale <input> <output>
bombon invert <input> <output>
bombon adjust <input> <output> [options]
bombon blur <input> <output> --radius N
```

There is no TUI. Running `bombon` with no arguments prints the help.

## ASCII options

| Option | Description | Default |
| --- | --- | --- |
| `-m`, `--mode <mode>` | `ascii`, `short`, `shade`, `blocks`, `quad`, `braille`, `chinese`, `japanese`, `nerd` | `ascii` |
| `-w`, `--width <n>` | Width in character cells | terminal width (or `$COLUMNS`, then `80`) |
| `--height <n>` | Height in lines | proportional using the style cell aspect |
| `-o`, `--out <path>` | Output file or directory | standard output |
| `-f`, `--format <fmt>` | `term`, `txt`, `html`, `png`, `jpg` | inferred from `-o` |
| `--color` | Force 24-bit ANSI color | auto |
| `--no-color` | Disable color | auto |
| `--invert` | Invert luminance | off |
| `--threshold <n>` | Threshold 0-255 for blocks/quad/braille | `128` |
| `--ramp <text>` | Custom character ramp for ramp styles | style ramp |
| `--contrast` | Auto-levels (fix dark/flat images) | off |
| `--clip <n>` | Clip percentage for `--contrast` | `0.5` |
| `--gamma <n>` | Gamma correction (`>1` brightens) | `1.0` |
| `--brightness <n>` | Brightness multiplier | `1.0` |
| `--saturation <n>` | Saturation multiplier | `1.0` |
| `--dither` | Ordered 4x4 Bayer dithering | off |
| `-r`, `--recursive` | Expand directories recursively | off |
| `--preset <p>` | `logo` or `wallpaper` | none |
| `--list` | Print `file  WxH  mode` without drawing | off |
| `--px <n\|WxH>` | Raster output width or exact canvas (`png`/`jpg`) | native cell grid size |
| `--cover` | With `--px WxH`, crop to fill instead of letterboxing | off |
| `--bg <color>` | Raster background (`#rgb`, `#rrggbb`, names) | `#000000` |
| `--quality <n>` | JPEG quality 1-100 | `92` |

Options may appear before or after positional arguments. Use `--` to stop
option parsing. `--flag=value` is supported for value options.

## Format inference and color defaults

| Output | Format default | Color default |
| --- | --- | --- |
| `-o x.html` / `-f html` | `html` | on |
| `-o x.png` / `-f png` | `png` | on |
| `-o x.jpg` / `-f jpg` | `jpg` | on |
| `-o x.txt` / `-f txt` | `txt` | off |
| `-o x` (no extension) | `txt` | off |
| terminal / `-f term` | `term` | on only if stdout is a TTY |

`--color` and `--no-color` always override the automatic choice. Raster
formats (`png`/`jpg`) require `-o <file-or-directory>`; they cannot be printed
to stdout.

## Batch behavior

- Multiple input files or a directory: `-o dir/` writes one file per input,
  using the input basename plus `.html` or `.txt`.
- Without `-o`, each result is printed to stdout; multi-file runs also print
  `── file ──` headers to stderr.
- A directory input is expanded with image extensions: png, jpg, jpeg, gif,
  bmp, ppm, pgm, pbm, pam, pnm. Use `-r` to include subdirectories.
- If two inputs share a base name (for example `photo.png` and `photo.jpg`),
  later outputs get `-2`, `-3`, ... appended to avoid overwriting each other
  during the same run.

## Presets

| Preset | Fills only if not explicitly set |
| --- | --- |
| `logo` | `-m ascii`, `-w 64`, `--no-color` |
| `wallpaper` | `-m blocks`, `-w <terminal width>`, `--color` |

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Success |
| `1` | Runtime error: I/O, unsupported format, invalid range or combination |
| `2` | Usage error: unknown option, missing option value, bad syntax, no input |
