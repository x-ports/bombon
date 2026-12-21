# Edición de imágenes

Todos los comandos toman `<entrada> <salida>` y eligen la codificación de salida
por la extensión. La entrada se detecta por bytes mágicos, no por extensión.

## convert

```bash
bombon convert foto.png foto.bmp
```

Extensiones de salida soportadas: `.png`, `.jpg`, `.jpeg`, `.bmp`, `.ppm`,
`.pgm`, `.pam`. La salida JPEG es baseline 4:4:4 con calidad 92 (usa
`ascii --quality` para otras calidades JPEG). Escribir a `.gif` devuelve error
porque GIF es solo de lectura.

## info

```bash
bombon info foto.jpg
# foto.jpg: 1920x1080 jpeg
```

Muestra dimensiones y formato detectado. Decodifica la imagen completa para
validarla.

## resize

```bash
bombon resize in.png out.png -w 800
bombon resize in.png out.png -w 800 -h 600 --filter bilinear
bombon resize in.png out.png -h 400 --filter nearest
```

| Opción | Descripción |
| --- | --- |
| `-w`, `--width <n>` | Ancho destino; el alto se deriva proporcionalmente si falta |
| `-h`, `--height <n>` | Alto destino; el ancho se deriva proporcionalmente si falta |
| `--filter <f>` | `area` (por defecto), `bilinear` o `nearest` |

Se requiere al menos ancho o alto. `area` usa media ponderada con alfa en 16
bits premultiplicado y des-premultiplicado, igual que el resizeArea de asciix.

## crop

```bash
bombon crop in.png out.png --x 10 --y 20 --width 300 --height 200
```

`--x` e `--y` por defecto 0; `--width` y `--height` son obligatorios y positivos.
El rectángulo debe caber en la imagen (los alias `--w`/`--h` funcionan).

## rotate

```bash
bombon rotate in.png out.png --degrees 90
bombon rotate in.png out.png --angle 270
bombon rotate in.png out.png --degrees -90   # equivale a 270
```

Ángulos soportados: múltiplos de 90 normalizados módulo 360 (0, 90, 180, 270,
en sentido horario). Otros ángulos devuelven error.

## flip

```bash
bombon flip in.png out.png --horizontal
bombon flip in.png out.png --vertical
```

Ambos flags pueden combinarse para voltear en ambos ejes.

## grayscale e invert

```bash
bombon grayscale in.png out.png
bombon invert in.png out.png
```

Escala de grises usa luminancia `0.2126*R + 0.7152*G + 0.0722*B`. Invertir
reemplaza cada canal RGB por `255 - valor`; conserva alfa.

## adjust

```bash
bombon adjust in.png out.png --brightness 1.2 --contrast 1.3
bombon adjust oscura.jpg out.png --auto-levels --clip 0.5 --gamma 1.1
```

| Opción | Por defecto | Efecto |
| --- | --- | --- |
| `--contrast <n>` | `1.0` | Contraste lineal alrededor de 128: `(v - 128) * n + 128` |
| `--brightness <n>` | `1.0` | Multiplicador de ganancia de luminancia |
| `--gamma <n>` | `1.0` | Corrección gamma (`>1` aclara) |
| `--saturation <n>` | `1.0` | Multiplicador de croma alrededor de la luminancia |
| `--auto-levels` | no | Estiramiento por histograma con recorte `--clip` por ciento |
| `--clip <n>` | `0.5` | Porcentaje de recorte para auto-niveles |

El contraste corre primero sobre RGB. Luego los niveles corren solo si hay
auto-levels o gamma/brillo/saturación distintos de 1, con el mismo algoritmo de
ganancia que preserva tono que los controles de tono de ASCII.

## blur

```bash
bombon blur in.png out.png --radius 3
```

Box blur separable de dos pasadas (horizontal y vertical) con clamp en bordes.
El radio debe ser 1..128; el kernel mide `2*radio + 1`.
