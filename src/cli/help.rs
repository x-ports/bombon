use super::help_cmds::CMDS;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

const MAIN: &str = "\
Uso:
  bombon ascii|a [opciones] imagen...    imagenes a ASCII/HTML/PNG/JPG
  bombon [opciones] imagen...            alias directo de ascii
  bombon convert <entrada> <salida>      cambia de formato
  bombon info <imagen>                   formato y dimensiones
  bombon resize <entrada> <salida> -w N [-h N] [--filter area|bilinear|nearest]
  bombon crop <entrada> <salida> --x N --y N --width N --height N
  bombon rotate <entrada> <salida> --degrees 90|180|270
  bombon flip <entrada> <salida> --horizontal | --vertical
  bombon grayscale <entrada> <salida>
  bombon invert <entrada> <salida>
  bombon adjust <entrada> <salida> [opciones]
  bombon blur <entrada> <salida> --radius N
  bombon modes | --modes                 lista los estilos ascii
  bombon help [comando]                  ayuda general o de un comando
  bombon version | -V | --version        version

Opciones de ascii (bombon ascii --help):
  -m, --mode <modo>       ascii|short|shade|blocks|quad|braille|chinese|japanese|nerd
  -w, --width <n>         ancho en celdas (por defecto terminal)
      --height <n>        alto en lineas (por defecto proporcional al aspecto)
  -o, --out <ruta>        archivo o directorio (sin -o: stdout, nunca raster)
  -f, --format <fmt>      term|txt|html|png|jpg (por defecto inferido de -o)
      --color/--no-color  fuerza o desactiva color 24-bit
      --invert            invierte luminancia (o el umbral en blocks/quad/braille)
      --threshold <n>     umbral 0-255 para blocks/quad/braille (por defecto 128)
      --ramp <texto>      rampa personalizada para estilos ramp
      --contrast          auto-niveles (braille y CJK ya lo activan si hay rango)
      --clip <n>          % de recorte para --contrast/auto-niveles (0.5)
      --gamma <n>         gamma (>1 aclara, por defecto 1.0)
      --brightness <n>    multiplicador de brillo (por defecto 1.0)
      --saturation <n>    multiplicador de saturacion (por defecto 1.0)
      --dither            dither Bayer 4x4 en ramps y umbral blocks/quad/braille
      --no-dither         desactiva el dithering automatico de braille
  -r, --recursive         expande directorios recursivamente
      --preset <p>        logo|wallpaper (solo rellena lo no fijado explicitamente)
      --list              muestra 'archivo  WxH  modo' sin dibujar
  -h, --help              muestra esta ayuda

Exportacion raster (png/jpg):
      --px <n|WxH>        ancho final o lienzo exacto (p. ej. 1920 o 1920x1080)
      --cover             con --px WxH recorta para llenar el lienzo
      --bg <color>        fondo: #rgb, #rrggbb, black|white|red|green|blue (#000000)
      --quality <n>       calidad JPEG 1-100 (por defecto 92)

Opciones de comandos de imagen (usar --help tras el comando):
  resize:  -w, --width <n>; -h, --height <n>; --filter area|bilinear|nearest (area)
  crop:    --x N --y N; --width/-w N; --height/-h N
  rotate:  --degrees N | --angle N (90, 180, 270)
  flip:    --horizontal | --vertical
  adjust:  --brightness <n> --contrast <n> --gamma <n> --saturation <n>
           --auto-levels [--clip <n>]
  blur:    -r, --radius <n> (>=1)
  convert, info, grayscale, invert: sin opciones adicionales

Notas:
  - Las opciones pueden ir antes o despues de los argumentos; --flag=valor vale.
  - Usa -- para cortar el parseo de opciones.
  - En resize/crop, -h es --height; usa --help o 'bombon help <comando>' para ayuda.
  - Formatos: lee PNG, BMP, PNM/PAM, GIF y JPEG; escribe PNG, BMP, PPM, PGM, PAM y JPEG.
  - ASCII raster PNG/JPG con rasterizador, glifos y codecs propios (sin magick/ffmpeg).
";

pub fn print_help() {
    println!("bombon {VERSION} - edicion de imagenes y arte ASCII (Rust puro)\n");
    print!("{MAIN}");
}

pub fn print_cmd(cmd: &str) {
    if cmd == "ascii" || cmd == "a" {
        print_help();
        return;
    }
    for (name, text) in CMDS {
        if *name == cmd {
            println!("{text}");
            return;
        }
    }
    print_help();
}

pub fn print_modes() {
    println!("Estilos disponibles:");
    for m in crate::ascii::mode::modes() {
        println!("  {:<8} {} ({}x{}, {})", m.name, m.desc, m.cols, m.rows, m.kind);
    }
}
