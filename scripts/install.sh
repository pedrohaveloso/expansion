#!/usr/bin/env bash
# Installs the release build for the current user, with a launcher entry.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
bin="$HOME/.local/bin"
share="${XDG_DATA_HOME:-$HOME/.local/share}"

cargo build --release --manifest-path "$root/Cargo.toml"
install -Dm755 "$root/target/release/cold-vector" "$bin/cold-vector"
install -Dm644 "$root/assets/icon.png" "$share/icons/hicolor/256x256/apps/cold-vector.png"

mkdir -p "$share/applications"
cat >"$share/applications/cold-vector.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Cold Vector
Comment=Batalha entre naves com física realista
Exec=$bin/cold-vector
Icon=cold-vector
StartupWMClass=cold-vector
Categories=Game;Simulation;
Terminal=false
EOF

echo "Instalado em $bin/cold-vector"
