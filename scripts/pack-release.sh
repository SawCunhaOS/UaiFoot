#!/usr/bin/env bash
# Baixa o pack de dados reais da release (AD-12) e confere que pode ser
# distribuido, antes de o game/build.rs embuti-lo (UAIFOOT_PACK).
#
# Uso: ./scripts/pack-release.sh <URL> <SHA256> <SAIDA.uaipack>
#   URL: https://... ou file:///caminho (para testar localmente)
#
# O release.yml chama com as variaveis (ou segredos) UAIFOOT_PACK_URL e
# UAIFOOT_PACK_SHA256 do repositorio. O SHA-256 e obrigatorio: a release
# embute exatamente o arquivo conferido.
#
# Recusa pack sem a atribuicao do `data-builder build` (licencas.txt com
# "Dados reais do UaiFoot": Wikidata e football.json). Um pack convertido do
# Brasfoot nao tem esse arquivo e nunca vai para a distribuicao.

set -euo pipefail

if [ $# -ne 3 ]; then
  echo "uso: $0 <URL> <SHA256> <SAIDA.uaipack>" >&2
  exit 2
fi
url="$1"
sha="$2"
out="$3"
if ! [[ "${sha}" =~ ^[0-9a-fA-F]{64}$ ]]; then
  echo "SHA-256 do pack ausente ou invalido (UAIFOOT_PACK_SHA256)" >&2
  exit 1
fi

curl -fsSL --retry 3 -o "${out}" "${url}"
echo "${sha}  ${out}" | sha256sum -c - >/dev/null
# o .uaipack e um tar (crates/pack/src/archive.rs)
if ! tar -xOf "${out}" licencas.txt 2>/dev/null | grep '^Dados reais do UaiFoot' >/dev/null; then
  echo "${url}: nao e o pack de dados reais do data-builder build (sem licencas.txt); nao vai para a release" >&2
  rm -f "${out}"
  exit 1
fi
echo "pack de dados reais conferido: ${out} ($(du -h "${out}" | cut -f1))"
