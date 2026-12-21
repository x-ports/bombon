PREFIX ?= $(HOME)/.local/bin
BIN := target/release/bombon

.PHONY: build install uninstall test clean

build:
	cargo build --release

install: build
	mkdir -p "$(PREFIX)"
	install -m 0755 "$(BIN)" "$(PREFIX)/bombon"

uninstall:
	rm -f "$(PREFIX)/bombon"

test:
	cargo test

clean:
	cargo clean
