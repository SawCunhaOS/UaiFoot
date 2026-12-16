#!/bin/bash
# Renderiza um SVG do protótipo em PNG com a Inter, pelo Chrome headless.
# Uso: png.sh arquivo.svg saida.png
# A Inter vem de UAIFOOT_INTER_DIR (pasta com os .woff2 da Inter variável);
# o padrão é a cópia do app/ui, que some quando o app/ for removido.
set -euo pipefail
svg="$1"; out="$2"
raiz="$(cd "$(dirname "$0")/../../.." && pwd)"
F="${UAIFOOT_INTER_DIR:-$raiz/app/ui/dist/fonts/Inter}"
w=$(grep -o 'width="[0-9.]*"' "$svg" | head -1 | grep -o '[0-9.]*')
h=$(grep -o 'height="[0-9.]*"' "$svg" | head -1 | grep -o '[0-9.]*')
html="$(mktemp --suffix=.html)"
trap 'rm -f "$html"' EXIT
{
  echo "<html><head><style>@font-face{font-family:Inter;src:url(file://$F/inter-latin-wght-normal.woff2) format('woff2');font-weight:100 900;unicode-range:U+0000-00FF,U+0131,U+0152-0153,U+02BB-02BC,U+02C6,U+02DA,U+02DC,U+0304,U+0308,U+0329,U+2000-206F,U+20AC,U+2122,U+2191,U+2193,U+2212,U+2215,U+FEFF,U+FFFD}@font-face{font-family:Inter;src:url(file://$F/inter-latin-ext-wght-normal.woff2) format('woff2');font-weight:100 900}html,body{margin:0;padding:0;background:#0f1512}svg{display:block}</style></head><body>"
  cat "$svg"
  echo "</body></html>"
} > "$html"
timeout 60 google-chrome --headless=new --disable-gpu --hide-scrollbars --allow-file-access-from-files \
  --virtual-time-budget=2000 --window-size="${w%.*},${h%.*}" --screenshot="$out" "file://$html" >/dev/null 2>&1
echo "$out ${w}x${h}"
