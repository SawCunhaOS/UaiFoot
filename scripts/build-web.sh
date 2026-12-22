#!/usr/bin/env bash
# Gera o build web do jogo Bevy (game/, AD-29): wasm32 + wasm-bindgen + WebGL2,
# com o pack ficticio de data/sample embutido (game/build.rs; UAIFOOT_PACK troca
# pelo pack de dados reais da release, scripts/pack-release.sh). A pasta de
# saida e estatica: basta servir (GitHub Pages, `python3 -m http.server`).
#
# Exemplos:
#   ./scripts/build-web.sh                    # gera em game/target/web/
#   ./scripts/build-web.sh --out /tmp/site    # gera em outra pasta
#   ./scripts/build-web.sh --serve            # gera e serve em http://localhost:8000
#   ./scripts/build-web.sh --out site --release 0.2.0
#       # gera em site/v0.2.0/ e faz site/index.html redirecionar para ela;
#       # as outras versoes ja em site/ ficam (AD-13, release.yml)
#
# Requer: alvo wasm32-unknown-unknown (rust-toolchain.toml) e wasm-bindgen-cli
# na versao exata do game/Cargo.toml (scripts/setup-linux.sh instala). Usa wasm-opt
# (binaryen) se estiver no PATH.
#
# So entra pack redistribuivel: o de exemplo ou o de dados reais (Wikidata e
# football.json). Nunca um pack gerado de dados de terceiros (Brasfoot).

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
cd "${REPO_ROOT}"
export PATH="${HOME}/.cargo/bin:${PATH}"

OUT="game/target/web"
SERVE=0
RELEASE=""
while [ $# -gt 0 ]; do
  case "$1" in
    --out) OUT="$2"; shift 2 ;;
    --serve) SERVE=1; shift ;;
    --release) RELEASE="$2"; shift 2 ;;
    *) echo "uso: $0 [--out DIR] [--serve] [--release X.Y.Z]" >&2; exit 2 ;;
  esac
done
if [ -n "${RELEASE}" ] && ! [[ "${RELEASE}" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "--release espera X.Y.Z (recebido: ${RELEASE})" >&2
  exit 2
fi
# Cada release fica em /vX.Y.Z/ e a raiz leva so o redirecionamento (AD-13):
# um save antigo segue jogavel na versao dele.
SITE="${OUT}"
[ -n "${RELEASE}" ] && OUT="${SITE}/v${RELEASE}"

want="$(grep -E '^wasm-bindgen = ' game/Cargo.toml | grep -oE '[0-9]+\.[0-9]+\.[0-9]+')"
have="$(wasm-bindgen --version 2>/dev/null | awk '{print $2}')"
if [ "${have}" != "${want}" ]; then
  echo "wasm-bindgen-cli ${want} necessario (encontrado: ${have:-nenhum})" >&2
  echo "  cargo install wasm-bindgen-cli --version ${want} --locked" >&2
  exit 1
fi

echo "compilando game/ para wasm32"
cargo build --release --manifest-path game/Cargo.toml --target wasm32-unknown-unknown

rm -rf "${OUT}"
mkdir -p "${OUT}"
wasm-bindgen --target web --no-typescript --out-name uaifoot --out-dir "${OUT}" \
  game/target/wasm32-unknown-unknown/release/uaifoot-game.wasm

if command -v wasm-opt >/dev/null; then
  echo "wasm-opt -Oz (antes: $(du -h "${OUT}/uaifoot_bg.wasm" | cut -f1))"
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
# a versao do cache do service worker muda quando qualquer arquivo muda: so com
# o wasm, uma correcao no main.js nunca chegava a quem ja tinha o jogo guardado
version="$(cd "${OUT}" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum | sha256sum | cut -c1-12)"
sed -i "s/__VERSION__/${version}/" "${OUT}/sw.js"
# a versao da release no main.js; fora de release fica vazia e o aviso de
# versao nova nao consulta nada
sed -i "s/__RELEASE__/${RELEASE}/" "${OUT}/main.js"

if [ -n "${RELEASE}" ]; then
  # sem script: a CSP do jogo nao vale aqui, e o meta refresh basta
  cat > "${SITE}/index.html" <<HTML
<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta http-equiv="refresh" content="0; url=v${RELEASE}/">
<title>UaiFoot</title>
</head>
<body><p><a href="v${RELEASE}/">Abrir o UaiFoot ${RELEASE}</a></p></body>
</html>
HTML
  # a release mais nova, que o main.js de cada versao consulta para avisar
  # que ha outra (o PWA instalado fica na versao dele)
  printf '{"atual":"%s"}\n' "${RELEASE}" > "${SITE}/versao.json"
  # a raiz abre sem rede na versao guardada no aparelho
  cp game/web-raiz/sw.js "${SITE}/sw.js"
fi

# o GitHub Pages serve com gzip: e isso que o jogador baixa
gz="$(gzip -9 -c "${OUT}/uaifoot_bg.wasm" | wc -c)"
echo "pronto: ${OUT} (wasm: $(du -h "${OUT}/uaifoot_bg.wasm" | cut -f1), com gzip: $((gz / 1048576)) MB)"

if [ "${SERVE}" = 1 ]; then
  echo "servindo em http://localhost:8000"
  cd "${OUT}" && exec python3 -m http.server 8000
fi
