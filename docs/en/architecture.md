# Architecture

`bombon` is a single Cargo package with a library target (`src/lib.rs`) and a
binary target (`src/main.rs`). `Cargo.toml` has no dependencies.

## Layout

```
src/
  main.rs, lib.rs
  cli/
    mod.rs, args.rs, error.rs, help.rs
    ascii/  mod.rs, options.rs, batch.rs, input.rs, naming.rs, write.rs
    image/  mod.rs + one file per edit command + common.rs
  image/
    color.rs, raster.rs
    codec/
      mod.rs, save.rs, checksum.rs
      png/      chunks, info, sample, pixels, unfilter, interlace, filter, encode
      deflate/  bits, huffman, tables, dynamic, inflate, inflate_block, matcher, deflate
      bmp/      header, decode, rle, encode
      pnm/      tokens, decode, pbm, gray, rgb, pam, encode
      gif/      reader, lzw_bits, lzw, frame, decode
      jpeg/     markers, segments, qtables, sos, huffman, bits, zigzag, idct,
                state, plane, block, scan, color,
                encode/ bitwriter, color, dct, huffman, huffman_data, markers, quant, tables
    ops/        resize, resample, area, crop, rotate, flip, blur,
                grayscale, invert, levels, adjust
  ascii/
    mode.rs, options.rs, grid.rs, cells.rs, convert.rs
    render/     mod.rs, plain.rs, ansi.rs, html.rs
    raster/     mod.rs, size.rs, layout.rs, paint.rs, geom.rs, braille.rs,
                glyphs/ (mod.rs, font.bin)
  term/         mod.rs
```

Every Rust source file is at most 100 lines.

## Design notes

- `Image` is a flat RGBA8 buffer with row-major access and clamped sampling.
- Codecs convert to and from this common `Image`; the CLI never invokes
  external tools.
- Codec modules are independent: PNG depends on `deflate` and `checksum`, while
  BMP, PNM, GIF, and JPEG are self-contained plus shared `checksum`.
- The ASCII pipeline mirrors asciix: area resize (alpha-aware, Go-compatible),
  luminance-preserving levels, cell conversion per style, then plain/ANSI/HTML
  rendering.
- Raster export paints the same `Grid` directly at the target pixel size:
  geometric shapes for block styles, cached bilinear-scaled glyph masks for ramp
  styles, then PNG or JPEG encoding. JPEG uses the shared `zigzag` table and a
  compact baseline encoder.
- Terminal size and TTY detection use `extern "C"` FFI to `ioctl`/`isatty`
  from the system C library; no crate is needed.
- CLI parsing is a small custom interspersed option parser in `cli/args.rs`.
- Errors are plain `String` values converted to `CliError { code, msg }` at the
  CLI boundary.

## Tests

`tests/` contains integration tests grouped by feature:

- `codecs.rs`: PNG/BMP/PNM round trips, DEFLATE round trips, invalid signatures.
- `ops.rs`: rotate/flip/crop/resize, Go-compatible area average, tone/blur.
- `ascii.rs`: ramps, threshold/invert, blocks/quad/braille, HTML and auto-levels.
- `raster.rs`: raster layout/options, blocks and Japanese rendering, PNG/JPEG
  round trips.
- `raster_cli.rs`: PNG/JPG export through the CLI and required `-o` behavior.
- `cli.rs`: help/version/exit codes, end-to-end edit pipeline and ASCII output.

Run them with `cargo test`.
