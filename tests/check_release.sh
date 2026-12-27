#!/usr/bin/env bash
# Tests scripts/check-release.sh and scripts/changelog.sh in a throwaway repository.
set -euo pipefail

scripts=$(cd "$(dirname "$0")/../scripts" && pwd)
# A hook runs this with variables that point at the real repository.
while read -r variable; do unset "$variable"; done < <(git rev-parse --local-env-vars)
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=test GIT_AUTHOR_EMAIL=test@example.com
export GIT_COMMITTER_NAME=test GIT_COMMITTER_EMAIL=test@example.com

work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
cd "$work"

save() {
  git add -A
  git commit --quiet --allow-empty -m "$1"
}

expect() {
  local wanted=$1 text=$2 status=0 output
  shift 2
  output=$("$scripts/check-release.sh" "$@" 2>&1) || status=$?
  if [[ "$status" -ne "$wanted" || "$output" != *"$text"* ]]; then
    printf 'line %s: expected %s with "%s", got %s:\n%s\n' \
      "${BASH_LINENO[0]}" "$wanted" "$text" "$status" "$output" >&2
    exit 1
  fi
}

git init --quiet
mkdir -p src/sim src/net tests/saves/0.1.0 docs/balance
echo 'pub const PROTOCOL: u32 = 2;' >src/net/wire.rs
echo 'rules' >src/sim/mod.rs
echo '{}' >tests/saves/0.1.0/career.json
printf '# Histórico\n\n## Não publicado\n\n## 0.1.0 (2026-01-01)\n\n- Primeira.\n' >CHANGELOG.md
save first
git tag v0.1.0

expect 1 'Uso:' banana
expect 1 'CHANGELOG.md' 0.2.0
sed -i 's/^## Não publicado$/&\n\n- Uma coisa.\n- Outra./' CHANGELOG.md
save changelog
expect 0 '' 0.2.0

# A new rule asks for a new protocol, or for somebody to say it is not needed.
echo 'other rules' >src/sim/mod.rs
echo 'measured' >docs/balance/0.2.0.txt
save rules
expect 1 'src/sim/mod.rs' 0.2.0
expect 0 '' 0.2.0 --same-protocol
echo 'pub const PROTOCOL: u32 = 3;' >src/net/wire.rs
save protocol
expect 0 '' 0.2.0
expect 1 'balance.sh 0.3.0' 0.3.0
expect 0 '' 0.3.0 --skip-balance
expect 1 'Uso:' 0.3.0 --skip-balanse

# Saves of a new version may come, those already published may not change nor go.
mkdir tests/saves/0.2.0
echo '{}' >tests/saves/0.2.0/career.json
save sample
expect 0 '' 0.2.0
echo '{"edited": 1}' >tests/saves/0.1.0/career.json
expect 1 'tests/saves/0.1.0/career.json' 0.2.0
git rm --quiet --force tests/saves/0.1.0/career.json
expect 1 'tests/saves/0.1.0/career.json' 0.2.0

[[ "$("$scripts/changelog.sh" notes)" == $'- Uma coisa.\n- Outra.' ]]
[[ "$("$scripts/changelog.sh" notes 0.1.0)" == '- Primeira.' ]]
"$scripts/changelog.sh" release 0.2.0
[[ -z "$("$scripts/changelog.sh" notes)" ]]
[[ "$("$scripts/changelog.sh" notes 0.2.0)" == $'- Uma coisa.\n- Outra.' ]]
if "$scripts/changelog.sh" release 0.3.0 2>/dev/null; then
  echo 'an empty version was released' >&2
  exit 1
fi
echo 'check_release: ok'
