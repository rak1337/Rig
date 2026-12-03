#!/usr/bin/env bash
# Assemble the static, server-less build: lighting over WebHID.
set -euo pipefail
cd "$(dirname "$0")/.."

OUT="dist-webhid"
rm -rf "$OUT"
mkdir -p "$OUT/fonts"

mkdir -p "$OUT/app"
cp landing/index.html "$OUT/index.html"
cp webhid/index.html "$OUT/app/index.html"
cp assets/social-preview.png "$OUT/social-preview.png"
cp webhid/hid.js "$OUT/hid.js"
cp web/app.css "$OUT/app.css"
cp assets/logo.svg "$OUT/favicon.svg"
cp web/fonts/Archivo.ttf "$OUT/fonts/archivo.ttf"
cp web/fonts/IBMPlexMono.ttf "$OUT/fonts/plex-mono.ttf"

cp webhid/update-notice.js "$OUT/update-notice.js"
node deploy/write-version.mjs "$OUT"

echo "built $OUT"
echo "preview: python3 -m http.server 8080 --directory $OUT"
echo "deploy:  npx wrangler deploy   (uses ./wrangler.jsonc, serves $OUT at rig.rakshak.dev)"
