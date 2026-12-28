# Conversión ASCII y estilos

## Estilos

| Modo | Glifos | Sub-píxeles por celda | Aspecto de celda | Notas |
| --- | --- | --- | --- | --- |
| `ascii` | rampa de 70 niveles | 1x1 | 0.5 | Clásico, mayor rango tonal |
| `short` | ` .:-=+*#%@` | 1x1 | 0.5 | 10 niveles, más limpio |
| `shade` | ` ░▒▓█` | 1x1 | 0.5 | Bloques de sombreado |
| `blocks` | `▀▄█` y espacio | 1x2 | 0.5 | Con `--color` usa fg/bg para reconstruir la imagen |
| `quad` | cuadrantes `▖▗▘▝▚▞` | 2x2 | 0.5 | 16 máscaras de 4 sub-píxeles umbralizados |
| `braille` | patrones braille | 2x4 | 0.5 | Mayor densidad espacial; auto-niveles y dithering por defecto |
| `chinese` | caracteres chinos | 1x1 | 1.0 | Glifos anchos ordenados por cobertura de tinta |
| `japanese` | kana + kanji | 1x1 | 1.0 | Glifos anchos ordenados por cobertura de tinta |
| `nerd` | iconos Nerd Font | 1x1 | 0.5 | Requiere una Nerd Font en la terminal |

`bombon modes` imprime esta lista. `--ramp` reemplaza la rampa en estilos ramp;
si tiene menos de dos runas vuelve a la rampa ASCII.

## Japonés o chino conservando el color

```bash
# Ver en terminal con color 24-bit
bombon ascii foto.jpg -m japanese -w 100 --color

# Guardar una página HTML autocontenida a color
bombon ascii foto.jpg -m japanese -w 100 -o japones.html

# Caracteres chinos, lote de todas las imágenes a HTML
bombon ascii *.jpg -m chinese -w 90 --color -f html -o salida/

# Texto plano: conserva ANSI solo si fuerzas --color
bombon ascii foto.jpg -m japanese -w 100 --color -o arte.txt
```

Notas para estilos CJK:

- La salida es UTF-8. La terminal o el navegador necesita una fuente con
  cobertura CJK (por ejemplo Noto Sans CJK JP/SC) para dibujar kana, kanji e
  ideogramas.
- Los glifos CJK ocupan aproximadamente el doble que los latinos en terminales;
  el estilo usa aspecto de celda `1.0`, así que el alto automático difiere de `ascii`.
- `--color` emite escapes ANSI `38;2;r;g;b` por glifo. En HTML las celdas llevan
  `color:#rrggbb`; en CJK y `blocks` también `background:#rrggbb` para
  compensar la cobertura de tinta y evitar imagenes oscuras.
- Los glifos CJK se eligen por su cobertura real de tinta (rampa ordenada) y
  activan auto-niveles por defecto si la imagen tiene rango tonal.
- `--no-color`, o un `.txt` sin `--color`, produce glifos planos.

## Controles de tono

El ajuste se calcula sobre luminancia y se aplica a RGB como ganancia, así se
preservan tono y saturación:

- `--contrast`: auto-niveles por histograma; `--clip` fija el porcentaje de recorte.
  `braille` y los estilos CJK lo activan solos cuando la imagen tiene rango tonal.
- `--gamma`: `salida = 255 * (entrada/255)^(1/gamma)`; valores >1 aclaran medios.
- `--brightness`: multiplicador posterior a gamma.
- `--saturation`: multiplicador de croma alrededor de la luminancia tras la ganancia.
- `--invert`: invierte luminancia (o el umbral en blocks/quad/braille).
- `--dither`: dithering Bayer 4x4 (ramps y umbral de blocks/quad/braille).
  `braille` lo activa por defecto; `--no-dither` lo desactiva.
- `--threshold`: corte para `blocks`, `quad` y `braille`.

## Resolución y remuestreo

La conversión redimensiona la fuente a `ancho * cols` por `alto * rows`
sub-píxeles con un filtro de área consciente de alfa compatible con Go, y luego
muestrea cada celda de terminal. Si se omite `--height`, se deriva de la
proporción de la imagen y del aspecto de celda.

## Exportación de imagen raster (PNG/JPG)

```bash
bombon ascii foto.jpg -m japanese -w 96 --color -o japones.png --px 1920
bombon ascii foto.jpg -m blocks -w 240 --color -o bloques.jpg --px 1920 --quality 92
bombon ascii foto.jpg -m japanese -w 96 --color -o arte.png --px 1920x1080 --cover --bg "#101820"
```

- `-f png` / `-f jpg`, o infiere el formato por la extensión `.png`/`.jpg`/
  `.jpeg` de `-o`. La salida debe ser archivo o directorio; los formatos raster
  no van a stdout.
- `--px <n>` escala la rejilla de celdas a ese ancho en píxeles conservando la
  proporción. `--px <W>x<H>` encaja en un lienzo exacto (con bordes `--bg`), o
  con `--cover` escala para cubrir y recorta el sobrante centrado.
- `--bg` acepta `#rgb`, `#rrggbb` o nombres `black`, `white`, `red`, `green`,
  `blue` (por defecto `#000000`). `--quality` fija la calidad JPEG (1-100, 92).
- `blocks`, `quad` y `braille` se dibujan geométricamente (rectángulos,
  cuadrantes y puntos braille). `ascii`, `short`, `shade`, `chinese`,
  `japanese` y `nerd` usan un atlas de glifos en escala de grises embebido
  (celdas 16x32 para aspecto 0.5, 32x32 para CJK). En color, `quad`, `braille`
  y CJK pintan fondo y trazo con dos tonos para conservar el brillo de la celda.
- Las imágenes de salida son PNG RGB(A) opaco o JPEG baseline 4:4:4 escritos
  por los códecs propios de bombon; no se invoca ningún rasterizador externo.

## Salida HTML

`-f html` genera un documento autónomo con fondo oscuro, un bloque `<pre>` y un
`<span style="color:#...">` por celda coloreada (más color de fondo en medios
bloques, cuadrantes, braille y CJK). La pila de fuentes usa Noto Sans CJK JP/SC
como respaldo para CJK. Las celdas vacías finales no se emiten.

## Ejemplos

```bash
bombon ascii foto.jpg -m braille --color
bombon ascii foto.jpg -m blocks -w 120 --color
bombon ascii logo.png --preset logo -o logo.txt
bombon ascii foto.jpg --preset wallpaper -o fondo.html
bombon ascii foto.jpg -m short --ramp " .#@" --dither
bombon ascii foto.jpg -w 40 --list
```
