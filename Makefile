.PHONY: local build test check install

local: build test
	@printf 'apslc is available at %s/target/release/apslc\n' "$(CURDIR)"

build:
	cargo build --release --bin apslc

test:
	cargo test --workspace

check:
	cargo fmt --all -- --check
	cargo clippy --workspace --all-targets --all-features -- -D warnings

install: build
	mkdir -p "$(HOME)/.local/bin"
	cp target/release/apslc "$(HOME)/.local/bin/apslc"
