#!/usr/bin/env bash
# Installs the release build for the current user, with a launcher entry.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
bin="$HOME/.local/bin"
share="${XDG_DATA_HOME:-$HOME/.local/share}"

cargo build --release --manifest-path "$root/Cargo.toml"
install -Dm755 "$root/target/release/expansion" "$bin/expansion"
install -Dm644 "$root/assets/icon.png" "$share/icons/hicolor/256x256/apps/expansion.png"

mkdir -p "$share/applications"
cat >"$share/applications/expansion.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Expansion
Comment=Batalha entre naves com física realista
Exec=$bin/expansion
Icon=expansion
StartupWMClass=expansion
Categories=Game;Simulation;
Terminal=false
EOF

echo "Instalado em $bin/expansion"
