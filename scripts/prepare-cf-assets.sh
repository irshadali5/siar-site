#!/usr/bin/env bash
set -euo pipefail

rm -rf public
mkdir -p public/content/sys-arch public/content/wiki public/content/docs

# Copy static web assets
cp -r css js pkg vectors include public/
cp install.sh install.ps1 public/

# Preserve original markdown files with original names and contents
find sys-arch -maxdepth 1 -name "*.md" -exec cp {} public/content/sys-arch/ \;
find wiki -maxdepth 1 -name "*.md" -exec cp {} public/content/wiki/ \;

if [ -d docs ]; then
  find docs -name "*.md" | while read -r f; do
    mkdir -p "public/content/$(dirname "$f")"
    cp "$f" "public/content/$f"
  done
fi

for root_md in SIAR_SYSTEM_ARCHITECTURE_DESIGN_RATIONALE.md SIAR_SYSTEM_CAPABILITIES_AND_COMPARISON.md spec-order.md; do
  if [ -f "$root_md" ]; then
    cp "$root_md" "public/content/$root_md"
  fi
done

cat > public/_headers <<'EOF'
/content/*
  Content-Type: text/markdown; charset=utf-8
  Access-Control-Allow-Origin: *
  Cache-Control: public, max-age=3600

/css/*
  Cache-Control: public, max-age=86400

/js/*
  Cache-Control: public, max-age=86400
EOF

echo "Prepared Cloudflare static assets in ./public ($(du -sh public | cut -f1))"
