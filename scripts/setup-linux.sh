#!/usr/bin/env bash
# Configura uma maquina Linux (Ubuntu/Debian) nova para desenvolver o UaiFoot
# (core Rust, WASM, UI React/pnpm, Tauri 2 desktop e opcionalmente E2E).

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

EXPECTED_WASM_BINDGEN="$(sed -n 's/^wasm-bindgen *= *"=\([^"]*\)"/\1/p' "${REPO_ROOT}/Cargo.toml" | head -n1)"
EXPECTED_CARGO_DENY="$(sed -n 's/.*cargo-deny@\([0-9.]*\).*/\1/p' "${REPO_ROOT}/.github/workflows/ci.yml" | head -n1)"
EXPECTED_WASM_BINDGEN="${EXPECTED_WASM_BINDGEN:-0.2.130}"
EXPECTED_CARGO_DENY="${EXPECTED_CARGO_DENY:-0.22.2}"

SKIP_APT=0
WITH_E2E=0
WITH_TAURI_CLI=0

for arg in "$@"; do
  case "$arg" in
    --skip-apt)       SKIP_APT=1 ;;
    --with-e2e)       WITH_E2E=1 ;;
    --with-tauri-cli) WITH_TAURI_CLI=1 ;;
    -h|--help)
      cat <<EOF
Uso: $0 [opcoes]
  --skip-apt         Pula instalacao de pacotes de sistema via apt (nao usa sudo).
  --with-e2e         Instala tambem webkit2gtk-driver, tauri-driver e browsers do Playwright (se app/ui existir).
  --with-tauri-cli   Instala globalmente 'cargo-tauri' (tauri-cli v2).
EOF
      exit 0
      ;;
    *)
      echo "Flag desconhecida: $arg" >&2
      exit 2
      ;;
  esac
done

log() { printf '\n==> %s\n' "$1"; }

# ---------------------------------------------------------------------------
# 1. Pacotes de sistema (Ubuntu / Debian)
# ---------------------------------------------------------------------------
if [[ "${SKIP_APT}" -eq 0 ]]; then
  if command -v apt-get >/dev/null 2>&1; then
    log "Instalando dependencias de sistema (build + Tauri 2) via apt"
    APT_PKGS=(
      build-essential
      pkg-config
      curl
      wget
      file
      git
      libwebkit2gtk-4.1-dev
      libgtk-3-dev
      libsoup-3.0-dev
      libjavascriptcoregtk-4.1-dev
      librsvg2-dev
      libayatana-appindicator3-dev
      libxdo-dev
      libssl-dev
      patchelf
    )
    if [[ "${WITH_E2E}" -eq 1 ]]; then
      APT_PKGS+=(webkit2gtk-driver)
    fi
    sudo apt-get update
    sudo apt-get install -y "${APT_PKGS[@]}"
  else
    echo "Aviso: apt-get nao encontrado. Instale manualmente as dependencias do Tauri 2 para sua distro." >&2
  fi
else
  log "Pulando pacotes apt (--skip-apt)"
fi

# ---------------------------------------------------------------------------
# 2. Rust toolchain (usa rust-toolchain.toml do repositorio)
# ---------------------------------------------------------------------------
log "Verificando Rust / rustup"
if ! command -v rustup >/dev/null 2>&1; then
  echo "Instalando rustup..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain none
  # shellcheck disable=SC1091
  source "${HOME}/.cargo/env"
fi

(
  cd "${REPO_ROOT}"
  rustup toolchain install
)

# ---------------------------------------------------------------------------
# 3. Ferramentas Cargo pinadas ao CI
# ---------------------------------------------------------------------------
log "Instalando ferramentas Cargo (cargo-deny ${EXPECTED_CARGO_DENY}, wasm-bindgen-cli ${EXPECTED_WASM_BINDGEN})"

if ! command -v cargo-deny >/dev/null 2>&1 || [[ "$(cargo-deny --version | awk '{print $2}')" != "${EXPECTED_CARGO_DENY}" ]]; then
  cargo install cargo-deny --version "=${EXPECTED_CARGO_DENY}" --locked
else
  echo "cargo-deny ${EXPECTED_CARGO_DENY} ja instalado."
fi

if ! command -v wasm-bindgen >/dev/null 2>&1 || [[ "$(wasm-bindgen --version | awk '{print $2}')" != "${EXPECTED_WASM_BINDGEN}" ]]; then
  cargo install wasm-bindgen-cli --version "=${EXPECTED_WASM_BINDGEN}" --locked
else
  echo "wasm-bindgen-cli ${EXPECTED_WASM_BINDGEN} ja instalado."
fi

if [[ "${WITH_TAURI_CLI}" -eq 1 ]]; then
  if ! command -v cargo-tauri >/dev/null 2>&1; then
    cargo install tauri-cli --version "^2" --locked
  else
    echo "cargo-tauri ja instalado."
  fi
fi

if [[ "${WITH_E2E}" -eq 1 ]]; then
  if ! command -v tauri-driver >/dev/null 2>&1; then
    cargo install tauri-driver --locked
  else
    echo "tauri-driver ja instalado."
  fi
fi

# ---------------------------------------------------------------------------
# 4. Node.js e pnpm
# ---------------------------------------------------------------------------
log "Verificando Node.js e pnpm"
if ! command -v node >/dev/null 2>&1; then
  echo "ERRO: Node.js nao encontrado. Instale Node 22 LTS (ex.: via nvm, fnm ou NodeSource) e rode este script novamente." >&2
  exit 1
fi

NODE_MAJOR="$(node --version | sed 's/^v//' | cut -d. -f1)"
if [[ "${NODE_MAJOR}" -lt 22 ]]; then
  echo "AVISO: Node $(node --version) detectado; o Epico 6 (Vite 8 / React 19) recomenda Node 22+." >&2
fi

if ! command -v pnpm >/dev/null 2>&1 || ! pnpm --version >/dev/null 2>&1; then
  mkdir -p "${HOME}/.local/bin"
  export PATH="${HOME}/.local/bin:${PATH}"
  # Remove shim quebrado do corepack, se existir
  rm -f "${HOME}/.local/bin/pnpm" "${HOME}/.local/bin/pnpx"
  npm install -g pnpm --prefix "${HOME}/.local"
  echo "pnpm instalado em ${HOME}/.local/bin ($(pnpm --version))."
else
  echo "pnpm $(pnpm --version) ja instalado."
fi

# ---------------------------------------------------------------------------
# 5. Dependencias da UI / Playwright (quando app/ui existir)
# ---------------------------------------------------------------------------
if [[ -f "${REPO_ROOT}/app/ui/package.json" ]]; then
  log "Instalando dependencias de app/ui com pnpm"
  pnpm --dir "${REPO_ROOT}/app/ui" install --frozen-lockfile || pnpm --dir "${REPO_ROOT}/app/ui" install
  if [[ "${WITH_E2E}" -eq 1 ]]; then
    log "Instalando browsers do Playwright"
    pnpm --dir "${REPO_ROOT}/app/ui" exec playwright install
  fi
fi

# ---------------------------------------------------------------------------
# 6. Validacao final
# ---------------------------------------------------------------------------
log "Executando validacao final do ambiente"
if [[ "${WITH_E2E}" -eq 1 ]]; then
  "${SCRIPT_DIR}/check-env.sh" --with-e2e
else
  "${SCRIPT_DIR}/check-env.sh"
fi
