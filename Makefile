.PHONY: build check test lint fmt clean run install

# Build in debug mode
build:
	cargo build

# Build optimized release binary
release:
	cargo build --release

# Run all checks (use before committing)
check: fmt-check lint test
	@echo "All checks passed."

# Run tests
test:
	cargo test

# Run clippy lints
lint:
	cargo clippy -- -D warnings

# Format code
fmt:
	cargo fmt

# Check formatting without modifying files
fmt-check:
	cargo fmt -- --check

# Remove build artifacts
clean:
	cargo clean

# Run in debug mode
run:
	cargo run

# Install to ~/.cargo/bin
install:
	cargo install --path .
