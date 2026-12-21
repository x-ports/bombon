# Installation

## Requirements

- A stable Rust toolchain with edition 2024 support (tested with Rust 1.100).
- No system libraries or runtime tools are required by `bombon`. The only FFI
  call is the standard C library `ioctl`/`isatty` used to detect terminal size.

## Build from source

```bash
git clone <your-repo> bombon   # or use the existing folder
cd bombon
cargo build --release
./target/release/bombon version
```

## Install the binary

### Option 1: Makefile (recommended)

```bash
make install
# installs to ~/.local/bin/bombon
```

Use another prefix if you prefer:

```bash
make install PREFIX="$HOME/.cargo/bin"
make install PREFIX="/usr/local/bin"   # may require sudo for mkdir/install
```

Make sure the prefix is in your `PATH`:

```bash
export PATH="$HOME/.local/bin:$PATH"
bombon version
```

### Option 2: manual copy

```bash
install -Dm755 target/release/bombon "$HOME/.local/bin/bombon"
```

### Option 3: cargo install

```bash
cargo install --path . --locked
```

This installs into `~/.cargo/bin/bombon`, which is usually already in `PATH`.

## Uninstall

```bash
make uninstall
# or: cargo uninstall bombon
# or: rm -f ~/.local/bin/bombon
```

## Run the tests

```bash
cargo test
```

The integration tests cover codecs, image operations, ASCII rendering, and the
CLI itself.
