# bombon (Español)

CLI de edición de imágenes y conversión de imágenes a arte ASCII en Rust puro.
Cero crates y cero binarios externos: sin ImageMagick, Pango, ffmpeg ni Go.

## Guías

- [Instalación](instalacion.md)
- [Referencia de la CLI](cli.md)
- [Conversión ASCII y estilos](ascii.md)
- [Edición de imágenes](edicion.md)
- [Formatos soportados y límites](formatos.md)
- [Arquitectura](arquitectura.md)

## Inicio rápido

```bash
cargo build --release
make install                 # copia bombon a ~/.local/bin/bombon
bombon ascii foto.jpg -m japanese -w 100 --color
bombon ascii foto.jpg -m braille -w 120 --color -o arte.html
bombon resize foto.jpg pequena.png -w 640
```

Documentación en inglés: [../en/README.md](../en/README.md).
