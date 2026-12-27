#!/usr/bin/env bash
# Publishes a version: checks, builds for Windows and Linux, signs, and uploads to the
# releases repository, where installed games look for updates.
# Usage: ./scripts/publish.sh 0.4.0 [--same-protocol] [--skip-balance]
#   For both options, see scripts/check-release.sh
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

releases=pedrohaveloso/expansion-releases
key="${EXPANSION_KEY:-$HOME/.config/expansion/release.key}"
version="${1:-}"

fail() {
  echo "$1" >&2
  exit 1
}

[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || fail "Uso: $0 NÚMERO [--same-protocol] [--skip-balance], como 0.4.0"
[[ -f "$key" ]] || fail "Falta a chave de assinatura em $key."
[[ -z "$(git status --porcelain)" ]] || fail "Há mudanças sem commit."
if gh release view "v$version" --repo "$releases" >/dev/null 2>&1; then
  fail "A versão $version já foi publicada."
fi
last=$(gh release view --repo "$releases" --json tagName --jq .tagName 2>/dev/null || true)
newest=$(printf '%s\n%s\n' "${last#v}" "$version" | sort -V | tail -1)
[[ "$newest" == "$version" ]] || fail "A versão $version é mais antiga que a publicada, $last."
./scripts/check-release.sh "$version" "${@:2}" || fail "Corrija isso antes de publicar."

# Everything that can refuse the release comes before the first change to a file.
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo deny check
cargo test

notes=$(./scripts/changelog.sh notes)
./scripts/changelog.sh release "$version"
sed -i "0,/^version = .*/s//version = \"$version\"/" Cargo.toml
cargo update --workspace --quiet

# The files this version writes, which every later one has to read.
EXPANSION_SAMPLES="$root/tests/saves/$version" cargo test --quiet --lib sample_save -- --ignored

export EXPANSION_OFFICIAL=1
cargo build --release
./scripts/windows.sh

out="dist/v$version"
mkdir -p "$out"
install -m755 target/release/expansion "$out/Expansion-linux"
install -m644 dist/Expansion.exe "$out/Expansion.exe"
zstd -19 -T0 -q -f "$out/Expansion.exe" -o "$out/windows.zst"
zstd -19 -T0 -q -f "$out/Expansion-linux" -o "$out/linux.zst"
cargo run --quiet --example release -- sign "$key" "$out/update.bin" \
  "windows=$out/windows.zst" "linux=$out/linux.zst"

git add "tests/saves/$version"
git commit --quiet --no-verify -am "chore: release $version"
git tag "v$version"
git push --quiet origin main "v$version"

# A draft is invisible until every file is there, so nobody updates to half a release.
gh release create "v$version" --repo "$releases" --draft --title "Expansion $version" \
  --notes "$notes

Baixe \`Expansion.exe\` no Windows ou \`Expansion-linux\` no Linux. Quem já tem o jogo recebe esta versão ao abrir." \
  "$out/Expansion.exe" "$out/Expansion-linux" "$out/windows.zst" "$out/linux.zst" "$out/update.bin"
gh release edit "v$version" --repo "$releases" --draft=false --latest
echo "Publicada: https://github.com/$releases/releases/tag/v$version"

# Every edit leaves another copy of large test binaries behind, tens of gigabytes in a week.
cargo clean --profile dev
