#!/usr/bin/env bash
set -euo pipefail

project_dir="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
cargo build --release --manifest-path "$project_dir/Cargo.toml"

install -Dm755 "$project_dir/target/release/elumonitor" "$HOME/.local/bin/elumonitor"
install -Dm644 \
    "$project_dir/data/io.github.eluzaridze.EluMonitor.desktop" \
    "$HOME/.local/share/applications/io.github.eluzaridze.EluMonitor.desktop"
install -Dm644 \
    "$project_dir/data/io.github.eluzaridze.EluMonitor.svg" \
    "$HOME/.local/share/icons/hicolor/scalable/apps/io.github.eluzaridze.EluMonitor.svg"

if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$HOME/.local/share/applications" >/dev/null
fi

printf 'EluMonitor installed. Launch it from the app menu or run ~/.local/bin/elumonitor.\n'
