# bombon (English)

Pure-Rust CLI for image editing and image-to-ASCII art. Zero crates and zero
external binaries: no ImageMagick, Pango, ffmpeg, or Go.

## Guides

- [Installation](installation.md)
- [CLI reference](cli.md)
- [ASCII conversion and styles](ascii.md)
- [Image editing](editing.md)
- [Supported formats and limits](formats.md)
- [Architecture](architecture.md)

## Quick start

```bash
cargo build --release
make install                 # copies bombon to ~/.local/bin/bombon
bombon ascii photo.jpg -m japanese -w 100 --color
bombon ascii photo.jpg -m braille -w 120 --color -o art.html
bombon resize photo.jpg small.png -w 640
```

Spanish docs are in [../es/README.md](../es/README.md).
