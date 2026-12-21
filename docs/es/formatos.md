# Formatos soportados y límites

La detección de entrada usa bytes mágicos. La salida se elige por extensión.

## PNG

Lectura:

- Tipos de color 0 (gris), 2 (RGB), 3 (paleta), 4 (gris+alfa), 6 (RGBA).
- Profundidades: 1/2/4/8/16 para gris y paleta; 8/16 para RGB, gris+alfa y RGBA.
- `PLTE`, `tRNS` (paleta y claves transparentes de gris/RGB), validación de CRC
  por chunk.
- Los cinco filtros (None, Sub, Up, Average, Paeth), incluido entrelazado Adam7.
- Decodificador zlib/DEFLATE propio: bloques almacenados, Huffman fijo y Huffman
  dinámico, con verificación Adler-32.
- Las muestras de 16 bits se reducen a 8 tomando el byte alto.

Escritura:

- RGB (tipo 2) si todos los píxeles son opacos; si no, RGBA (tipo 6).
- 8 bits, sin entrelazado, selección adaptativa de filtro por fila (5 candidatos).
- Codificador DEFLATE propio (LZ77 + Huffman fijo) y CRC-32 por chunk.

## BMP

Lectura: cabeceras DIB de 40 bytes o más; 1/4/8/16/24/32 bpp; BI_RGB,
BI_BITFIELDS, BI_ALPHABITFIELDS; RLE8 y RLE4; paleta; filas de arriba-abajo y
de abajo-arriba. No se soporta BITMAPCOREHEADER de OS/2 (12 bytes).

Escritura: 24 bits BI_RGB, de abajo-arriba, con relleno a 4 bytes por fila.

## PNM / PAM

Lectura:

- P1 (PBM ASCII), P2 (PGM ASCII), P3 (PPM ASCII).
- P4 (PBM binario), P5 (PGM binario), P6 (PPM binario).
- P7 PAM con profundidad 1..4 (gris, gris+alfa, RGB, RGBA).
- Comentarios, `maxval` arbitrario 1..65535 (escalado a 0..255), muestras
  binarias de 1 o 2 bytes big-endian.

Escritura: PPM P6 (`.ppm`), PGM P5 (`.pgm`), PAM P7 RGBA (`.pam`).

## GIF

Lectura: GIF87a/GIF89a, tablas de color global y local, transparencia vía
extensión de control gráfico, fotogramas entrelazados, LZW con tamaño de código
variable (tamaño mínimo 1..11), composición sobre la pantalla lógica.

Límites: solo se decodifica el primer fotograma; se ignoran animación, métodos
de disposición y color de fondo. Los píxeles transparentes quedan con alfa 0.
No se implementa codificación GIF.

## JPEG

Lectura: JPEG secuencial baseline (SOF0/SOF1), 8 bits de precisión, 1 o 3
componentes, 4:4:4 / 4:2:2 / 4:2:0 y otros factores de muestreo enteros hasta 4,
DQT de 8/16 bits, DHT, intervalos de reinicio DRI con marcadores RST, un único
escaneo entrelazado (o uno para escala de grises), decodificador Huffman propio,
descuantización, IDCT 8x8 y conversión YCbCr a RGB con interpolación bilineal
centrada del croma.

Escritura: JPEG secuencial baseline (SOF0), 8 bits, 3 componentes en 4:4:4,
tablas de cuantización y Huffman estándar del Anexo K, escalado de calidad
1-100, FDCT 8x8 y escritor de entropía propios. `convert` usa calidad 92; la
exportación raster ASCII expone `--quality`.

Límites: se rechazan JPEG progresivo (SOF2), aritmético, sin pérdida,
jerárquico y CMYK; también varios escaneos no entrelazados.

## Exportación raster ASCII

`bombon ascii ... -o salida.png|jpg` (o `-f png|jpg`) dibuja la rejilla de
caracteres como imagen real sin herramientas externas:

- El tamaño de celda raster es 16x32 para estilos con aspecto 0.5 y 32x32 para
  estilos CJK. La imagen se dibuja directamente al tamaño de celda escalado,
  así `--px WxH` puede ampliar o reducir sin una pasada de remuestreo extra.
- `blocks`, `quad` y `braille` dibujan geometría (rectángulos, cuadrantes,
  puntos braille) con los colores de primer plano/fondo de la celda.
- Los demás estilos muestrean un atlas de glifos en escala de grises embebido
  (`src/ascii/raster/glyphs/font.bin`) generado desde DejaVu Sans Mono, Hack
  Nerd Font y Noto Sans CJK SC/JP. Los caracteres desconocidos usan `?` como
  respaldo; el espacio ideográfico queda en blanco.
- El atlas es solo datos: en ejecución no se necesita ninguna librería de
  fuentes ni búsqueda de fuentes del sistema. Ver
  `src/ascii/raster/glyphs/NOTICE.txt` para atribución de fuentes.
- La salida raster es opaca; el fondo sale de `--bg` (negro por defecto).

## Comportamiento común

- Internamente las imágenes son RGBA8 recto (`Rgba { r, g, b, a }`).
- Las operaciones de edición y PNG/PAM conservan alfa; BMP y PPM/PGM lo
  descartan; el render ASCII usa los canales RGB (los píxeles transparentes se
  leen como negro).
- No se lanzan procesos externos; todos los códecs están implementados en este crate.
