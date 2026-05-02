#!/usr/bin/env bash
set -euo pipefail

# Install system packages
sudo apt-get update -y
sudo apt-get install -y ripgrep time

if ! command -v rustup >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
fi

if [ -f "$HOME/.cargo/env" ]; then
  source "$HOME/.cargo/env"
fi

rustup toolchain install stable --profile minimal
rustup default stable
rustup component add rustfmt clippy

# Install cargo tools
cargo install pahcer

grep -qxF 'alias pacher=pahcer' "$HOME/.bashrc" || echo 'alias pacher=pahcer' >> "$HOME/.bashrc"
