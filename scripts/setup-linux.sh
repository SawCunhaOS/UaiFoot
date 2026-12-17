#!/usr/bin/env bash
# Configura uma maquina Linux (Ubuntu/Debian) nova para desenvolver o UaiFoot
# (motor Rust, WASM e o host Bevy em game/).

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

EXPECTED_WASM_BINDGEN="$(sed -n 's/^wasm-bindgen *= *"=\([^"]*\)"/\1/p' "${REPO_ROOT}/game/Cargo.toml" | head -n1)"
EXPECTED_CARGO_DENY="$(sed -n 's/.*cargo-deny@\([0-9.]*\).*/\1/p' "${REPO_ROOT}/.github/workflows/ci.yml" | head -n1)"
EXPECTED_WASM_BINDGEN="${EXPECTED_WASM_BINDGEN:-0.2.130}"
EXPECTED_CARGO_DENY="${EXPECTED_CARGO_DENY:-0.22.2}"

SKIP_APT=0

for arg in "$@"; do
  case "$arg" in
    --skip-apt)       SKIP_APT=1 ;;
    -h|--help)
      cat <<EOF
Uso: $0 [opcoes]
  --skip-apt         Pula instalacao de pacotes de sistema via apt (nao usa sudo).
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
    log "Instalando dependencias de sistema (build + Bevy) via apt"
    APT_PKGS=(
      build-essential
      pkg-config
      curl
      wget
      git
      libwayland-dev
      libxkbcommon-dev
      libasound2-dev
      binaryen
    )
    sudo apt-get update
    sudo apt-get install -y "${APT_PKGS[@]}"
  else
    echo "Aviso: apt-get nao encontrado. Instale manualmente as dependencias do Bevy para sua distro." >&2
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

# ---------------------------------------------------------------------------
# 4. Validacao final
# ---------------------------------------------------------------------------
log "Executando validacao final do ambiente"
"${SCRIPT_DIR}/check-env.sh"
