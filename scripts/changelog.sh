#!/usr/bin/env bash
# Reads and closes sections of CHANGELOG.md.
# Usage: ./scripts/changelog.sh notes [0.4.0]    prints a section, "Não publicado" by default
#        ./scripts/changelog.sh release 0.4.0    turns "Não publicado" into that version, today
set -euo pipefail

file=CHANGELOG.md
pending='Não publicado'

notes() {
  local text
  text=$(awk -v wanted="## $1" '
    /^## / { inside = ($0 == wanted || index($0, wanted " (") == 1); next }
    inside
  ' "$file")
  # Without the blank lines around it.
  printf '%s' "${text#"${text%%[![:space:]]*}"}"
}

case "${1:-}" in
  notes)
    notes "${2:-$pending}"
    echo
    ;;
  release)
    version="${2:?falta a versão}"
    if [[ -z "$(notes "$pending")" ]]; then
      echo "Nada em \"$pending\" no $file." >&2
      exit 1
    fi
    sed -i "s/^## $pending\$/## $pending\n\n## $version ($(date +%F))/" "$file"
    ;;
  *)
    echo "Uso: $0 notes [versão] | release versão" >&2
    exit 1
    ;;
esac
