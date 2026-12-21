# Supported formats and limits

Format detection on input uses magic bytes. Output format uses the extension.

## PNG

Decode:

- Color types 0 (gray), 2 (RGB), 3 (palette), 4 (gray+alpha), 6 (RGBA).
- Bit depths: 1/2/4/8/16 for gray and palette; 8/16 for RGB, gray+alpha, RGBA.
- `PLTE`, `tRNS` (palette, gray, RGB transparent keys), chunk CRC validation.
- All five filters (None, Sub, Up, Average, Paeth), including Adam7 interlacing.
- Own zlib/DEFLATE decoder: stored, fixed-Huffman, and dynamic-Huffman blocks,
  with Adler-32 verification.
- 16-bit samples are reduced to 8 bits by taking the high byte.

Encode:

- RGB (color type 2) when every pixel is opaque, otherwise RGBA (color type 6).
- 8-bit, non-interlaced, adaptive filter selection per row (5 candidates).
- Own DEFLATE encoder (LZ77 + fixed Huffman) and CRC-32 per chunk.

## BMP

Decode: DIB headers of 40 bytes or more; 1/4/8/16/24/32 bpp; BI_RGB,
BI_BITFIELDS, BI_ALPHABITFIELDS; RLE8 and RLE4; palette; top-down and
bottom-up rows. OS/2 BITMAPCOREHEADER (12 bytes) is not supported.

Encode: 24-bit BI_RGB, bottom-up, with 4-byte row padding.

## PNM / PAM

Decode:

- P1 (ASCII PBM), P2 (ASCII PGM), P3 (ASCII PPM).
- P4 (binary PBM), P5 (binary PGM), P6 (binary PPM).
- P7 PAM with depth 1..4 (gray, gray+alpha, RGB, RGBA).
- Comments, arbitrary `maxval` 1..65535 (scaled to 0..255), 1-byte or 2-byte
  big-endian binary samples.

Encode: PPM P6 (`.ppm`), PGM P5 (`.pgm`), PAM P7 RGBA (`.pam`).

## GIF

Decode: GIF87a/GIF89a, global and local color tables, graphic control
extension transparency, interlaced frames, LZW with variable code size
(1..11 minimum code size), logical-screen compositing.

Limits: only the first image frame is decoded; animation, disposal methods,
and background color compositing are ignored. Transparent pixels stay alpha 0.
GIF encoding is not implemented.

## JPEG

Decode: baseline sequential JPEG (SOF0/SOF1), 8-bit precision, 1 or 3
components, 4:4:4 / 4:2:2 / 4:2:0 and other integer sampling factors up to 4,
8/16-bit DQT, DHT, DRI restart intervals with RST markers, single interleaved
scan (or one scan for grayscale), own Huffman decoder, dequantization, 8x8
IDCT, YCbCr to RGB conversion with centered bilinear chroma upsampling.

Encode: baseline sequential JPEG (SOF0), 8-bit, 3 components at 4:4:4, standard
Annex K quantization and Huffman tables, quality scaling 1-100, own 8x8 FDCT
and entropy writer. `convert` uses quality 92; ASCII raster export exposes
`--quality`.

Limits: progressive (SOF2), arithmetic, lossless, hierarchical, and CMYK
JPEGs are rejected; multiple non-interleaved scans are rejected.

## ASCII raster export

`bombon ascii ... -o out.png|jpg` (or `-f png|jpg`) renders the character grid
to a real image without external tools:

- Cell raster size is 16x32 for styles with aspect 0.5 and 32x32 for CJK styles.
  The image is rendered directly at the scaled cell size, so `--px WxH` can
  upscale or downscale without a separate resampling pass.
- `blocks`, `quad`, and `braille` draw geometry (rectangles, quadrants, braille
  dots) with the cell foreground/background colors.
- Other styles sample an embedded grayscale glyph atlas (`src/ascii/raster/glyphs/font.bin`)
  generated from DejaVu Sans Mono, Hack Nerd Font and Noto Sans CJK SC/JP.
  Unknown characters fall back to `?`; ideographic space is blank.
- The glyph atlas is data only: no font shaping library or system font lookup
  is needed at runtime. See `src/ascii/raster/glyphs/NOTICE.txt` for font
  attribution.
- Raster output is opaque; background comes from `--bg` (default black).

## Common image behavior

- Internally images are straight RGBA8 (`Rgba { r, g, b, a }`).
- Alpha is preserved by editing operations and PNG/PAM; BMP and PPM/PGM drop
  alpha; ASCII rendering uses RGB channels (transparent pixels read as black).
- No external processes are launched; all codecs are implemented in this crate.
