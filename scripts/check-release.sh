#!/usr/bin/env bash
# Checks what is easy to forget before publishing, against the last published version.
# Changes nothing, so it can run at any time.
# Usage: ./scripts/check-release.sh 0.4.0 [--same-protocol] [--skip-balance]
#   --same-protocol   the changes were reviewed and both versions still play together
#   --skip-balance    this version goes out without a balance report
set -euo pipefail

scripts=$(cd "$(dirname "$0")" && pwd)
cd "$(git rev-parse --show-toplevel)"

version="${1:-}"
usage() {
  echo "Uso: $0 VERSÃO [--same-protocol] [--skip-balance]" >&2
  exit 1
}
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || usage
same_protocol=false
skip_balance=false
for option in "${@:2}"; do
  case "$option" in
  --same-protocol) same_protocol=true ;;
  --skip-balance) skip_balance=true ;;
  *) usage ;;
  esac
done

# Everything both computers of an online battle have to agree on.
shared=(src/sim src/net src/campaign.rs src/career.rs src/view/game.rs)
last=$(git describe --tags --abbrev=0 --match 'v[0-9]*')
status=0

problem() {
  echo "- $1" >&2
  status=1
}

list() {
  while read -r file; do echo "    $file" >&2; done <<<"$1"
}

protocol() {
  sed -n 's/^pub const PROTOCOL: u32 = \([0-9]*\);$/\1/p'
}

if [[ -z "$("$scripts/changelog.sh" notes)" ]]; then
  problem 'CHANGELOG.md não tem nada em "Não publicado".'
fi

before=$(git show "$last:src/net/wire.rs" | protocol)
now=$(protocol <src/net/wire.rs)
if [[ -z "$before" || -z "$now" ]]; then
  problem 'PROTOCOL não foi encontrado em src/net/wire.rs.'
elif [[ "$before" == "$now" && "$same_protocol" == false ]]; then
  changed=$(git diff --name-only "$last" -- "${shared[@]}")
  if [[ -n "$changed" ]]; then
    problem "PROTOCOL continua $now, mas isto mudou desde $last:"
    list "$changed"
    echo '  Aumente PROTOCOL ou, se as duas versões ainda jogam juntas, use --same-protocol.' >&2
  fi
fi

edited=$(git diff --name-only --no-renames --diff-filter=a "$last" -- tests/saves)
if [[ -n "$edited" ]]; then
  problem "Salvamentos de versões publicadas não podem mudar:"
  list "$edited"
fi

if [[ "$skip_balance" == false && ! -f "docs/balance/$version.txt" ]] && ! git diff --quiet "$last" -- src/sim src/campaign.rs; then
  problem "A simulação mudou desde $last. Rode ./scripts/balance.sh $version e compare com a versão anterior."
fi

exit "$status"
