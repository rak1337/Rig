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
cp web/layout.js "$OUT/layout.js"
cp webhid/hid.js "$OUT/hid.js"
cp web/app.css "$OUT/app.css"
cp assets/logo.svg "$OUT/favicon.svg"
# The web build serves compressed, subset WOFF2 (the binary keeps embedding the TTFs it serves locally).
cp web/fonts/archivo.woff2 "$OUT/fonts/archivo.woff2"
cp web/fonts/plex-mono.woff2 "$OUT/fonts/plex-mono.woff2"
# Each font address carries a hash of the file, so deploy/_headers can let browsers keep it for a year.
hash() { node -e 'process.stdout.write(require("crypto").createHash("sha256").update(require("fs").readFileSync(process.argv[1])).digest("hex").slice(0, 10))' "$1"; }
for font in archivo plex-mono; do
  v="$(hash "$OUT/fonts/$font.woff2")"
  sed -i.bak -e "s|/fonts/$font.ttf\") format(\"truetype\")|/fonts/$font.woff2?v=$v\") format(\"woff2\")|g" "$OUT/app.css" "$OUT/index.html"
done
rm -f "$OUT/app.css.bak" "$OUT/index.html.bak"

cp deploy/_headers "$OUT/_headers"
cp webhid/update-notice.js "$OUT/update-notice.js"
node deploy/write-version.mjs "$OUT"

echo "built $OUT"
echo "preview: python3 -m http.server 8080 --directory $OUT"
echo "deploy:  npx wrangler deploy   (uses ./wrangler.jsonc, serves $OUT at rig.rakshak.dev)"
