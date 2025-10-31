all: deps build

build:
	cargo build --release

install:
	cargo run --release

clean:
	cargo clean --release
	
deps:
	rustup target add thumbv6m-none-eabi
	cargo install elf2uf2-rs
