# Arquitectura

`bombon` es un único paquete Cargo con librería (`src/lib.rs`) y binario
(`src/main.rs`). `Cargo.toml` no tiene dependencias.

## Estructura

```
src/
  main.rs, lib.rs
  cli/
    mod.rs, args.rs, error.rs, help.rs
    ascii/  mod.rs, options.rs, batch.rs, input.rs, naming.rs, write.rs
    image/  mod.rs + un archivo por comando de edición + common.rs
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

Ningún archivo fuente Rust supera las 100 líneas.

## Notas de diseño

- `Image` es un búfer plano RGBA8 con acceso por filas y muestreo con clamp.
- Los códecs convierten desde y hacia esa `Image` común; la CLI nunca invoca
  herramientas externas.
- Los módulos de códecs son independientes: PNG depende de `deflate` y
  `checksum`; BMP, PNM, GIF y JPEG son autocontenidos más `checksum`.
- El pipeline ASCII replica a asciix: resize por área (consciente de alfa,
  compatible con Go), niveles que preservan luminancia, conversión por celda
  según estilo y render plano/ANSI/HTML.
- La exportación raster pinta la misma `Grid` directamente al tamaño de píxel
  destino: geometría para estilos de bloques, máscaras de glifos escaladas
  bilinealmente y cacheadas para estilos de rampa, y luego codificación PNG o
  JPEG. JPEG comparte la tabla `zigzag` con el decodificador y usa un
  codificador baseline compacto.
- El tamaño de terminal y la detección de TTY usan FFI `extern "C"` a
  `ioctl`/`isatty` de la libc del sistema, sin crates.
- El parseo de la CLI es un pequeño parser propio en `cli/args.rs`.
- Los errores son `String` que se convierten a `CliError { code, msg }` en la
  frontera de la CLI.

## Pruebas

`tests/` agrupa pruebas de integración por feature:

- `codecs.rs`: ida y vuelta PNG/BMP/PNM, ida y vuelta DEFLATE, firmas inválidas.
- `ops.rs`: rotate/flip/crop/resize, media por área compatible con Go, tono/blur.
- `ascii.rs`: rampas, umbral/inversión, blocks/quad/braille, HTML y auto-niveles.
- `raster.rs`: layout/opciones raster, render de bloques y japonés, ida y vuelta
  PNG/JPEG.
- `raster_cli.rs`: exportación PNG/JPG por CLI y requisito de `-o`.
- `cli.rs`: ayuda/versión/códigos de salida, pipeline completo de edición y ASCII.

Ejecutar con `cargo test`.
