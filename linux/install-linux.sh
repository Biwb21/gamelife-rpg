#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"

echo "Compilando Gamelife RPG (Rust + Tauri v2) em modo release..."
cd "$ROOT_DIR"
cargo build --release

mkdir -p "$HOME/.local/bin"
mkdir -p "$HOME/.local/share/applications"
mkdir -p "$HOME/.local/share/icons/hicolor/256x256/apps"

rm -f "$HOME/.local/bin/gamelife-rpg-tauri"
cp "$ROOT_DIR/target/release/gamelife-rpg-tauri" "$HOME/.local/bin/gamelife-rpg-tauri"
chmod +x "$HOME/.local/bin/gamelife-rpg-tauri"

ICON_DEST="$HOME/.local/share/icons/hicolor/256x256/apps/gamelife-rpg-tauri.png"
cp "$ROOT_DIR/src-tauri/icons/icon.png" "$ICON_DEST"

DESKTOP_DEST="$HOME/.local/share/applications/gamelife-rpg-tauri.desktop"
cat > "$DESKTOP_DEST" << EOF
[Desktop Entry]
Name=Gamelife RPG (Tauri)
Comment=Painel-mestre da vida em campanha — versão Rust + Tauri
Exec=$HOME/.local/bin/gamelife-rpg-tauri
Icon=$ICON_DEST
Terminal=false
Type=Application
Categories=Utility;Office;
StartupWMClass=gamelife-rpg-tauri
EOF

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$HOME/.local/share/applications" || true
fi
if command -v kbuildsycoca6 >/dev/null 2>&1; then
  kbuildsycoca6 --noincremental >/dev/null 2>&1 || true
fi

echo "Gamelife RPG (Tauri) instalado com sucesso no menu de aplicativos!"
