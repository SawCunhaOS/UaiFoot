#!/usr/bin/env bash
# Gera os artefatos de build da aplicacao UaiFoot (Web e/ou Desktop Tauri 2).
#
# Exemplos:
#   ./scripts/build-app.sh                  # gera web + desktop (release)
#   ./scripts/build-app.sh web              # gera apenas a versao web (WASM + dist)
#   ./scripts/build-app.sh desktop          # gera apenas o binario desktop (release)
#   ./scripts/build-app.sh desktop --debug  # gera o binario desktop em perfil debug
#   ./scripts/build-app.sh --out-dir dist-release  # copia artefatos finais para ./dist-release

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

TARGET="all"
PROFILE="release"
SKIP_PACK=0
SKIP_INSTALL=0
OUT_DIR=""

usage() {
  cat <<'EOF'
Uso: ./scripts/build-app.sh [all|web|desktop] [opcoes]

Alvos:
  all             Gera as versoes web e desktop (padrao)
  web             Gera apenas a versao web (pack + WASM + Vite dist)
  desktop         Gera apenas a versao desktop (pack + Vite dist + binario Tauri)

Opcoes:
  --release       Compila o binario desktop em modo release (padrao)
  --debug         Compila o binario desktop em modo debug (mais rapido para testar)
  --skip-pack     Nao regenera app/ui/public/packs/sample-2027.uaipack se ja existir
  --skip-install  Pula 'pnpm install --frozen-lockfile'
  --out-dir DIR   Copia os artefatos finais para DIR/web e DIR/desktop
  -h, --help      Mostra esta ajuda

Saidas padrao:
  Web:      app/ui/dist/
  Desktop:  app/src-tauri/target/<release|debug>/uaifoot-desktop
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    all|web|desktop)
      TARGET="$1"
      shift
      ;;
    --release)
      PROFILE="release"
      shift
      ;;
    --debug)
      PROFILE="debug"
      shift
      ;;
    --skip-pack)
      SKIP_PACK=1
      shift
      ;;
    --skip-install)
      SKIP_INSTALL=1
      shift
      ;;
    --out-dir)
      if [[ $# -lt 2 ]]; then
        echo "Erro: --out-dir exige um caminho." >&2
        exit 2
      fi
      OUT_DIR="$2"
      shift 2
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "Argumento desconhecido: $1" >&2
      echo "Use --help para ver as opcoes." >&2
      exit 2
      ;;
  esac
done

log() {
  printf '\n==> %s\n' "$1"
}

require_cmd() {
  if ! command -v "$1" >/dev/null 2>&1; then
    echo "Erro: comando '$1' nao encontrado. Rode './scripts/check-env.sh' para diagnosticar." >&2
    exit 1
  fi
}

require_cmd cargo
require_cmd pnpm
if [[ "${TARGET}" == "all" || "${TARGET}" == "web" ]]; then
  require_cmd wasm-bindgen
fi

cd "${REPO_ROOT}"

echo "=== UaiFoot: Build (${TARGET}, perfil desktop: ${PROFILE}) ==="

if [[ "${SKIP_INSTALL}" -eq 0 ]]; then
  log "Instalando dependencias da UI (pnpm)"
  pnpm --dir app/ui install --frozen-lockfile
fi

PACK_PATH="${REPO_ROOT}/app/ui/public/packs/sample-2027.uaipack"
if [[ "${SKIP_PACK}" -eq 1 && -f "${PACK_PATH}" ]]; then
  log "Pulando geracao do pack (--skip-pack; arquivo ja existe)"
else
  log "Gerando pack sample-2027.uaipack"
  mkdir -p "${REPO_ROOT}/app/ui/public/packs"
  cargo run --locked -p uaifoot-cli -- pack build data/sample -o "${PACK_PATH}"
fi

UI_BUILT=0

if [[ "${TARGET}" == "all" || "${TARGET}" == "web" ]]; then
  log "Compilando modulo WebAssembly (uaifoot-web)"
  pnpm --dir app/ui wasm:build

  log "Compilando bundle web da UI (app/ui/dist)"
  pnpm --dir app/ui build
  UI_BUILT=1
fi

DESKTOP_BIN=""
if [[ "${TARGET}" == "all" || "${TARGET}" == "desktop" ]]; then
  if [[ "${UI_BUILT}" -eq 0 ]]; then
    log "Compilando bundle da UI para o host Tauri (app/ui/dist)"
    pnpm --dir app/ui build
  fi

  log "Compilando host desktop Tauri (${PROFILE}, custom-protocol)"
  CARGO_ARGS=(
    build
    --manifest-path app/src-tauri/Cargo.toml
    --locked
    --features tauri/custom-protocol
  )
  if [[ "${PROFILE}" == "release" ]]; then
    CARGO_ARGS+=(--release)
  fi
  cargo "${CARGO_ARGS[@]}"

  DESKTOP_BIN="${REPO_ROOT}/app/src-tauri/target/${PROFILE}/uaifoot-desktop"
fi

if [[ -n "${OUT_DIR}" ]]; then
  log "Copiando artefatos finais para ${OUT_DIR}"
  mkdir -p "${OUT_DIR}"
  if [[ "${TARGET}" == "all" || "${TARGET}" == "web" ]]; then
    rm -rf "${OUT_DIR}/web"
    mkdir -p "${OUT_DIR}/web"
    cp -a "${REPO_ROOT}/app/ui/dist/." "${OUT_DIR}/web/"
  fi
  if [[ "${TARGET}" == "all" || "${TARGET}" == "desktop" ]]; then
    mkdir -p "${OUT_DIR}/desktop"
    cp -a "${DESKTOP_BIN}" "${OUT_DIR}/desktop/"
  fi
fi

echo ""
echo "=== Build concluido com sucesso ==="
if [[ "${TARGET}" == "all" || "${TARGET}" == "web" ]]; then
  echo "  Web:     ${REPO_ROOT}/app/ui/dist"
  if [[ -n "${OUT_DIR}" ]]; then
    echo "           (copiado em ${OUT_DIR}/web)"
  fi
fi
if [[ "${TARGET}" == "all" || "${TARGET}" == "desktop" ]]; then
  echo "  Desktop: ${DESKTOP_BIN}"
  if [[ -n "${OUT_DIR}" ]]; then
    echo "           (copiado em ${OUT_DIR}/desktop/$(basename "${DESKTOP_BIN}"))"
  fi
fi
