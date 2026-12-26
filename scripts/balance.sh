#!/usr/bin/env bash
# Plays the balance reports and keeps them in docs/balance, to compare with other versions.
# The seeds are fixed: the same code always writes the same file.
# Usage: ./scripts/balance.sh 0.4.0
set -euo pipefail

cd "$(dirname "$0")/.."
version="${1:-}"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || {
  echo "Uso: $0 VERSÃO" >&2
  exit 1
}

out=$(mktemp -d)
trap 'rm -r "$out"' EXIT

cargo test --release --lib --no-run
reports=(leakage_report balance_report operations_report campaign_report)
for report in "${reports[@]}"; do
  cargo test --quiet --release --lib "$report" -- --ignored --nocapture >"$out/$report"
done

# Operations and campaigns print as they finish, in any order.
section() {
  printf '== %s\n\n' "$1"
  grep -Ev '^(running [0-9]+ tests?|test .* has been running for .*|\.|test result:.*|)$' | sed 's/^\.//'
  echo
}
mkdir -p docs/balance
{
  section 'Mísseis que passam pela defesa' <"$out/leakage_report"
  section 'Duelos' <"$out/balance_report"
  LC_ALL=C sort "$out/operations_report" | section 'Operações'
  LC_ALL=C sort "$out/campaign_report" | section 'Campanhas'
} >"$out/all"
sed -e '$d' "$out/all" >"docs/balance/$version.txt"
echo "Escrito: docs/balance/$version.txt"
