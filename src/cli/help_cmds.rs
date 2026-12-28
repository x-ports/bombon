// Ayuda por comando para --help y `bombon help <comando>`.

pub const CMDS: &[(&str, &str)] = &[
    ("convert", "uso: bombon convert <entrada> <salida>\n  Sin opciones: convierte el formato segun la extension de salida."),
    ("info", "uso: bombon info <imagen>\n  Muestra 'archivo: ANCHOxALTO formato'."),
    ("resize", "uso: bombon resize <entrada> <salida> (-w N | -h N | --width N | --height N) [--filter area|bilinear|nearest]\n  -w, --width <n>   ancho destino (alto proporcional si falta)\n  -h, --height <n>  alto destino (ancho proporcional si falta)\n  --filter <f>      area (defecto), bilinear o nearest"),
    ("crop", "uso: bombon crop <entrada> <salida> --x N --y N (--width N | -w N) (--height N | -h N)\n  --x, --y          origen (defecto 0)\n  --width/-w        ancho del recorte (obligatorio, >0)\n  --height/-h       alto del recorte (obligatorio, >0)"),
    ("rotate", "uso: bombon rotate <entrada> <salida> (--degrees N | --angle N)\n  Angulos: 0, 90, 180, 270 (o multiplos normalizados; sentido horario)."),
    ("flip", "uso: bombon flip <entrada> <salida> [--horizontal] [--vertical]\n  Puede combinar ambos flags."),
    ("grayscale", "uso: bombon grayscale <entrada> <salida>\n  Sin opciones adicionales."),
    ("invert", "uso: bombon invert <entrada> <salida>\n  Sin opciones adicionales."),
    ("adjust", "uso: bombon adjust <entrada> <salida> [--brightness n] [--contrast n] [--gamma n] [--saturation n] [--auto-levels] [--clip n]\n  --brightness  ganancia (1.0)\n  --contrast    contraste lineal, no flag (1.0)\n  --gamma       gamma (>1 aclara, 1.0)\n  --saturation  croma (1.0)\n  --auto-levels estiramiento por histograma\n  --clip        % de recorte para auto-levels (0.5)"),
    ("blur", "uso: bombon blur <entrada> <salida> (-r N | --radius N)\n  Radio 1..128; box blur separable de dos pasadas."),
    ("modes", "uso: bombon modes | --modes\n  Lista los estilos ascii disponibles."),
];

