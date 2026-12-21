# Instalación

## Requisitos

- Toolchain estable de Rust con soporte de edición 2024 (probado con Rust 1.100).
- `bombon` no necesita librerías ni herramientas externas en tiempo de
  ejecución. La única FFI es `ioctl`/`isatty` de la libc del sistema para
  detectar el tamaño y si la salida es una terminal.

## Compilar desde el código

```bash
cd bombon
cargo build --release
./target/release/bombon version
```

## Instalar el binario

### Opción 1: Makefile (recomendada)

```bash
make install
# instala en ~/.local/bin/bombon
```

Puedes elegir otro prefijo:

```bash
make install PREFIX="$HOME/.cargo/bin"
make install PREFIX="/usr/local/bin"   # puede pedir sudo para crear/instalar
```

Asegúrate de que el prefijo esté en tu `PATH`:

```bash
export PATH="$HOME/.local/bin:$PATH"
bombon version
```

### Opción 2: copia manual

```bash
install -Dm755 target/release/bombon "$HOME/.local/bin/bombon"
```

### Opción 3: cargo install

```bash
cargo install --path . --locked
```

Instala en `~/.cargo/bin/bombon`, que normalmente ya está en `PATH`.

## Desinstalar

```bash
make uninstall
# o: cargo uninstall bombon
# o: rm -f ~/.local/bin/bombon
```

## Pruebas

```bash
cargo test
```

Las pruebas de integración cubren códecs, operaciones de imagen, render ASCII y
la propia CLI.
