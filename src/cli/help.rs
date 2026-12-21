pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn print_help() {
    println!("bombon {VERSION} - edicion de imagenes y arte ASCII (Rust puro)");
    println!();
    println!("Uso:");
    println!("  bombon ascii [opciones] imagen...            imagenes a ASCII");
    println!("  bombon [opciones] imagen...                  alias directo de ascii");
    println!("  bombon convert <entrada> <salida>            cambia de formato");
    println!("  bombon info <imagen>                         formato y dimensiones");
    println!("  bombon resize <entrada> <salida> -w N [-h N] [--filter area|bilinear|nearest] (def. area)");
    println!("  bombon crop <entrada> <salida> --x N --y N --width N --height N");
    println!("  bombon rotate <entrada> <salida> --degrees 90|180|270");
    println!("  bombon flip <entrada> <salida> --horizontal | --vertical");
    println!("  bombon grayscale <entrada> <salida>");
    println!("  bombon invert <entrada> <salida>");
    println!("  bombon adjust <entrada> <salida> [ajustes]");
    println!("  bombon blur <entrada> <salida> --radius N");
    println!("  bombon modes                                 lista los estilos");
    println!("  bombon help | version");
    println!();
    println!("Opciones de ascii:");
    println!("  -m, --mode <modo>       ascii|short|shade|blocks|quad|braille|chinese|japanese|nerd");
    println!("  -w, --width <n>         ancho en caracteres (por defecto terminal)");
    println!("      --height <n>        alto en lineas (por defecto proporcional)");
    println!("  -o, --out <ruta>        archivo o directorio de salida");
    println!("  -f, --format <fmt>      term | txt | html | png | jpg");
    println!("      --color/--no-color  fuerza o desactiva color 24-bit");
    println!("      --invert            invierte la luminancia");
    println!("      --threshold <n>     umbral 0-255 (por defecto 128)");
    println!("      --ramp <texto>      rampa personalizada (modos ramp)");
    println!("      --contrast          auto-niveles");
    println!("      --clip <n>          recorte para --contrast (por defecto 0.5)");
    println!("      --gamma <n>         gamma (por defecto 1.0)");
    println!("      --brightness <n>    brillo multiplicador (por defecto 1.0)");
    println!("      --saturation <n>    saturacion multiplicador (por defecto 1.0)");
    println!("      --dither            dithering ordenado");
    println!("  -r, --recursive         expande directorios recursivamente");
    println!("      --preset <p>        logo | wallpaper");
    println!("      --list              solo muestra dimensiones y modo");
    println!();
    println!("Exportacion de imagen (png/jpg):");
    println!("      --px <n|WxH>        ancho final o lienzo exacto (p. ej. 1920 o 3840x2160)");
    println!("      --cover             recorta para llenar el lienzo");
    println!("      --bg <color>        color de fondo (por defecto #000000)");
    println!("      --quality <n>       calidad JPEG 1-100 (por defecto 92)");
    println!();
    println!("Ajustes de adjust:");
    println!("      --brightness <n> --contrast <n> --gamma <n> --saturation <n>");
    println!("      --auto-levels [--clip <n>]");
    println!();
    println!("Formatos: lee PNG, BMP, PNM/PAM, GIF y JPEG; escribe PNG, BMP, PPM, PGM, PAM y JPEG.");
    println!("ASCII raster PNG/JPG con rasterizador, glifos y codecs propios (sin magick/ffmpeg).");
}

pub fn print_modes() {
    println!("Estilos disponibles:");
    for m in crate::ascii::mode::modes() {
        println!("  {:<8} {} ({}x{}, {})", m.name, m.desc, m.cols, m.rows, m.kind);
    }
}
