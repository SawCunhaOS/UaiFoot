#!/usr/bin/env bash
# Gera o build web do jogo Bevy (game/, AD-29): wasm32 + wasm-bindgen + WebGL2,
# com o pack ficticio de data/sample embutido. A pasta de saida e estatica:
# basta servir (GitHub Pages, `python3 -m http.server`).
#
# Exemplos:
#   ./scripts/build-web.sh                    # gera em game/target/web/
#   ./scripts/build-web.sh --out /tmp/site    # gera em outra pasta
#   ./scripts/build-web.sh --serve            # gera e serve em http://localhost:8000
#
# Requer: alvo wasm32-unknown-unknown (rust-toolchain.toml) e wasm-bindgen-cli
# na versao exata do Cargo.toml (scripts/setup-linux.sh instala). Usa wasm-opt
# (binaryen) se estiver no PATH.
#
# So o pack de exemplo (redistribuivel) entra no build: nunca um pack gerado
# de dados de terceiros.

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
cd "${REPO_ROOT}"
export PATH="${HOME}/.cargo/bin:${PATH}"

OUT="game/target/web"
SERVE=0
while [ $# -gt 0 ]; do
  case "$1" in
    --out) OUT="$2"; shift 2 ;;
    --serve) SERVE=1; shift ;;
    *) echo "uso: $0 [--out DIR] [--serve]" >&2; exit 2 ;;
  esac
done

want="$(grep -E '^wasm-bindgen = ' Cargo.toml | grep -oE '[0-9]+\.[0-9]+\.[0-9]+')"
have="$(wasm-bindgen --version 2>/dev/null | awk '{print $2}')"
if [ "${have}" != "${want}" ]; then
  echo "wasm-bindgen-cli ${want} necessario (encontrado: ${have:-nenhum})" >&2
  echo "  cargo install wasm-bindgen-cli --version ${want} --locked" >&2
  exit 1
fi

echo "pack de exemplo -> game/target/sample.uaipack"
mkdir -p game/target
cargo run --quiet -p uaifoot-cli -- pack build data/sample -o game/target/sample.uaipack

echo "compilando game/ para wasm32"
cargo build --release --manifest-path game/Cargo.toml --target wasm32-unknown-unknown

rm -rf "${OUT}"
mkdir -p "${OUT}"
wasm-bindgen --target web --no-typescript --out-name uaifoot --out-dir "${OUT}" \
  game/target/wasm32-unknown-unknown/release/uaifoot-game.wasm

if command -v wasm-opt >/dev/null; then
  echo "wasm-opt -Oz"
  # os recursos que o rustc liga por padrao no wasm32
  wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext \
    --enable-mutable-globals --enable-reference-types --enable-multivalue \
    -o "${OUT}/opt.wasm" "${OUT}/uaifoot_bg.wasm" \
    && mv "${OUT}/opt.wasm" "${OUT}/uaifoot_bg.wasm" \
    || echo "aviso: wasm-opt falhou; segue o wasm sem otimizar" >&2
  rm -f "${OUT}/opt.wasm"
fi

cp -r game/assets "${OUT}/assets"
cp game/web/* "${OUT}/"
# a versao do cache do service worker muda a cada build
version="$(sha256sum "${OUT}/uaifoot_bg.wasm" | cut -c1-12)"
sed -i "s/__VERSION__/${version}/" "${OUT}/sw.js"

# o GitHub Pages serve com gzip: e isso que o jogador baixa
gz="$(gzip -9 -c "${OUT}/uaifoot_bg.wasm" | wc -c)"
echo "pronto: ${OUT} (wasm: $(du -h "${OUT}/uaifoot_bg.wasm" | cut -f1), com gzip: $((gz / 1048576)) MB)"

if [ "${SERVE}" = 1 ]; then
  echo "servindo em http://localhost:8000"
  cd "${OUT}" && exec python3 -m http.server 8000
fi
