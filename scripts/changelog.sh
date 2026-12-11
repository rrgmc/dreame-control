#!/usr/bin/env bash
# Maintains CHANGELOG.md from the fragments in changelog.d/ (see changelog.d/README.md).
#
#   scripts/changelog.sh check
#       Fails when a fragment is not named <name>.<type>.md, with a Keep a Changelog type, or is empty.
#   scripts/changelog.sh preview <version>
#       Prints the section a release would add.
#   scripts/changelog.sh release <version>
#       Adds a "## [<version>] - <today>" section to CHANGELOG.md from the fragments and deletes them.
#   scripts/changelog.sh notes <version>
#       Prints the body of the "## [<version>]" section, for the GitHub release notes.
#       Exits with status 1 when CHANGELOG.md has no such section.
#
# Types, in section order: added, changed, deprecated, removed, fixed, security. A fragment holds
# one or more bullets ("- text"); a line without "- " starts a bullet of its own, and indented
# lines continue the previous bullet.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

dir=changelog.d
changelog=CHANGELOG.md
types=(added changed deprecated removed fixed security)
titles=(Added Changed Deprecated Removed Fixed Security)

fragments() {
  find "$dir" -maxdepth 1 -type f -name '*.md' ! -name README.md 2>/dev/null | LC_ALL=C sort
}

check() {
  local status=0 f name
  while IFS= read -r f; do
    [ -z "$f" ] && continue
    name=${f##*/}
    if [[ ! "$name" =~ ^[A-Za-z0-9._-]+\.(added|changed|deprecated|removed|fixed|security)\.md$ ]]; then
      echo "$f: name it <name>.<added|changed|deprecated|removed|fixed|security>.md" >&2
      status=1
    elif [ -z "$(tr -d '[:space:]' < "$f")" ]; then
      echo "$f: empty fragment" >&2
      status=1
    fi
  done < <(fragments)
  return $status
}

# Prints the bullets of one fragment, each starting with "- ".
bullets() {
  awk '
    /^[[:space:]]*$/ { next }
    /^- / { print; next }
    /^[[:space:]]+/ { print; next }
    { print "- " $0 }
  ' "$1"
}

section() {
  local version=$1 date i f any
  date=$(date -u +%Y-%m-%d)
  echo "## [$version] - $date"
  for i in "${!types[@]}"; do
    any=""
    while IFS= read -r f; do
      [ -z "$f" ] && continue
      if [[ "$f" == *."${types[$i]}".md ]]; then
        if [ -z "$any" ]; then printf '\n### %s\n\n' "${titles[$i]}"; any=1; fi
        bullets "$f"
      fi
    done < <(fragments)
  done
}

release() {
  local version=${1#v} tmp
  [[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$ ]] || { echo "version must be X.Y.Z" >&2; exit 1; }
  check
  if [ -z "$(fragments)" ]; then echo "no fragments in $dir/" >&2; exit 1; fi
  if [ -f "$changelog" ] && grep -qF "## [$version]" "$changelog"; then
    echo "$changelog already has a section for $version" >&2; exit 1
  fi
  if [ ! -f "$changelog" ]; then
    printf '# Changelog\n\nAll notable changes to this project are documented here. The format follows\n[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow\n[Semantic Versioning](https://semver.org/).\n' > "$changelog"
  fi
  tmp=$(mktemp)
  section "$version" > "$tmp.section"
  # Insert before the first release section, or at the end.
  awk -v sec="$tmp.section" '
    !done && /^## \[/ && $0 !~ /^## \[Unreleased\]/ {
      while ((getline line < sec) > 0) print line
      print ""; done = 1
    }
    { print }
    END { if (!done) { print ""; while ((getline line < sec) > 0) print line } }
  ' "$changelog" > "$tmp"
  mv "$tmp" "$changelog"
  rm -f "$tmp.section"
  fragments | while IFS= read -r f; do rm -- "$f"; done
  echo "Added $version to $changelog and removed the fragments."
}

notes() {
  local version=${1#v} out
  out="$(awk -v want="$version" '
    /^## \[/ {
      if (inside) exit
      v = $0; sub(/^## \[/, "", v); sub(/\].*/, "", v)
      inside = (v == want); found = found || inside; next
    }
    inside { print }
    END { if (!found) exit 1 }
  ' "$changelog")" || return 1
  printf '%s\n' "$out" | sed -e '/./,$!d' | sed -e ':a' -e '/^\n*$/{$d;N;ba' -e '}'
}

case "${1:-}" in
  check) check && echo "fragments OK" ;;
  preview) [ -n "${2:-}" ] || { echo "usage: $0 preview <version>" >&2; exit 2; }; section "${2#v}" ;;
  release) [ -n "${2:-}" ] || { echo "usage: $0 release <version>" >&2; exit 2; }; release "$2" ;;
  notes) [ -n "${2:-}" ] || { echo "usage: $0 notes <version>" >&2; exit 2; }; notes "$2" ;;
  *) echo "usage: $0 check | preview <version> | release <version> | notes <version>" >&2; exit 2 ;;
esac
