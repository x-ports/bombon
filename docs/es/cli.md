# Referencia de la CLI

## Sinopsis

```
bombon ascii [opciones] imagen...
bombon [opciones] imagen...                alias directo de ascii
bombon modes
bombon help | -h | --help
bombon version | -V | --version
```

Comandos de imagen (ver [edicion.md](edicion.md)):

```
bombon convert <entrada> <salida>
bombon info <imagen>
bombon resize <entrada> <salida> -w N [-h N] [--filter area|bilinear|nearest]
bombon crop <entrada> <salida> --x N --y N --width N --height N
bombon rotate <entrada> <salida> --degrees 90|180|270
bombon flip <entrada> <salida> --horizontal | --vertical
bombon grayscale <entrada> <salida>
bombon invert <entrada> <salida>
bombon adjust <entrada> <salida> [opciones]
bombon blur <entrada> <salida> --radius N
```

No hay TUI. Ejecutar `bombon` sin argumentos muestra la ayuda.

## Opciones de ascii

| Opción | Descripción | Por defecto |
| --- | --- | --- |
| `-m`, `--mode <modo>` | `ascii`, `short`, `shade`, `blocks`, `quad`, `braille`, `chinese`, `japanese`, `nerd` | `ascii` |
| `-w`, `--width <n>` | Ancho en celdas de carácter | ancho de terminal (o `$COLUMNS`, luego `80`) |
| `--height <n>` | Alto en líneas | proporcional según el aspecto de celda del estilo |
| `-o`, `--out <ruta>` | Archivo o directorio de salida | salida estándar |
| `-f`, `--format <fmt>` | `term`, `txt`, `html`, `png`, `jpg` | inferido de `-o` |
| `--color` | Fuerza color ANSI 24-bit | automático |
| `--no-color` | Desactiva color | automático |
| `--invert` | Invierte luminancia | no |
| `--threshold <n>` | Umbral 0-255 para blocks/quad/braille | `128` |
| `--ramp <texto>` | Rampa personalizada para estilos ramp | rampa del estilo |
| `--contrast` | Auto-niveles (mejora imágenes oscuras/planas) | no |
| `--clip <n>` | Porcentaje de recorte para `--contrast` | `0.5` |
| `--gamma <n>` | Corrección gamma (`>1` aclara) | `1.0` |
| `--brightness <n>` | Multiplicador de brillo | `1.0` |
| `--saturation <n>` | Multiplicador de saturación | `1.0` |
| `--dither` | Dithering ordenado Bayer 4x4 | no |
| `-r`, `--recursive` | Expande directorios recursivamente | no |
| `--preset <p>` | `logo` o `wallpaper` | ninguno |
| `--list` | Muestra `archivo  WxH  modo` sin dibujar | no |
| `--px <n\|WxH>` | Ancho de salida raster o lienzo exacto (`png`/`jpg`) | tamaño nativo de celdas |
| `--cover` | Con `--px WxH`, recorta para llenar en vez de dejar bordes | no |
| `--bg <color>` | Fondo raster (`#rgb`, `#rrggbb`, nombres) | `#000000` |
| `--quality <n>` | Calidad JPEG 1-100 | `92` |

Las opciones pueden ir antes o después de los argumentos posicionales. Usa `--`
para cortar el parseo de opciones. Se admite `--flag=valor` en opciones con valor.

## Inferencia de formato y color por defecto

| Salida | Formato por defecto | Color por defecto |
| --- | --- | --- |
| `-o x.html` / `-f html` | `html` | sí |
| `-o x.png` / `-f png` | `png` | sí |
| `-o x.jpg` / `-f jpg` | `jpg` | sí |
| `-o x.txt` / `-f txt` | `txt` | no |
| `-o x` (sin extensión) | `txt` | no |
| terminal / `-f term` | `term` | solo si stdout es una TTY |

`--color` y `--no-color` siempre sobrescriben la elección automática. Los
formatos raster (`png`/`jpg`) requieren `-o <archivo-o-directorio>`; no se
imprimen a stdout.

## Lotes

- Varias imágenes o un directorio: `-o dir/` escribe un archivo por entrada con
  el nombre base más `.html` o `.txt`.
- Sin `-o`, cada resultado va a stdout; con varios archivos también se imprimen
  cabeceras `── archivo ──` en stderr.
- Un directorio se expande con extensiones de imagen: png, jpg, jpeg, gif, bmp,
  ppm, pgm, pbm, pam, pnm. Usa `-r` para incluir subdirectorios.
- Si dos entradas comparten nombre base (por ejemplo `foto.png` y `foto.jpg`),
  las salidas siguientes reciben `-2`, `-3`, ... para no sobrescribirse durante
  la misma ejecución.

## Presets

| Preset | Rellena solo lo que no hayas fijado explícitamente |
| --- | --- |
| `logo` | `-m ascii`, `-w 64`, `--no-color` |
| `wallpaper` | `-m blocks`, `-w <ancho de terminal>`, `--color` |

## Códigos de salida

| Código | Significado |
| --- | --- |
| `0` | Éxito |
| `1` | Error de ejecución: E/S, formato no soportado, rango o combinación inválida |
| `2` | Error de uso: opción desconocida, falta valor, sintaxis inválida, sin entradas |
