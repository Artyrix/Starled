#!/bin/bash
# Envoie docs/wiki/ sur le wiki GitHub. À lancer après : node docs/faire-guide.mjs
set -euo pipefail
cd "$(dirname "$0")/wiki"
d=$(mktemp -d); trap 'rm -rf "$d"' EXIT
git clone -q https://github.com/Artyrix/Starled.wiki.git "$d"
cp -r images files ./*.md "$d/"
# Dans un wiki, une page s'appelle sans « .md ».
sed -i -E 's/\]\(([A-Za-z-]+)\.md(#[^)]*)?\)/](\1\2)/g' "$d"/*.md
cd "$d"; git add -A
git diff --cached --quiet || { git commit -qm "${1:-📝 Update documentation}"; git push -q; }
git log --oneline -1
