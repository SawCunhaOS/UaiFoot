#!/usr/bin/env bash
# Executa a aplicacao UaiFoot (Web ou Desktop) localmente para testar.
#
# Exemplos:
#   ./scripts/run-app.sh web              # sobe a versao web em modo dev (HMR em http://localhost:1420)
#   ./scripts/run-app.sh web --preview    # testa o build de producao web (app/ui/dist)
#   ./scripts/run-app.sh desktop          # abre o app desktop compilado (release)
#   ./scripts/run-app.sh desktop --debug  # abre o app desktop compilado (debug)
#   ./scripts/run-app.sh desktop --dev    # abre o app desktop conectado ao Vite dev server (HMR)

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

TARGET=""
MODE=""
REBUILD=0
HOST="127.0.0.1"
PORT="1420"

usage() {
  cat <<'EOF'
Uso: ./scripts/run-app.sh <web|desktop> [opcoes]

Alvos:
  web             Inicia o servidor local para testar a versao web no navegador
  desktop         Abre a aplicacao desktop (Tauri 2)

Opcoes (web):
  --dev           Sobe Vite dev server com HMR (padrao para web)
  --preview       Testa o build de producao em app/ui/dist (vite preview)
  --host HOST     Host de escuta do servidor web (padrao: 127.0.0.1)
  --port PORTA    Porta do servidor web (padrao: 1420)

Opcoes (desktop):
  --release       Executa o binario desktop release com UI embutida (padrao para desktop)
  --debug         Executa o binario desktop debug com UI embutida
  --dev           Sobe Vite dev server + Tauri em modo dev com HMR

Opcoes gerais:
  --rebuild       Forca recompilacao dos artefatos antes de executar
  -h, --help      Mostra esta ajuda
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    web|desktop)
      TARGET="$1"
      shift
      ;;
    --dev)
      MODE="dev"
      shift
      ;;
    --preview)
      MODE="preview"
      shift
      ;;
    --release)
      MODE="release"
      shift
      ;;
    --debug)
      MODE="debug"
      shift
      ;;
    --rebuild)
      REBUILD=1
      shift
      ;;
    --host)
      if [[ $# -lt 2 ]]; then
        echo "Erro: --host exige um valor." >&2
        exit 2
      fi
      HOST="$2"
      shift 2
      ;;
    --port)
      if [[ $# -lt 2 ]]; then
        echo "Erro: --port exige um numero." >&2
        exit 2
      fi
      PORT="$2"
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

if [[ -z "${TARGET}" ]]; then
  usage
  exit 2
fi

if [[ -z "${MODE}" ]]; then
  if [[ "${TARGET}" == "web" ]]; then
    MODE="dev"
  else
    MODE="release"
  fi
fi

log() {
  printf '\n==> %s\n' "$1"
}

require_cmd() {
  if ! command -v "$1" >/dev/null 2>&1; then
    echo "Erro: comando '$1' nao encontrado. Rode './scripts/check-env.sh' para diagnosticar." >&2
    exit 1
  fi
}

cd "${REPO_ROOT}"

PACK_PATH="${REPO_ROOT}/app/ui/public/packs/sample-2027.uaipack"
WASM_JS="${REPO_ROOT}/app/ui/src/wasm/uaifoot_web.js"
DIST_INDEX="${REPO_ROOT}/app/ui/dist/index.html"

ensure_ui_deps() {
  require_cmd pnpm
  if [[ ! -d "${REPO_ROOT}/app/ui/node_modules" ]]; then
    log "Instalando dependencias da UI (pnpm)"
    pnpm --dir app/ui install --frozen-lockfile
  fi
}

ensure_pack() {
  if [[ "${REBUILD}" -eq 1 || ! -f "${PACK_PATH}" ]]; then
    require_cmd cargo
    log "Gerando pack sample-2027.uaipack"
    mkdir -p "${REPO_ROOT}/app/ui/public/packs"
    cargo run --locked -p uaifoot-cli -- pack build data/sample -o "${PACK_PATH}"
  fi
}

ensure_wasm() {
  if [[ "${REBUILD}" -eq 1 || ! -f "${WASM_JS}" ]]; then
    require_cmd cargo
    require_cmd wasm-bindgen
    log "Compilando modulo WebAssembly (uaifoot-web)"
    pnpm --dir app/ui wasm:build
  fi
}

if [[ "${TARGET}" == "web" ]]; then
  case "${MODE}" in
    dev)
      ensure_ui_deps
      ensure_pack
      ensure_wasm
      log "Iniciando UaiFoot Web (dev) em http://${HOST}:${PORT}"
      exec pnpm --dir app/ui dev --host "${HOST}" --port "${PORT}"
      ;;
    preview)
      if [[ "${REBUILD}" -eq 1 || ! -f "${DIST_INDEX}" || ! -f "${WASM_JS}" || ! -f "${PACK_PATH}" ]]; then
        "${SCRIPT_DIR}/build-app.sh" web
      fi
      ensure_ui_deps
      log "Iniciando UaiFoot Web (preview do build) em http://${HOST}:${PORT}"
      exec pnpm --dir app/ui preview --host "${HOST}" --port "${PORT}"
      ;;
    *)
      echo "Erro: modo '--${MODE}' nao e valido para 'web'. Use --dev ou --preview." >&2
      exit 2
      ;;
  esac
fi

if [[ "${TARGET}" == "desktop" ]]; then
  case "${MODE}" in
    release|debug)
      DESKTOP_BIN="${REPO_ROOT}/app/src-tauri/target/${MODE}/uaifoot-desktop"
      if [[ "${REBUILD}" -eq 1 || ! -x "${DESKTOP_BIN}" ]]; then
        "${SCRIPT_DIR}/build-app.sh" desktop "--${MODE}"
      fi
      log "Abrindo UaiFoot Desktop (${MODE}): ${DESKTOP_BIN}"
      exec "${DESKTOP_BIN}"
      ;;
    dev)
      require_cmd cargo
      ensure_ui_deps
      ensure_pack

      log "Subindo Vite dev server em http://localhost:1420"
      pnpm --dir app/ui dev &
      VITE_PID=$!

      cleanup() {
        if kill -0 "${VITE_PID}" 2>/dev/null; then
          kill "${VITE_PID}" 2>/dev/null || true
          wait "${VITE_PID}" 2>/dev/null || true
        fi
      }
      trap cleanup EXIT INT TERM

      # Aguarda o Vite responder antes de abrir a janela do Tauri
      READY=0
      for _ in $(seq 1 60); do
        if ! kill -0 "${VITE_PID}" 2>/dev/null; then
          echo "Erro: Vite dev server encerrou inesperadamente." >&2
          exit 1
        fi
        if (echo >/dev/tcp/127.0.0.1/1420) 2>/dev/null; then
          READY=1
          break
        fi
        sleep 0.5
      done
      if [[ "${READY}" -ne 1 ]]; then
        echo "Erro: timeout aguardando Vite dev server em http://localhost:1420." >&2
        exit 1
      fi

      log "Iniciando host Tauri (dev)"
      cargo run --manifest-path app/src-tauri/Cargo.toml --locked
      ;;
    *)
      echo "Erro: modo '--${MODE}' nao e valido para 'desktop'. Use --release, --debug ou --dev." >&2
      exit 2
      ;;
  esac
fi
