#!/usr/bin/env bash
# Builds the Windows version from Linux and packs it for whoever will play.
# Downloads the Microsoft SDK on the first run (about 1.2 GB, kept in target/xwin); running
# this script accepts its licence: https://go.microsoft.com/fwlink/?LinkId=2086102
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
target=x86_64-pc-windows-msvc
export XWIN_CACHE_DIR="$root/target/xwin" XWIN_ACCEPT_LICENSE=1

# Debian keeps clang-cl and the llvm tools out of the usual path.
for dir in /usr/lib/llvm-*/bin; do
  [[ -x "$dir/clang-cl" ]] && llvm=$dir
done
if [[ -z "${llvm:-}" ]]; then
  echo "Falta o clang com as ferramentas do LLVM (pacotes clang, lld e llvm)." >&2
  exit 1
fi

# Some crates assemble with Microsoft's ml64; llvm-ml takes the same arguments.
shims="$root/target/shims"
mkdir -p "$shims"
printf '#!/bin/sh\nexec "%s/llvm-ml" -m64 "$@"\n' "$llvm" >"$shims/ml64.exe"
chmod +x "$shims/ml64.exe"
export PATH="$shims:$llvm:$PATH"

# The C runtime goes inside the .exe: a fresh Windows does not come with it.
export CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS="-C target-feature=+crt-static"

cargo xwin build --release --target "$target" --manifest-path "$root/Cargo.toml"

mkdir -p "$root/dist"
install -m644 "$root/target/$target/release/cold-vector.exe" "$root/dist/ColdVector.exe"

if "$llvm/llvm-readobj" --coff-imports "$root/dist/ColdVector.exe" | grep -qi 'vcruntime\|msvcp'; then
  echo "Aviso: o .exe ainda depende de uma DLL que nem todo Windows tem." >&2
fi
echo "Pronto: $root/dist/ColdVector.exe"
