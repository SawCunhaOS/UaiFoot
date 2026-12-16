#!/usr/bin/env bash
# Roda os portoes do CI (workspace e game/) com saida resumida e mantem as
# pastas de build sob controle.
#
# Fica de fora o que sai na limpeza final (secao 6 de Docs/pendencias.md):
# `uaifoot-web` e o `bindings --check` da UI React em app/. O CI ainda os
# verifica ate essa limpeza.
#
# Exemplos:
#   ./scripts/gates.sh                 # todos os portoes
#   ./scripts/gates.sh --clean         # limpa target/ e game/target/ antes
#   ./scripts/gates.sh --clean-only    # so limpa, sem rodar os portoes
#   UAIFOOT_TARGET_MAX_GB=30 ./scripts/gates.sh
#
# Antes de compilar, se target/ + game/target/ passarem de UAIFOOT_TARGET_MAX_GB
# (padrao 25), os dois sao limpos: o Cargo nunca apaga os artefatos antigos, e
# cada mudanca de codigo deixa uma variante nova para tras.
# A compilacao incremental fica desligada (CARGO_INCREMENTAL=0): o cache dela
# cresce a cada rodada e nao ajuda em quem compila tudo de uma vez.

set -uo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
cd "${REPO_ROOT}"

export PATH="${HOME}/.cargo/bin:${PATH}"
export CARGO_INCREMENTAL=0
MAX_GB="${UAIFOOT_TARGET_MAX_GB:-25}"

clean() {
  echo "limpando target/ e game/target/"
  cargo clean -q
  cargo clean -q --manifest-path game/Cargo.toml
}

size_gb() {
  local kb=0
  for d in target game/target; do
    [ -d "$d" ] && kb=$((kb + $(du -sk "$d" | cut -f1)))
  done
  echo $((kb / 1048576))
}

case "${1:-}" in
  --clean-only) clean; exit 0 ;;
  --clean) clean ;;
  "") ;;
  *) echo "uso: $0 [--clean | --clean-only]" >&2; exit 2 ;;
esac

gb="$(size_gb)"
if [ "${gb}" -ge "${MAX_GB}" ]; then
  echo "pastas de build com ${gb} GB (limite ${MAX_GB} GB)"
  clean
fi

fail=0
step() {
  local name="$1"; shift
  local log
  log="$(mktemp)"
  if "$@" >"${log}" 2>&1; then
    local summary
    summary="$(grep -E '^test result' "${log}" | awk '{p+=$4; f+=$6} END {if (NR) print p" ok, "f" falhas"}')"
    echo "ok    ${name}${summary:+ (${summary})}"
  else
    echo "FALHA ${name}"
    grep -E '^(error|warning)|FAILED|panicked|^Diff in' "${log}" | head -20
    fail=1
  fi
  rm -f "${log}"
}

step "fmt"                cargo fmt --all -- --check
step "fmt game"           cargo fmt --manifest-path game/Cargo.toml --check
step "clippy"             cargo clippy --workspace --exclude uaifoot-web --all-targets -- -D warnings
step "test"               cargo test --workspace --exclude uaifoot-web
# no workspace a feature `parallel` do core fica unificada: o ramo sequencial
# (o do wasm) so e testado com o core sozinho, como no CI
step "test core seq"      cargo test -p uaifoot-core
step "clippy game"        cargo clippy --manifest-path game/Cargo.toml --all-targets -- -D warnings
step "test game"          cargo test --manifest-path game/Cargo.toml

echo "pastas de build: $(size_gb) GB"
exit "${fail}"
