#!/usr/bin/env bash
# Puts the website together: site/, the screenshots the README also shows, and the app's icon.
# Usage: scripts/build-site.sh <output folder>
set -euo pipefail

out=${1:?usage: build-site.sh <output folder>}
root=$(cd "$(dirname "$0")/.." && pwd)

mkdir -p "$out/screenshots"
cp "$root"/site/* "$out/"
cp "$root"/docs/screenshots/*.png "$out/screenshots/"
cp "$root/apps/dreame-desktop/assets/icon-256.png" "$out/icon.png"

# Every local file the page names must be there.
grep -oE '(src|href)="[^"#:]+"' "$out/index.html" | cut -d'"' -f2 | sort -u | while read -r file; do
  [ -e "$out/$file" ] || { echo "index.html names a missing file: $file" >&2; exit 1; }
done
echo "Website written to $out"
