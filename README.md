# Bombon cli

Edicion de imagenes y arte ASCII desde la terminal, en **Rust puro**: cero
crates y cero binarios externos (nada de ImageMagick, Pango, ffmpeg ni Go).

- Decodifica y codifica imagenes con codecs propios (incluido JPEG y export
  raster ASCII a PNG/JPG).
- Edita imagenes por CLI: convertir, redimensionar, recortar, rotar, voltear,
  escala de grises, invertir, ajustar tono/color y desenfocar.
- Convierte imagenes a ASCII con los estilos y opciones de asciix, a terminal,
  TXT, HTML o como imagen PNG/JPG con color y glifos (ASCII, CJK, Nerd).

## Compilar e instalar

```bash
cargo build --release
make install                 # copia bombon a ~/.local/bin/bombon (PREFIX para cambiar)
# o: cargo install --path . --locked
./target/release/bombon help
cargo test
```

No hay dependencias en `Cargo.toml`. Documentacion completa separada por idioma:
[docs/en/README.md](docs/en/README.md) (English) y
[docs/es/README.md](docs/es/README.md) (Espanol).

## Formatos

| Formato | Lectura | Escritura |
| --- | --- | --- |
| PNG | 1/2/4/8/16 bits; gris, RGB, paleta, gris+alfa, RGBA; tRNS; Adam7 | RGB/RGBA 8 bits con DEFLATE y filtros propios |
| BMP | 1/4/8/16/24/32 bits; paleta; BI_RGB, BITFIELDS, RLE8, RLE4 | 24 bits sin compresion |
| PNM | P1-P7 (PBM, PGM, PPM, PAM en ASCII/binario, 8/16 bits) | PPM (P6), PGM (P5), PAM (P7 RGBA) |
| GIF | primer fotograma, LZW, entrelazado, transparencia | solo lectura |
| JPEG | baseline secuencial (SOF0/SOF1), 1 o 3 componentes, 4:4:4/4:2:2/4:2:0, reinicio RST | baseline 4:4:4 con calidad configurable |

Limitaciones: JPEG progresivo no esta soportado; GIF animado usa el primer
fotograma; GIF no se codifica.

## Edicion de imagenes

```bash
bombon info foto.png
bombon convert foto.png foto.jpg
bombon resize foto.png salida.png -w 800               # alto proporcional
bombon resize foto.png salida.png -w 800 -h 600 --filter area
bombon crop foto.png salida.png --x 10 --y 20 --width 300 --height 200
bombon rotate foto.png salida.png --degrees 90          # 90, 180, 270
bombon flip foto.png salida.png --horizontal
bombon flip foto.png salida.png --vertical
bombon grayscale foto.png salida.png
bombon invert foto.png salida.png
bombon adjust foto.png salida.png --brightness 1.2 --contrast 1.3 --gamma 1.1 --saturation 1.4
bombon adjust foto.png salida.png --auto-levels --clip 0.5
bombon blur foto.png salida.png --radius 3
```

`resize` acepta `--filter area` (por defecto), `bilinear` o `nearest`.
`adjust` aplica contraste lineal primero y luego el mismo ajuste de niveles de
asciix (ganancia sobre luminancia para preservar tono).

## ASCII

```bash
bombon foto.png                                  # modo ascii, ancho de terminal
bombon ascii foto.png -m braille --color         # detalle maximo + color 24-bit
bombon ascii foto.png -m blocks -w 120 --color
bombon ascii foto.png -m japanese -w 96 --color -o japones.png --px 1920
bombon ascii foto.png -m blocks -w 240 --color -o bloques.jpg --px 1920
bombon ascii logo.png --preset logo -o logo.txt  # ascii, 64 cols, sin color
bombon ascii *.png -w 80 -o salida/ -f html      # lote a HTML
bombon ascii *.png -m japanese -w 96 --color -f png -o salida/   # lote a PNG
bombon ascii ~/Imagenes -r -o salida/            # directorios recursivos
bombon ascii foto.png -w 40 --color | less -R
bombon modes
```

Export raster: `-f png|jpg` (o extension `.png`/`.jpg` en `-o`), `--px <n|WxH>`,
`--cover`, `--bg <color>`, `--quality <n>`. Los modos `blocks`, `quad` y
`braille` se dibujan geometricamente; `ascii`, `short`, `shade`, `chinese`,
`japanese` y `nerd` usan un atlas de glifos propio embebido.

Opciones: `-m/--mode`, `-w/--width`, `--height`, `-o/--out`, `-f/--format`
(`term`, `txt`, `html`, `png`, `jpg`), `--color`, `--no-color`, `--invert`,
`--threshold`, `--ramp`, `--contrast`, `--clip`, `--gamma`, `--brightness`,
`--saturation`, `--dither`, `--no-dither`, `-r/--recursive`,
`--preset logo|wallpaper`, `--list`, `--px`, `--cover`, `--bg`, `--quality`.

Estilos: `ascii`, `short`, `shade`, `blocks`, `quad`, `braille`, `chinese`,
`japanese`, `nerd`.

El color por defecto depende del destino: activo en HTML, PNG/JPG y terminal
interactiva, desactivado en `.txt`; `--color`/`--no-color` lo fuerzan.

## Arquitectura

```
src/
  cli/                 parseo de opciones, subcomandos, ayuda
    ascii/             opciones, expansion de entradas, lote y salida
    image/             un archivo por operacion de edicion
  image/
    color.rs raster.rs representacion RGBA
    codec/
      png/ deflate/    PNG + zlib/DEFLATE (inflate y deflate propios)
      bmp/ pnm/        BMP (incl. RLE) y PNM/PAM
      gif/ jpeg/       GIF LZW y JPEG baseline (decodificador y codificador)
      checksum.rs      CRC32 y Adler32
    ops/               resize, crop, rotate, flip, blur, niveles, etc.
  ascii/
    mode.rs            estilos y rampas
    convert.rs cells.rs grid.rs
    render/            plain, ANSI y HTML
    raster/            rasterizador PNG/JPG, geometria y atlas de glifos
  term/                ancho de terminal y TTY via libc (FFI, sin crates)
```

Cada archivo fuente tiene como maximo 100 lineas. Las pruebas de integracion
estan en `tests/` (`codecs`, `ops`, `ascii`, `raster`, `cli`).

## Licencia

Copyright (C) 2026 x@xscriptor.com

Este proyecto se distribuye bajo la GNU General Public License, version 3 o
posterior (`GPL-3.0-or-later`). Consulta [LICENSE](LICENSE).
