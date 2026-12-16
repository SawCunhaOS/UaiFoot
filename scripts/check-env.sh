#!/usr/bin/env bash
# Diagnostico somente leitura do ambiente de desenvolvimento do UaiFoot (Linux).
# Valida Rust/WASM, ferramentas do CI e as dependencias de sistema do Bevy (game/).

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

# Extrai versoes pinadas do repositorio para evitar deriva.
EXPECTED_RUST="$(sed -n 's/^channel *= *"\([^"]*\)"/\1/p' "${REPO_ROOT}/rust-toolchain.toml" | head -n1)"
EXPECTED_WASM_BINDGEN="$(sed -n 's/^wasm-bindgen *= *"=\([^"]*\)"/\1/p' "${REPO_ROOT}/game/Cargo.toml" | head -n1)"
EXPECTED_CARGO_DENY="$(sed -n 's/.*cargo-deny@\([0-9.]*\).*/\1/p' "${REPO_ROOT}/.github/workflows/ci.yml" | head -n1)"

EXPECTED_RUST="${EXPECTED_RUST:-1.100.1}"
EXPECTED_WASM_BINDGEN="${EXPECTED_WASM_BINDGEN:-0.2.130}"
EXPECTED_CARGO_DENY="${EXPECTED_CARGO_DENY:-0.22.2}"
for arg in "$@"; do
  case "$arg" in
    -h|--help)
      echo "Uso: $0"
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
echo "2) Dependencias de sistema do Bevy (Linux, as mesmas do job game do CI)"
if command -v pkg-config >/dev/null 2>&1; then
  for lib in wayland-client xkbcommon; do
    if pkg-config --exists "${lib}" 2>/dev/null; then
      ok "${lib} ($(pkg-config --modversion "${lib}"))"
    else
      fail "${lib} ausente"
    fi
  done
else
  fail "pkg-config ausente (instale build-essential e pkg-config)"
fi

echo ""
if [[ "${MISSING}" -eq 0 ]]; then
  echo "Resultado: ambiente PRONTO (${WARNINGS} aviso(s))."
  exit 0
else
  echo "Resultado: ${MISSING} pendencia(s) obrigatoria(s), ${WARNINGS} aviso(s)."
  echo "Dica: rode './scripts/setup-linux.sh' para instalar o que falta."
  exit 1
fi
