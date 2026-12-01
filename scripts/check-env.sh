#!/usr/bin/env bash
# Diagnostico somente leitura do ambiente de desenvolvimento do UaiFoot (Linux).
# Valida Rust/WASM, ferramentas do CI, Node/pnpm, dependencias Tauri 2 e E2E.

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

# Extrai versoes pinadas do repositorio para evitar deriva.
EXPECTED_RUST="$(sed -n 's/^channel *= *"\([^"]*\)"/\1/p' "${REPO_ROOT}/rust-toolchain.toml" | head -n1)"
EXPECTED_WASM_BINDGEN="$(sed -n 's/^wasm-bindgen *= *"=\([^"]*\)"/\1/p' "${REPO_ROOT}/Cargo.toml" | head -n1)"
EXPECTED_CARGO_DENY="$(sed -n 's/.*cargo-deny@\([0-9.]*\).*/\1/p' "${REPO_ROOT}/.github/workflows/ci.yml" | head -n1)"

EXPECTED_RUST="${EXPECTED_RUST:-1.100.1}"
EXPECTED_WASM_BINDGEN="${EXPECTED_WASM_BINDGEN:-0.2.130}"
EXPECTED_CARGO_DENY="${EXPECTED_CARGO_DENY:-0.22.2}"
MIN_NODE_MAJOR=22

CHECK_E2E=0
for arg in "$@"; do
  case "$arg" in
    --with-e2e) CHECK_E2E=1 ;;
    -h|--help)
      echo "Uso: $0 [--with-e2e]"
      echo "  --with-e2e   Exige tambem tauri-driver, WebKitWebDriver e cache do Playwright."
      exit 0
      ;;
    *)
      echo "Flag desconhecida: $arg" >&2
      exit 2
      ;;
  esac
done

MISSING=0
WARNINGS=0

ok()   { printf '  [OK]   %s\n' "$1"; }
warn() { printf '  [WARN] %s\n' "$1"; WARNINGS=$((WARNINGS + 1)); }
fail() { printf '  [FAIL] %s\n' "$1"; MISSING=$((MISSING + 1)); }

echo "=== UaiFoot: Validacao de ambiente (Linux) ==="
if [[ -r /etc/os-release ]]; then
  # shellcheck disable=SC1091
  . /etc/os-release
  echo "SO: ${NAME:-Linux} ${VERSION:-}"
fi
echo ""

echo "1) Rust & WASM"
if command -v rustc >/dev/null 2>&1; then
  RUST_VER="$(rustc --version | awk '{print $2}')"
  if [[ "${RUST_VER}" == "${EXPECTED_RUST}" ]]; then
    ok "rustc ${RUST_VER}"
  else
    warn "rustc ${RUST_VER} (esperado ${EXPECTED_RUST}; rode 'rustup toolchain install')"
  fi
else
  fail "rustc ausente"
fi

if command -v rustup >/dev/null 2>&1; then
  INSTALLED_TARGETS="$(rustup target list --installed 2>/dev/null || true)"
  for target in x86_64-unknown-linux-gnu wasm32-unknown-unknown; do
    if grep -qx "${target}" <<<"${INSTALLED_TARGETS}"; then
      ok "target ${target}"
    else
      fail "target ${target} ausente (rode 'rustup target add ${target}')"
    fi
  done
  INSTALLED_COMPONENTS="$(rustup component list --installed 2>/dev/null || true)"
  for comp in rustfmt clippy; do
    if grep -q "^${comp}" <<<"${INSTALLED_COMPONENTS}"; then
      ok "componente ${comp}"
    else
      fail "componente ${comp} ausente (rode 'rustup component add ${comp}')"
    fi
  done
else
  fail "rustup ausente"
fi

if command -v wasm-bindgen >/dev/null 2>&1; then
  WB_VER="$(wasm-bindgen --version | awk '{print $2}')"
  if [[ "${WB_VER}" == "${EXPECTED_WASM_BINDGEN}" ]]; then
    ok "wasm-bindgen-cli ${WB_VER}"
  else
    fail "wasm-bindgen-cli ${WB_VER} (o CI exige exatamente ${EXPECTED_WASM_BINDGEN})"
  fi
else
  fail "wasm-bindgen-cli ausente (esperado =${EXPECTED_WASM_BINDGEN})"
fi

if command -v cargo-deny >/dev/null 2>&1; then
  CD_VER="$(cargo-deny --version | awk '{print $2}')"
  if [[ "${CD_VER}" == "${EXPECTED_CARGO_DENY}" ]]; then
    ok "cargo-deny ${CD_VER}"
  else
    warn "cargo-deny ${CD_VER} (CI usa ${EXPECTED_CARGO_DENY})"
  fi
else
  fail "cargo-deny ausente (esperado ${EXPECTED_CARGO_DENY})"
fi

echo ""
echo "2) Frontend (Node & pnpm)"
if command -v node >/dev/null 2>&1; then
  NODE_VER="$(node --version)"
  NODE_MAJOR="${NODE_VER#v}"
  NODE_MAJOR="${NODE_MAJOR%%.*}"
  if [[ "${NODE_MAJOR}" -ge "${MIN_NODE_MAJOR}" ]]; then
    ok "node ${NODE_VER}"
  else
    fail "node ${NODE_VER} (minimo recomendado: v${MIN_NODE_MAJOR}+)"
  fi
else
  fail "node ausente (minimo recomendado: v${MIN_NODE_MAJOR}+)"
fi

if command -v pnpm >/dev/null 2>&1 && PNPM_VER="$(pnpm --version 2>/dev/null)" && [[ -n "${PNPM_VER}" ]]; then
  ok "pnpm ${PNPM_VER}"
else
  fail "pnpm ausente ou quebrado (exigido no Epico 6)"
fi

echo ""
echo "3) Dependencias de sistema para Tauri 2 (Linux)"
if command -v pkg-config >/dev/null 2>&1; then
  for lib in webkit2gtk-4.1 gtk+-3.0 libsoup-3.0 javascriptcoregtk-4.1 librsvg-2.0 openssl ayatana-appindicator3-0.1; do
    if pkg-config --exists "${lib}" 2>/dev/null; then
      ok "${lib} ($(pkg-config --modversion "${lib}"))"
    else
      fail "${lib} ausente"
    fi
  done
else
  fail "pkg-config ausente (instale build-essential e pkg-config)"
fi

if command -v patchelf >/dev/null 2>&1; then
  ok "patchelf"
else
  warn "patchelf ausente (necessario para empacotamento AppImage/Tauri)"
fi

echo ""
echo "4) E2E (Story 6.18)"
check_e2e_item() {
  local label="$1"
  local present="$2"
  if [[ "${present}" -eq 1 ]]; then
    ok "${label}"
  elif [[ "${CHECK_E2E}" -eq 1 ]]; then
    fail "${label} ausente"
  else
    warn "${label} ausente (opcional ate a Story 6.18; passe --with-e2e para exigir)"
  fi
}

command -v tauri-driver >/dev/null 2>&1 && check_e2e_item "tauri-driver" 1 || check_e2e_item "tauri-driver" 0
command -v WebKitWebDriver >/dev/null 2>&1 && check_e2e_item "WebKitWebDriver" 1 || check_e2e_item "WebKitWebDriver" 0
[[ -d "${HOME}/.cache/ms-playwright" ]] && check_e2e_item "Playwright browsers cache" 1 || check_e2e_item "Playwright browsers cache" 0

echo ""
if [[ "${MISSING}" -eq 0 ]]; then
  echo "Resultado: ambiente PRONTO (${WARNINGS} aviso(s))."
  exit 0
else
  echo "Resultado: ${MISSING} pendencia(s) obrigatoria(s), ${WARNINGS} aviso(s)."
  echo "Dica: rode './scripts/setup-linux.sh' para instalar o que falta."
  exit 1
fi
